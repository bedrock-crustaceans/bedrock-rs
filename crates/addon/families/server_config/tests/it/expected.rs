//! The fixture rows of the family and the findings each must give: a row is a small server
//! root under `tests/fixtures/<kind>/<row>/` (`config/…`, `server.properties`) with
//! `expected.toml`, every finding the server prints for it (code, severity, phase, file, path
//! and, where the server has one, its text), each mirroring a run of BDS 1.26.36.1.

#![allow(dead_code, reason = "each test binary uses part of the helpers")]

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use bedrock_addon_core::diagnostic::{Diagnostic, Phase};

/// The server root of row `name` of fixture kind `kind` (`script_config`, `server_properties`).
pub fn fixture(kind: &str, name: &str) -> PathBuf {
    bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR"))
        .join(kind)
        .join(name)
}

/// The names of every row of fixture kind `kind`, sorted.
pub fn rows(kind: &str) -> Vec<String> {
    let dir = bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR")).join(kind);
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// The `[[table]]`s of a fixture's TOML file, in order: `key = "string"`, `key = true` and
/// `key = false` lines; strings are JSON strings.
pub fn tables(path: &Path) -> Vec<(String, HashMap<String, String>)> {
    let text = fs::read_to_string(path).unwrap();
    let mut tables: Vec<(String, HashMap<String, String>)> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix("[[").and_then(|l| l.strip_suffix("]]")) {
            tables.push((name.to_owned(), HashMap::new()));
            continue;
        }
        let (key, value) = line.split_once(" = ").expect("key = value");
        let value = if value.starts_with('"') {
            bedrock_addon_json::parse::string_literal(value).unwrap()
        } else {
            value.to_owned()
        };
        tables.last_mut().unwrap().1.insert(key.to_owned(), value);
    }
    tables
}

/// One finding, in `expected.toml`'s terms.
#[derive(Clone, Debug)]
pub struct Finding {
    pub code: String,
    pub severity: String,
    pub phase: String,
    pub file: String,
    pub path: String,
    /// The code's text; in an expectation, `None` when the finding is ours and has no
    /// text of the server's to pin.
    pub text: Option<String>,
}

impl PartialEq for Finding {
    fn eq(&self, other: &Self) -> bool {
        let text = match (&self.text, &other.text) {
            (Some(a), Some(b)) => a == b,
            _ => true,
        };
        text && (
            &self.code,
            &self.severity,
            &self.phase,
            &self.file,
            &self.path,
        ) == (
            &other.code,
            &other.severity,
            &other.phase,
            &other.file,
            &other.path,
        )
    }
}

fn phase(phase: Phase) -> &'static str {
    match phase {
        Phase::Read | Phase::Parse => "parse",
        Phase::Validate => "validate",
        Phase::Link => "link",
        _ => "other",
    }
}

/// `diagnostics` in `expected.toml`'s terms.
pub fn seen<'a>(diagnostics: impl IntoIterator<Item = &'a Diagnostic>) -> Vec<Finding> {
    diagnostics
        .into_iter()
        .map(|d| Finding {
            code: d.code.id().to_owned(),
            severity: d.severity.to_string(),
            phase: phase(d.phase).to_owned(),
            file: d.location.path.as_ref().map_or_default(ToString::to_string),
            path: d.location.json_path.to_string(),
            text: Some(d.code.to_string()),
        })
        .collect()
}

/// The findings the `expected.toml` of the row at `root` lists for `phases`, in order.
pub fn expected(root: &Path, phases: &[&str]) -> Vec<Finding> {
    tables(&root.join("expected.toml"))
        .into_iter()
        .map(|(table, mut keys)| {
            assert_eq!(table, "diagnostic");
            Finding {
                code: keys.remove("code").unwrap(),
                severity: keys.remove("severity").unwrap(),
                phase: keys.remove("phase").unwrap(),
                file: keys.remove("file").unwrap(),
                path: keys.remove("path").unwrap(),
                text: keys.remove("text"),
            }
        })
        .filter(|finding| phases.contains(&finding.phase.as_str()))
        .collect()
}
