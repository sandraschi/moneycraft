//! Interface translations through craft-i18n (storytold/craft-libs), keyed by
//! stable ids (CRAFT_I18N_STANDARD).
//!
//! `i18n/en.tsv` is the English source. `build.rs` turns it into `EN_ROWS` and
//! embeds every other locale file. UI code passes an id:
//! `tl!("ui.nav.terminal")`, `tlf!("ui.status.loaded", symbol = sym)`.
//! A missing translation shows the English text; a missing id shows the id,
//! and the catalog test fails.

use std::cell::Cell;
use std::sync::LazyLock;

include!(concat!(env!("OUT_DIR"), "/craft_i18n.rs"));

/// Locales offered when their script renders with the installed fonts.
pub const LATIN: &[&str] = &["de", "fr", "es"];
/// Offered only when a CJK face was found at startup.
pub const CJK: &[&str] = &["ja", "ko", "zh"];
/// Never offered to users; shown in the picker when `MONEYCRAFT_PSEUDO=1`.
pub const PSEUDO: &[&str] = &["en-xa", "ar-xb"];

pub static I18N: LazyLock<craft_i18n::I18n> = LazyLock::new(|| {
    let all: Vec<&str> = LATIN.iter().chain(CJK).chain(PSEUDO).copied().collect();
    let (i18n, problems) = craft_i18n::I18n::new(CRAFT_I18N, &all);
    for p in problems {
        eprintln!("translation catalog: {p}");
    }
    i18n
});

thread_local! {
    static CURRENT: Cell<craft_i18n::Lang> = const { Cell::new(craft_i18n::Lang::EN) };
    static AUTO: Cell<bool> = const { Cell::new(false) };
}

/// English source text for `id`, or `None` when `en.tsv` has no such row.
pub fn english(id: &str) -> Option<&'static str> {
    EN_ROWS
        .binary_search_by(|(row, _)| (*row).cmp(id))
        .ok()
        .map(|i| EN_ROWS[i].1)
}

/// Every id in `en.tsv`, sorted.
pub fn ids() -> impl Iterator<Item = &'static str> {
    EN_ROWS.iter().map(|(id, _)| *id)
}

/// The text for `id` in the active language.
pub fn tl(id: &'static str) -> &'static str {
    tl_in(CURRENT.get(), id)
}

/// The text for `id` in `lang`.
pub fn tl_in(lang: craft_i18n::Lang, id: &'static str) -> &'static str {
    match english(id) {
        Some(label) => I18N.tid(lang, id, label),
        None => id,
    }
}

/// The text for `id` with `{name}` placeholders filled. Values are isolated
/// against bidi reordering by the engine.
pub fn tlf(id: &'static str, args: &[(&str, &str)]) -> String {
    craft_i18n::fmt(tl(id), args)
}

/// Sets the active language from a setting: `"auto"`, `"en"` or a locale code.
/// An unknown code leaves English active. Returns the code now active.
pub fn set_active(setting: &str) -> &'static str {
    let lang = match setting {
        "auto" => I18N.system_lang(),
        "en" => craft_i18n::Lang::EN,
        code => I18N.from_code(code).unwrap_or(craft_i18n::Lang::EN),
    };
    CURRENT.set(lang);
    AUTO.set(setting == "auto");
    I18N.set_format(craft_i18n::Format::from_tag(active_code()));
    active_code()
}

/// Code of the active language (`"en"` for English).
pub fn active_code() -> &'static str {
    let lang = CURRENT.get();
    if lang == craft_i18n::Lang::EN {
        "en"
    } else {
        I18N.code(lang)
    }
}

/// The setting behind the active language: `"auto"` when it follows the
/// system, otherwise the active code.
pub fn active_setting() -> &'static str {
    if AUTO.get() {
        "auto"
    } else {
        active_code()
    }
}

/// True when the active language is written right to left.
pub fn rtl() -> bool {
    I18N.rtl(CURRENT.get())
}

/// `(code, own name)` for the language picker, English first. CJK locales are
/// listed only when `cjk_font` is true; pseudo-locales only when
/// `MONEYCRAFT_PSEUDO=1`.
pub fn picker(cjk_font: bool) -> Vec<(&'static str, &'static str)> {
    let pseudo = std::env::var("MONEYCRAFT_PSEUDO").is_ok_and(|v| v == "1");
    let mut out = vec![("en", "English")];
    for lang in I18N.languages() {
        let code = I18N.code(lang);
        let shown = LATIN.contains(&code)
            || (cjk_font && CJK.contains(&code))
            || (pseudo && PSEUDO.contains(&code));
        if shown {
            out.push((code, I18N.name(lang)));
        }
    }
    out
}

/// A number in the active language's format.
pub fn number(value: f64, decimals: usize) -> String {
    I18N.format().number(value, decimals)
}

/// A ratio (0.25 is 25 %) in the active language's format.
pub fn percent(ratio: f64, decimals: usize) -> String {
    I18N.format().percent(ratio, decimals)
}

/// An amount with its currency symbol placed as the active language does.
pub fn money(amount: f64, symbol: &str, decimals: usize) -> String {
    let n = number(amount, decimals);
    match active_code() {
        "de" | "fr" | "es" => format!("{n}\u{a0}{symbol}"),
        _ => format!("{symbol}{n}"),
    }
}

/// Where the language choice is kept between runs.
#[cfg(not(target_arch = "wasm32"))]
fn settings_path() -> std::path::PathBuf {
    std::env::var("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("."))
        .join("moneycraft")
        .join("settings.json")
}

/// The saved language setting, `"auto"` when none was saved.
#[cfg(not(target_arch = "wasm32"))]
pub fn load_setting() -> String {
    std::fs::read_to_string(settings_path())
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|v| v.get("lang").and_then(|l| l.as_str()).map(str::to_string))
        .unwrap_or_else(|| "auto".to_string())
}

/// Saves the language setting, keeping other keys of the settings file.
#[cfg(not(target_arch = "wasm32"))]
pub fn save_setting(setting: &str) {
    let path = settings_path();
    let mut root = std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .filter(serde_json::Value::is_object)
        .unwrap_or_else(|| serde_json::json!({}));
    root["lang"] = serde_json::Value::String(setting.to_string());
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(text) = serde_json::to_string_pretty(&root) {
        let _ = std::fs::write(path, text);
    }
}

/// `tl!("id")`: the text for a catalog id in the active language.
#[macro_export]
macro_rules! tl {
    ($id:literal) => {
        $crate::i18n::tl($id)
    };
}

/// `tlf!("id", name = value, ...)`: the text for a catalog id with its
/// `{name}` placeholders filled.
#[macro_export]
macro_rules! tlf {
    ($id:literal, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::i18n::tlf($id, &[$((stringify!($name), &($value).to_string())),+])
    };
}
