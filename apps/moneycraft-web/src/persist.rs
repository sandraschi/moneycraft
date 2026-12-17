//! Keeps the in-browser SQLite store across reloads.
//!
//! The browser build runs SQLite in memory. There is no persistent VFS that works on the
//! main thread with sqlite-wasm-rs 0.6, so the whole database is snapshotted (SQLite
//! serialize) into IndexedDB and loaded back at startup. The ledger is small, so a full
//! image every few seconds is cheap; identical images are not rewritten.

use databasecraft_store::DatabaseStore;
use idb::{DatabaseEvent as _, Factory, ObjectStoreParams, TransactionMode};
use js_sys::Uint8Array;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use wasm_bindgen::prelude::*;

const DB_NAME: &str = "moneycraft";
const STORE: &str = "snapshots";
const KEY: &str = "store-v1";
const SAVE_EVERY_MS: i32 = 3000;

async fn open_idb() -> Result<idb::Database, idb::Error> {
    let factory = Factory::new()?;
    let mut request = factory.open(DB_NAME, Some(1))?;
    request.on_upgrade_needed(|event| {
        if let Ok(db) = event.database() {
            if let Err(e) = db.create_object_store(STORE, ObjectStoreParams::new()) {
                log::error!("MoneyCraft: cannot create the snapshot store: {e}");
            }
        }
    });
    request.await
}

async fn load_snapshot() -> Result<Option<Vec<u8>>, idb::Error> {
    let db = open_idb().await?;
    let tx = db.transaction(&[STORE], TransactionMode::ReadOnly)?;
    let store = tx.object_store(STORE)?;
    let value = store.get(JsValue::from_str(KEY))?.await?;
    tx.await?;
    db.close();
    Ok(value.map(|v| Uint8Array::new(&v).to_vec()))
}

async fn save_snapshot(bytes: &[u8]) -> Result<(), idb::Error> {
    let db = open_idb().await?;
    let tx = db.transaction(&[STORE], TransactionMode::ReadWrite)?;
    let store = tx.object_store(STORE)?;
    let value: JsValue = Uint8Array::from(bytes).into();
    store.put(&value, Some(&JsValue::from_str(KEY)))?.await?;
    tx.commit()?.await?;
    db.close();
    Ok(())
}

/// Open the store: from the saved snapshot when there is one, otherwise empty. A snapshot
/// that cannot be read is left in IndexedDB untouched and the app starts empty, so a bad
/// image is never silently overwritten before someone can look at it.
pub async fn open_store() -> Result<(Arc<DatabaseStore>, Vec<u8>), String> {
    match load_snapshot().await {
        Ok(Some(bytes)) if !bytes.is_empty() => match DatabaseStore::open_from_snapshot(&bytes) {
            Ok(store) => {
                log::info!("MoneyCraft: restored {} bytes from IndexedDB", bytes.len());
                return Ok((Arc::new(store), bytes));
            }
            Err(e) => log::error!("MoneyCraft: saved snapshot is unreadable ({e}); starting empty"),
        },
        Ok(_) => log::info!("MoneyCraft: no saved data, starting empty"),
        Err(e) => log::warn!("MoneyCraft: IndexedDB unavailable ({e}); data will not persist"),
    }
    let store = DatabaseStore::open_in_memory().map_err(|e| e.to_string())?;
    Ok((Arc::new(store), Vec::new()))
}

/// Ask the browser not to evict this origin's storage (Safari can drop IndexedDB of sites
/// that are not installed or not used for a while; an installed PWA fares better).
pub fn request_persistent_storage() {
    let Some(window) = web_sys::window() else {
        return;
    };
    if let Ok(promise) = window.navigator().storage().persist() {
        wasm_bindgen_futures::spawn_local(async move {
            match wasm_bindgen_futures::JsFuture::from(promise).await {
                Ok(v) => log::info!("MoneyCraft: persistent storage granted: {:?}", v.as_bool()),
                Err(_) => log::warn!("MoneyCraft: persistent storage request failed"),
            }
        });
    }
}

/// Save the store now and then, and whenever the page is hidden or closed. `loaded` is the
/// image that was restored at startup, so an unchanged store is not written back.
pub fn start_autosave(store: Arc<DatabaseStore>, loaded: Vec<u8>) {
    let last = Rc::new(RefCell::new(loaded));
    let busy = Rc::new(Cell::new(false));

    let save: Rc<dyn Fn()> = Rc::new(move || {
        if busy.get() {
            return;
        }
        // An empty database (no tables yet) has no image: nothing to save.
        let Ok(bytes) = store.snapshot() else {
            return;
        };
        if bytes.is_empty() || *last.borrow() == bytes {
            return;
        }
        busy.set(true);
        let last = Rc::clone(&last);
        let busy = Rc::clone(&busy);
        wasm_bindgen_futures::spawn_local(async move {
            match save_snapshot(&bytes).await {
                Ok(()) => *last.borrow_mut() = bytes,
                Err(e) => log::warn!("MoneyCraft: saving to IndexedDB failed: {e}"),
            }
            busy.set(false);
        });
    });

    let Some(window) = web_sys::window() else {
        return;
    };

    let timer = {
        let save = Rc::clone(&save);
        Closure::<dyn FnMut()>::new(move || save())
    };
    let _ = window.set_interval_with_callback_and_timeout_and_arguments_0(
        timer.as_ref().unchecked_ref(),
        SAVE_EVERY_MS,
    );
    timer.forget();

    let on_hide = {
        let save = Rc::clone(&save);
        Closure::<dyn FnMut()>::new(move || save())
    };
    let _ = window.add_event_listener_with_callback("pagehide", on_hide.as_ref().unchecked_ref());
    on_hide.forget();

    if let Some(document) = window.document() {
        let doc = document.clone();
        let on_visibility = Closure::<dyn FnMut()>::new(move || {
            if doc.hidden() {
                save();
            }
        });
        let _ = document.add_event_listener_with_callback(
            "visibilitychange",
            on_visibility.as_ref().unchecked_ref(),
        );
        on_visibility.forget();
    }
}
