//! What the jigsaw tests share: loading one document, the minimal payloads, and the group of a
//! fixture tree loaded through the family's own loader.
//!
//! A fixture is `tests/fixtures/<name>/`: one behaviour-pack tree (`worldgen/…`) and its
//! `expected.json` (`expected.rs`).

#![allow(dead_code, reason = "each test module uses part of the helpers")]

use std::path::PathBuf;

use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::{LoadContext, LoadOptions, StackCx, WalkFile};
use bedrock_addon_core::pack_identity::{PackPath, PackRef, PackSide, PackType};
use bedrock_addon_core::version::MinEngineVersion;
use bedrock_addon_family_jigsaw::{Jigsaw, LOADER};
use bedrock_addon_json::Value;
use bedrock_addon_test_support::files_below;
use uuid::Uuid;

use super::expected::check_expected;

/// The fixture directory `tests/fixtures/<name>`.
pub fn fixture_dir(name: &str) -> PathBuf {
    bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR")).join(name)
}

/// A fixture file's bytes.
pub fn fixture(rest: &str) -> Vec<u8> {
    let path = fixture_dir(rest);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A fixture file's text.
pub fn fixture_text(rest: &str) -> String {
    String::from_utf8(fixture(rest)).unwrap()
}

/// A behaviour-pack context at 1.26.20, no toggles.
pub fn context() -> LoadContext {
    context_with(&LoadOptions::default())
}

/// A behaviour-pack context at 1.26.20 loaded with `options`.
pub fn context_with(options: &LoadOptions) -> LoadContext {
    LoadContext::for_pack(
        options,
        Uuid::from_u128(7),
        PackType::Behavior,
        Some(MinEngineVersion::new(1, 26, 20)),
        false,
    )
}

/// Loads `text` as the document of type `T` at `path`.
pub fn load<T: Content>(path: &str, text: &str) -> Result<Document<T>, Rejected> {
    T::parse(
        &PackPath::new(path).expect("a pack path"),
        text.as_bytes(),
        &context(),
    )
}

/// Loads `text` and requires it to load.
#[track_caller]
pub fn loads<T: Content>(path: &str, text: &str) -> Document<T> {
    match load::<T>(path, text) {
        Ok(document) => document,
        Err(rejected) => panic!("rejected: {:#?}", rejected.diagnostics),
    }
}

/// Loads `text` and requires it to be rejected.
#[track_caller]
pub fn rejected<T: Content + std::fmt::Debug>(path: &str, text: &str) -> Diagnostics {
    match load::<T>(path, text) {
        Ok(document) => panic!("loaded: {:#?}", document.value()),
        Err(rejected) => rejected.diagnostics,
    }
}

/// The code names of `diagnostics` at `severity`.
pub fn names(diagnostics: &Diagnostics, severity: Severity) -> Vec<&'static str> {
    diagnostics
        .iter()
        .filter(|d| d.severity == severity)
        .map(|d| d.code.id())
        .collect()
}

/// The errors of `d` as `(code, JSON path)`, without the lines that only say the file failed.
pub fn located_errors(d: &Diagnostics) -> Vec<(&'static str, String)> {
    d.iter()
        .filter(|f| {
            f.severity == Severity::Error
                && !matches!(
                    f.code.id(),
                    "core/document_rejected"
                        | "core/document_rejected_worded"
                        | "jigsaw/pool_failed"
                        | "jigsaw/processors_failed"
                        | "jigsaw/set_failed"
                        | "jigsaw/structure_failed"
                )
        })
        .map(|f| (f.code.id(), f.location.json_path.to_string()))
        .collect()
}

/// A document of `version` with `payload` under `key`.
pub fn document(version: &str, key: &str, payload: &str) -> String {
    format!(r#"{{"format_version": "{version}", "{key}": {payload}}}"#)
}

/// The engine payload `engine/<name>.json` in a 1.21.20 document under `key`, the format of
/// every jigsaw struct.
pub fn engine_document(name: &str, key: &str) -> String {
    document(
        "1.21.20",
        key,
        &fixture_text(&format!("engine/{name}.json")),
    )
}

/// Loads `text` and requires it to load without a finding; the value.
#[track_caller]
pub fn loads_cleanly<T: Content>(path: &str, text: &str) -> T {
    let document = loads::<T>(path, text);
    assert!(
        document.diagnostics().is_empty(),
        "{path}: {:#?}",
        document.diagnostics()
    );
    document.into_value()
}

/// Loads `text`, writes it, reads it back equal and writes the same again; the written text.
#[track_caller]
pub fn round_trip<T: Content + PartialEq + std::fmt::Debug>(path: &str, text: &str) -> String {
    let first = loads::<T>(path, text);
    let written = first.to_json().expect("written");
    let again = loads::<T>(path, &written);
    assert_eq!(again.value(), first.value(), "{path}: {written}");
    assert_eq!(
        again.to_json().unwrap(),
        written,
        "{path}: a stable rewrite"
    );
    written
}

/// The group of `files` (pack paths and bytes, in walk order), loaded through the family's
/// own loader (parse, then combine) as one behaviour pack with `options`. Every file must be
/// one the loader walks.
pub fn group_with(files: &[(String, Vec<u8>)], options: &LoadOptions) -> Jigsaw {
    let cx = context_with(options);
    let parsed = files
        .iter()
        .map(|(path, bytes)| {
            let path = PackPath::new(path).expect("a pack path");
            assert!(
                LOADER.walk.matches(&path).is_some(),
                "the loader does not walk {path:?}"
            );
            let file = WalkFile {
                pack: PackRef::app_data(),
                side: PackSide::Behavior,
                path: path.clone(),
                key: path,
                bytes: bytes.clone().into(),
            };
            (LOADER.parse)(&file, &cx)
        })
        .collect();
    (LOADER.combine)(parsed, &StackCx::new(options, &[]))
}

/// The group of `files`, loaded with the default options.
pub fn group(files: &[(String, Vec<u8>)]) -> Jigsaw {
    group_with(files, &LoadOptions::default())
}

/// Loads the tree of fixture `name` and checks it against its `expected.json`; the group, for
/// further checks.
#[track_caller]
pub fn load_fixture(name: &str) -> Jigsaw {
    let files: Vec<(String, Vec<u8>)> = files_below(&fixture_dir(name))
        .into_iter()
        .filter(|(path, _)| path != "expected.json")
        .collect();
    let jigsaw = group(&files);
    let expected: Value = bedrock_addon_json::parse::parse_bytes(
        &fixture(&format!("{name}/expected.json")),
        bedrock_addon_json::parse::Options::default(),
    )
    .expect("expected.json is JSON");
    check_expected(name, &jigsaw, &expected);
    jigsaw
}

/// A metadata registry of `version` with one entry, which holds a member no struct binds
/// (`demo_entry`), as does its marker (`demo_marker`).
pub fn metadata_with_unknown_members(version: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:jigsaw_structure_metadata": {{"metadata": {{"42": {{"size": [1, 2, 3], "demo_entry": 1, "markers": [{{"name": "a", "pool": "p", "target": "t", "block": "b", "final_block": "f", "joint_type": "aligned", "pos": [0, 1, 2], "selection_priority": 0, "placement_priority": 0, "demo_marker": true}}]}}}}}}}}"#
    )
}
