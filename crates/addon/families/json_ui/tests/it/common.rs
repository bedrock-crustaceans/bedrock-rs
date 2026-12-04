//! One resource pack's JSON UI loaded through the family's own loader, the way a stack of that
//! one pack loads it: the two fixed files, then the files the list names, combined. One file
//! read on its own, and the findings of a file of definitions.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use std::collections::BTreeSet;

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::{
    ListedFile, LoadContext, LoadOptions, StackCx, StackPack, WalkFile,
};
use bedrock_addon_core::pack_identity::{PackOrigin, PackPath, PackSide, PackType};
use bedrock_addon_family_json_ui::LOADER;
use bedrock_addon_test_support::{files_below, stack_pack};

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use super::expected::*;

/// The JSON UI of one pack.
pub struct UiStack {
    ui: Ui,
}

impl UiStack {
    /// The loaded JSON UI.
    pub fn ui(&self) -> &Ui {
        &self.ui
    }
}

impl HasUi for UiStack {
    fn ui(&self) -> &Ui {
        &self.ui
    }
}

/// The JSON UI of one resource pack holding `files`, `(path, bytes)`: the loader's walk reads
/// the two fixed files, its second stage the listed files the pack has, and `combine` sees the
/// pack's whole listing. Every finding is in `pack 0`.
pub fn pack_of(files: Vec<(String, Vec<u8>)>) -> UiStack {
    let mut files: Vec<(String, Vec<u8>)> = files
        .into_iter()
        .filter(|(path, _)| path != "manifest.json")
        .collect();
    files.sort();
    let pack = stack_pack(0, PackType::Resource);
    let cx = LoadContext::detached();
    let walk_file = |(path, bytes): &(String, Vec<u8>)| {
        let path = PackPath::new(path).unwrap();
        WalkFile {
            pack: pack.clone(),
            side: PackSide::Resource,
            key: path.clone(),
            path,
            bytes: bytes::Bytes::from(bytes.clone()),
        }
    };
    let mut parsed = Vec::new();
    let mut read = BTreeSet::new();
    for file in &files {
        let path = PackPath::new(&file.0).unwrap();
        if LOADER.walk.matches_in(&path, &cx).is_some() {
            parsed.push((LOADER.parse)(&walk_file(file), &cx));
            read.insert(file.0.clone());
        }
    }
    let then = LOADER.then.expect("the loader names the listed files");
    let mut named: Vec<String> = then(&parsed.iter().collect::<Vec<_>>())
        .iter()
        .map(|path| path.as_str().to_owned())
        .collect();
    named.sort();
    named.dedup();
    for key in named {
        if read.contains(&key) {
            continue;
        }
        if let Some(file) = files.iter().find(|(path, _)| *path == key) {
            parsed.push((LOADER.parse)(&walk_file(file), &cx));
        }
    }
    let listing = files.iter().map(|(path, _)| {
        let path = PackPath::new(path).unwrap();
        ListedFile {
            key: path.clone(),
            path,
        }
    });
    let packs = [StackPack::new(pack.clone(), PackOrigin::World, cx.clone()).with_files(listing)];
    let options = LoadOptions::default();
    UiStack {
        ui: (LOADER.combine)(parsed, &StackCx::new(&options, &packs)),
    }
}

/// The JSON UI of one pack holding the `(path, text)` files.
pub fn pack_with(files: &[(&str, &str)]) -> UiStack {
    pack_of(
        files
            .iter()
            .map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec()))
            .collect(),
    )
}

/// One pack that lists `ui/a.json` holding `text`.
pub fn one_file(text: &str) -> UiStack {
    pack_with(&[
        ("ui/_ui_defs.json", r#"{ "ui_defs": ["ui/a.json"] }"#),
        ("ui/a.json", text),
    ])
}

/// Loads fixture case `case`, a case of one pack, and holds it to its `expected.json`.
pub fn check(case: &str) -> UiStack {
    let packs = case_packs(case);
    assert_eq!(packs.len(), 1, "{case}: a case of one pack");
    let stack = pack_of(files_below(&packs[0]));
    hold_to_expected(case, stack.ui(), 1);
    stack
}

/// Reads one file of kind `T` at `path` on its own.
pub fn parse<T: Content>(path: &str, text: &str) -> Result<Document<T>, Rejected> {
    T::parse(
        &PackPath::new(path).unwrap(),
        text.as_bytes(),
        &LoadContext::detached(),
    )
}

/// Reads `text`, writes it, and requires the written text to read back equal and to rewrite
/// identically; returns the document and the written text.
pub fn round_trip<T: Content + PartialEq + std::fmt::Debug>(
    path: &str,
    text: &str,
) -> (Document<T>, String) {
    let document = parse::<T>(path, text).unwrap_or_else(|e| panic!("{path}: {e}"));
    let written = document.to_json().expect("it writes");
    let again = parse::<T>(path, &written).unwrap_or_else(|e| panic!("{path} rewritten: {e}"));
    assert_eq!(again.value(), document.value(), "{path}: read back");
    assert_eq!(again.to_json().unwrap(), written, "{path}: rewritten");
    assert!(again.diagnostics().is_empty() || !document.diagnostics().is_empty());
    (document, written)
}

/// The text of the game's own UI file `name`.
pub fn vanilla(name: &str) -> String {
    std::fs::read_to_string(fixtures().join("vanilla").join(name)).unwrap()
}

/// `text` as the writer lays JSON out: what a write-back that changes nothing gives.
pub fn json_text(text: &str) -> String {
    bedrock_addon_json::to_text(&json(text)).unwrap()
}

/// The findings of a file with these definitions in namespace `a`: `(code, text, where)`.
/// Every one must be an information: the game logs these only when a screen builds the
/// control, and the crate's own lints are informations too.
pub fn lint(definitions: &str) -> Vec<(&'static str, String, String)> {
    let stack = one_file(&format!(r#"{{ "namespace": "a", {definitions} }}"#));
    stack
        .ui()
        .diagnostics()
        .map(|d| {
            assert_eq!(d.severity, Severity::Info, "{d}");
            (
                d.code.id(),
                d.code.to_string(),
                d.location.json_path.to_string(),
            )
        })
        .collect()
}

/// The one finding of `definitions`.
pub fn one(definitions: &str) -> (&'static str, String, String) {
    let mut found = lint(definitions);
    assert_eq!(found.len(), 1, "{definitions}: {found:?}");
    found.remove(0)
}

/// `definitions` give no finding.
pub fn clean(definitions: &str) {
    let found = lint(definitions);
    assert!(found.is_empty(), "{definitions}: {found:?}");
}

/// `definitions` gives exactly this finding.
pub fn expect(definitions: &str, code: &str, text: &str, at: &str) {
    let found = one(definitions);
    assert_eq!(
        (found.0, found.1.as_str(), found.2.as_str()),
        (code, text, at),
        "{definitions}"
    );
}
