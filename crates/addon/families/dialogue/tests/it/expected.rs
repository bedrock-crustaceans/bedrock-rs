//! A fixture's `expected.json`: what loading its packs gives.
//!
//! A fixture is `tests/fixtures/<name>/`: either one behaviour-pack tree
//! (`dialogue/…`) or, for a stack, `stack/<n>_<pack>/dialogue/…` with `0_…` the highest
//! priority. `expected.json` lists what the load gives:
//!
//! ```json
//! { "scenes": ["a", "b"], "rejected": 1,
//!   "diagnostics": [ { "code": "MissingRequiredField", "severity": "error",
//!                      "path": "dialogue/a.json", "text": "…" } ] }
//! ```
//!
//! `scenes` are the effective tags in load order. The list is exhaustive at every severity:
//! each finding of the registry (infos included) must match one listed entry and each listed
//! entry one finding; `path`, `json_path` and `text` are compared when given.

use std::fmt::Write as _;
use std::path::PathBuf;

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_core::document::Registry;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_dialogue::DialogueScene;
use bedrock_addon_json::Value;

/// The fixture directory `<name>` below this family's `tests/fixtures`.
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
    String::from_utf8(fixture(rest)).expect("UTF-8")
}

/// The `expected.json` of the fixture `name`.
pub fn expected(name: &str) -> Value {
    bedrock_addon_json::parse::parse_bytes(
        &fixture(&format!("{name}/expected.json")),
        bedrock_addon_json::parse::Options::default(),
    )
    .expect("expected.json is JSON")
}

/// The member `key` of an object.
fn member<'v>(value: &'v Value, key: &str) -> Option<&'v Value> {
    value.as_object()?.get(key)
}

/// The string `key` of an object.
fn string(value: &Value, key: &str) -> Option<String> {
    member(value, key)?.as_str().map(str::to_owned)
}

/// The strings of the array `key`.
fn strings(value: &Value, key: &str) -> Vec<String> {
    member(value, key)
        .and_then(Value::as_array)
        .map_or_default(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
}

/// The severity word of `expected.json`.
fn severity(word: &str) -> Severity {
    match word {
        "info" => Severity::Info,
        "warning" => Severity::Warning,
        "error" => Severity::Error,
        other => panic!("unknown severity {other}"),
    }
}

/// Whether `finding` is the expected entry.
fn matches(finding: &Diagnostic, entry: &Value) -> bool {
    let code = string(entry, "code").expect("an expected code");
    let level = severity(&string(entry, "severity").expect("an expected severity"));
    let path_ok = string(entry, "path").is_none_or(|path| {
        finding
            .location
            .path
            .as_ref()
            .is_some_and(|p| p.as_str() == path)
    });
    let json_path_ok = string(entry, "json_path")
        .is_none_or(|json_path| finding.location.json_path.to_string() == json_path);
    let text_ok = string(entry, "text").is_none_or(|text| finding.code.to_string() == text);
    finding.code.id() == code && finding.severity == level && path_ok && json_path_ok && text_ok
}

/// Compares the registry with the expected scene tags (in load order), rejected count and
/// findings.
#[track_caller]
pub fn check_expected(name: &str, registry: &Registry<DialogueScene>, expected: &Value) {
    let tags: Vec<String> = registry
        .iter()
        .map(|(tag, _)| tag.as_str().to_owned())
        .collect();
    let findings: Vec<&Diagnostic> = registry.diagnostics().collect();
    assert_eq!(
        tags,
        strings(expected, "scenes"),
        "{name}: scenes\nall: {}",
        describe(&findings)
    );
    if let Some(rejected) = member(expected, "rejected").and_then(Value::as_number) {
        assert_eq!(
            registry.rejected().len() as u64,
            rejected.as_u64().unwrap(),
            "{name}: rejected\nall: {}",
            describe(&findings)
        );
    }
    let entries: Vec<Value> = member(expected, "diagnostics")
        .and_then(Value::as_array)
        .map_or_default(Vec::clone);
    let mut used = vec![false; entries.len()];
    for finding in &findings {
        let found = entries
            .iter()
            .enumerate()
            .find(|(i, entry)| !used[*i] && matches(finding, entry));
        match found {
            Some((i, _)) => used[i] = true,
            None => panic!(
                "{name}: unexpected {} {} at {:?} {}: {:?}\nall: {}",
                finding.severity,
                finding.code.id(),
                finding.location.path.as_ref().map(PackPath::as_str),
                finding.location.json_path,
                finding.code.to_string(),
                describe(&findings),
            ),
        }
    }
    for (entry, used) in entries.iter().zip(used) {
        assert!(
            used,
            "{name}: expected {entry:?} not found\nall: {}",
            describe(&findings)
        );
    }
}

/// The findings, one per line.
pub fn describe(findings: &[&Diagnostic]) -> String {
    findings.iter().fold(String::new(), |mut out, f| {
        write!(
            out,
            "\n  {} {} {:?} {} {:?}",
            f.severity,
            f.code.id(),
            f.location.path.as_ref().map(PackPath::as_str),
            f.location.json_path,
            f.code.to_string()
        )
        .unwrap();
        out
    })
}
