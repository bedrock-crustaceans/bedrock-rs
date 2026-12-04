//! A fixture's `expected.json`: what loading its tree gives, the identifiers of each collection
//! and the findings (code, severity, and when given the file, the JSON path and the text). JSON
//! because the crate has no TOML reader:
//!
//! ```json
//! { "loaded": { "structures": ["demo:a"], "pools": [], "structure_sets": [], "processors": [],
//!               "metadata": ["worldgen/metadata/a.dat"] },
//!   "diagnostics": [ { "code": "core/unrecognized_field", "severity": "warning",
//!                      "path": "worldgen/structures/a.json", "text": "…" } ] }
//! ```
//!
//! Every finding at warning level or above must match one listed entry, and every listed entry
//! (information ones included) one finding.
//!
//! The family's tests and `bedrock_addon`'s stack tests both include this file.

#![allow(dead_code, reason = "each test binary uses part of the helpers")]

use std::fmt::Write as _;

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_jigsaw::Jigsaw;
use bedrock_addon_json::Value;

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

/// Compares the group with the expected identifiers and findings.
#[track_caller]
pub fn check_expected(name: &str, jigsaw: &Jigsaw, expected: &Value) {
    let loaded = member(expected, "loaded").expect("expected.json has `loaded`");
    let ids = |key: &str, actual: Vec<String>| {
        let mut want = strings(loaded, key);
        want.sort();
        let mut actual = actual;
        actual.sort();
        assert_eq!(actual, want, "{name}: {key}");
    };
    ids(
        "structures",
        jigsaw
            .structures
            .iter()
            .map(|(id, _)| id.as_str().to_owned())
            .collect(),
    );
    ids(
        "pools",
        jigsaw
            .pools
            .iter()
            .map(|(id, _)| id.as_str().to_owned())
            .collect(),
    );
    ids(
        "structure_sets",
        jigsaw
            .structure_sets
            .iter()
            .map(|(id, _)| id.as_str().to_owned())
            .collect(),
    );
    ids(
        "processors",
        jigsaw
            .processors
            .iter()
            .map(|(id, _)| id.as_str().to_owned())
            .collect(),
    );
    ids(
        "metadata",
        jigsaw
            .metadata
            .iter()
            .map(|(path, _)| path.as_str().to_owned())
            .collect(),
    );
    let entries: Vec<Value> = member(expected, "diagnostics")
        .and_then(Value::as_array)
        .map_or_default(Vec::clone);
    let findings: Vec<&Diagnostic> = jigsaw.diagnostics().collect();
    let mut used = vec![false; entries.len()];
    for finding in &findings {
        let found = entries
            .iter()
            .enumerate()
            .find(|(i, entry)| !used[*i] && matches(finding, entry));
        match found {
            Some((i, _)) => used[i] = true,
            None if finding.severity >= Severity::Warning => panic!(
                "{name}: unexpected {} {} at {:?} {}: {}\nall: {}",
                finding.severity,
                finding.code.id(),
                finding.location.path.as_ref().map(PackPath::as_str),
                finding.location.json_path,
                finding.code,
                describe(&findings),
            ),
            None => {}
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
            "\n  {} {} {:?} {} {}",
            f.severity,
            f.code.id(),
            f.location.path.as_ref().map(PackPath::as_str),
            f.location.json_path,
            f.code
        )
        .unwrap();
        out
    })
}
