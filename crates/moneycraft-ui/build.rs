//! Embeds the interface catalogs from the repository's `i18n/` folder.
//!
//! - `i18n/en.tsv` is the English source: its `@id` rows become `EN_ROWS`, a
//!   sorted `(id, text)` table. craft-i18n treats English as the source text and
//!   refuses an embedded `en` locale, so English is looked up here by id and
//!   handed to the engine as the fallback label.
//! - Every other `i18n/<locale>.tsv` becomes one entry of `CRAFT_I18N`.
//!
//! The binary never opens a translation file at runtime.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn main() {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let dir = Path::new(&manifest).join("../../i18n");
    println!("cargo::rerun-if-changed={}", dir.display());

    let mut locales: Vec<(String, PathBuf)> = Vec::new();
    let mut english: Vec<(String, String)> = Vec::new();
    let mut found: Vec<PathBuf> = match std::fs::read_dir(&dir) {
        Ok(files) => files
            .flatten()
            .map(|f| f.path())
            .filter(|p| p.extension().is_some_and(|e| e == "tsv"))
            .collect(),
        Err(e) => {
            println!("cargo::error=cannot read {}: {e}", dir.display());
            Vec::new()
        }
    };
    found.sort();
    for p in found {
        let abs = std::fs::canonicalize(&p).map(strip_verbatim).unwrap_or(p);
        println!("cargo::rerun-if-changed={}", abs.display());
        let Some(code) = abs.file_stem().and_then(|s| s.to_str()).map(str::to_string) else {
            continue;
        };
        if code == "en" {
            match std::fs::read_to_string(&abs) {
                Ok(text) => english = english_rows(&text),
                Err(e) => println!("cargo::error=cannot read en.tsv: {e}"),
            }
        } else {
            locales.push((code.to_lowercase(), abs));
        }
    }
    if english.is_empty() {
        println!("cargo::error=i18n/en.tsv has no @id rows");
    }

    let mut src = String::from(
        "/// (locale, shared catalog, this app's catalog), one entry per locale.\n\
         pub static CRAFT_I18N: &craft_i18n::Embedded = &[\n",
    );
    for (code, path) in &locales {
        let _ = writeln!(
            src,
            "    ({code:?}, \"\", include_str!({:?})),",
            path.display().to_string()
        );
    }
    src.push_str("];\n\n/// English source text by id, sorted by id.\npub static EN_ROWS: &[(&str, &str)] = &[\n");
    for (id, text) in &english {
        let _ = writeln!(src, "    ({id:?}, {text:?}),");
    }
    src.push_str("];\n");
    let out = std::env::var("OUT_DIR").unwrap_or_default();
    if let Err(e) = std::fs::write(Path::new(&out).join("craft_i18n.rs"), src) {
        println!("cargo::error=could not write craft_i18n.rs: {e}");
    }
}

/// `@id<TAB>id<TAB>text` rows, sorted by id. A duplicate id is a build error.
fn english_rows(text: &str) -> Vec<(String, String)> {
    let mut rows: Vec<(String, String)> = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let mut parts = line.splitn(3, '\t');
        if parts.next() != Some("@id") {
            continue;
        }
        match (parts.next(), parts.next()) {
            (Some(id), Some(value)) if !id.is_empty() && !value.is_empty() => {
                rows.push((id.to_string(), unescape(value)));
            }
            _ => println!("cargo::error=i18n/en.tsv line {}: malformed @id row", n + 1),
        }
    }
    rows.sort();
    for pair in rows.windows(2) {
        if pair[0].0 == pair[1].0 {
            println!(
                "cargo::error=i18n/en.tsv: id {} is defined twice",
                pair[0].0
            );
        }
    }
    rows
}

/// The catalog escapes: `\n`, `\t` and `\\`.
fn unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('\\') => out.push('\\'),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

/// `canonicalize` gives `\\?\C:\...` on Windows; include_str! wants a plain path.
fn strip_verbatim(p: PathBuf) -> PathBuf {
    let s = p.display().to_string();
    match s.strip_prefix(r"\\?\") {
        Some(rest) => PathBuf::from(rest),
        None => p,
    }
}
