//! Catalog checks (CRAFT_I18N_STANDARD section 4): the engine accepts every
//! locale file, every id resolves in every locale, placeholders match the
//! English row, and UI code passes ids, not literals.

use moneycraft_ui::i18n::{self, I18N};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const LOCALES: [&str; 8] = ["de", "fr", "es", "ja", "ko", "zh", "en-XA", "ar-XB"];

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `{name}` placeholders in a catalog text.
fn placeholders(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        match after.find('}') {
            Some(close) => {
                let name = &after[..close];
                if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                    out.insert(name.to_string());
                }
                rest = &after[close + 1..];
            }
            None => break,
        }
    }
    out
}

/// `@id` rows of a locale file: id to text.
fn rows(locale: &str) -> Vec<(String, String)> {
    let path = repo().join("i18n").join(format!("{locale}.tsv"));
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(!text.is_empty(), "{} is missing or empty", path.display());
    assert!(!text.contains('\r'), "{locale}.tsv has CR line endings");
    text.lines()
        .filter_map(|line| {
            let mut parts = line.splitn(3, '\t');
            match (parts.next(), parts.next(), parts.next()) {
                (Some("@id"), Some(id), Some(value)) => Some((id.to_string(), value.to_string())),
                _ => None,
            }
        })
        .collect()
}

#[test]
fn catalog_has_no_engine_problems() {
    let problems = I18N.check_all();
    assert!(problems.is_empty(), "{problems:#?}");
    for locale in LOCALES {
        assert!(
            I18N.from_code(&locale.to_lowercase()).is_some(),
            "{locale} is not embedded"
        );
    }
    assert!(i18n::ids().count() >= 3, "en.tsv was not embedded");
}

#[test]
fn missing_row_falls_back_to_english() {
    assert_eq!(i18n::set_active("de"), "de");
    assert_eq!(i18n::tl("test.fallback_only"), "Only in English");
    assert_eq!(i18n::set_active("en"), "en");
    assert_eq!(i18n::tl("test.fallback_only"), "Only in English");
    // An id that is in no catalog shows as the id and never panics.
    assert_eq!(i18n::tl("test.no_such_id"), "test.no_such_id");
    // An unknown language code leaves English active.
    assert_eq!(i18n::set_active("xx"), "en");
}

#[test]
fn every_locale_has_every_id() {
    let english: Vec<(String, String)> = rows("en");
    assert!(!english.is_empty());
    let mut missing = Vec::new();
    for locale in LOCALES {
        let have: BTreeSet<String> = rows(locale).into_iter().map(|(id, _)| id).collect();
        assert!(
            have.contains("language.name"),
            "{locale} has no language.name row"
        );
        for (id, _) in &english {
            if id != "test.fallback_only" && !have.contains(id) {
                missing.push(format!("{locale}: {id}"));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "{} untranslated rows, first: {:?}",
        missing.len(),
        &missing[..missing.len().min(10)]
    );
}

#[test]
fn every_locale_renders_every_id() {
    for locale in LOCALES {
        let lang = I18N.from_code(&locale.to_lowercase());
        assert!(lang.is_some(), "{locale} not embedded");
        let Some(lang) = lang else { continue };
        for id in i18n::ids() {
            let text = i18n::tl_in(lang, id);
            assert!(!text.is_empty(), "{locale}: {id} is empty");
            assert!(
                !text.contains('\u{fffd}'),
                "{locale}: {id} has a replacement character"
            );
        }
    }
}

#[test]
fn placeholders_are_symmetric() {
    let english: std::collections::BTreeMap<String, String> = rows("en").into_iter().collect();
    let mut bad = Vec::new();
    for locale in LOCALES {
        for (id, text) in rows(locale) {
            match english.get(&id) {
                Some(source) => {
                    if placeholders(source) != placeholders(&text) {
                        bad.push(format!("{locale}: {id}"));
                    }
                }
                None if id == "language.name" => {}
                None => bad.push(format!("{locale}: {id} is not in en.tsv")),
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Files whose literals are all extracted. Grows as each module is migrated;
/// when it lists every UI file the scan covers the crate.
const MIGRATED: &[&str] = &[
    "actions.rs",
    "app.rs",
    "chat_dock.rs",
    "dialogs.rs",
    "help.rs",
    "planner_state.rs",
    "planner_tabs.rs",
    "planner_ui.rs",
    "shell.rs",
    "shell_bars.rs",
    "shell_menu.rs",
    "shell_panels.rs",
    "welcome.rs",
    "ws_ai.rs",
    "ws_auditor.rs",
    "ws_backtest.rs",
    "ws_compare.rs",
    "ws_derivatives.rs",
    "ws_fantasy.rs",
    "ws_ledger.rs",
    "ws_planner.rs",
    "ws_sources.rs",
    "ws_terminal.rs",
    "ws_wealth.rs",
];

/// A short literal passed straight to a text widget (the same net as
/// `craft-gates i18n`): 4 to 48 characters, starting with a capital letter.
fn literal_calls(source: &str) -> Vec<String> {
    const CALLS: [&str; 8] = [
        ".label(\"",
        ".button(\"",
        ".heading(\"",
        ".small(\"",
        ".strong(\"",
        ".menu_button(\"",
        "RichText::new(\"",
        ".on_hover_text(\"",
    ];
    let mut out = Vec::new();
    for line in source.lines() {
        for call in CALLS {
            let mut rest = line;
            while let Some(at) = rest.find(call) {
                let after = &rest[at + call.len()..];
                let end = after.find('"').unwrap_or(after.len());
                let lit = &after[..end];
                let letters = lit.chars().filter(|c| c.is_alphabetic()).count();
                if (4..=48).contains(&lit.len()) && letters >= 3 {
                    out.push(lit.to_string());
                }
                rest = &after[end..];
            }
        }
    }
    out
}

#[test]
fn literal_scan_catches_a_seeded_literal() {
    // Negative control: the scan must flag a literal and pass an id lookup.
    assert_eq!(
        literal_calls("ui.label(\"Monthly Income\");"),
        vec!["Monthly Income"]
    );
    assert!(literal_calls("ui.label(tl!(\"ui.wealth.income\"));").is_empty());
}

#[test]
fn no_short_literals_in_migrated_files() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = Vec::new();
    for name in MIGRATED {
        let text = std::fs::read_to_string(src.join(name)).unwrap_or_default();
        assert!(!text.is_empty(), "{name} is missing");
        for lit in literal_calls(&text) {
            found.push(format!("{name}: {lit}"));
        }
    }
    assert!(
        found.is_empty(),
        "{} literals, first: {:?}",
        found.len(),
        &found[..found.len().min(10)]
    );
}
