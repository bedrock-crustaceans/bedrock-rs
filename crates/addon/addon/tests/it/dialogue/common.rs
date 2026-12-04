//! What the dialogue stack tests share: the fixture packs of the dialogue family, read as a
//! behaviour stack and checked against their `expected.json`.
//!
//! A fixture is `tests/fixtures/<name>/` of the dialogue family: one behaviour-pack tree
//! (`dialogue/…`) or, for a stack, `stack/<n>_<pack>/dialogue/…` with `0_…` the highest
//! priority. A pack folder may hold its own `manifest.json`; otherwise one is generated
//! (`min_engine_version` 1.26.20). `expected.json` lists the effective scene tags in load order
//! (`scenes`), the rejected count (`rejected`) and every finding at every severity
//! (`diagnostics`: `code` and `severity`, and `path`, `json_path` and `text` when given).

#![allow(dead_code, reason = "each test module uses part of the helpers")]

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use bedrock_addon::diagnostic::{Diagnostic, Severity};
use bedrock_addon::document::{Document, Registry};
use bedrock_addon::families::dialogue::DialogueScene;
use bedrock_addon::id::DialogueSceneTag;
use bedrock_addon::json::Value;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{Behavior, OpenOptions, Pack, PackOrigin, PackStack};
use bedrock_addon::storage::PackPath;
use uuid::Uuid;

/// The fixture directory `<name>` of the dialogue family.
pub fn fixture_dir(name: &str) -> PathBuf {
    bedrock_addon_test_support::fixture::of("families/dialogue").join(name)
}

/// The `expected.json` of the fixture `name`.
pub fn expected(name: &str) -> Value {
    let path = fixture_dir(name).join("expected.json");
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    bedrock_addon::json::parse::parse_bytes(&bytes, bedrock_addon::json::parse::Options::default())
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
    let expected_tags: Vec<String> = member(expected, "scenes")
        .and_then(Value::as_array)
        .map_or_default(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        });
    let findings: Vec<&Diagnostic> = registry.diagnostics().collect();
    assert_eq!(
        tags,
        expected_tags,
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
                "{name}: unexpected {} {} at {:?} {}\nall: {}",
                finding.severity,
                finding.code.id(),
                finding.location.path.as_ref().map(PackPath::as_str),
                finding.location.json_path,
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
fn describe(findings: &[&Diagnostic]) -> String {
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

/// A format-2 behaviour-pack manifest with `min_engine_version` 1.26.20.
pub fn manifest(uuid: u128, name: &str) -> String {
    format!(
        r#"{{"format_version": 2, "header": {{"name": "{name}", "uuid": "{}", "version": [1, 0, 0], "min_engine_version": [1, 26, 20]}}, "modules": [{{"type": "data", "uuid": "{}", "version": [1, 0, 0]}}]}}"#,
        Uuid::from_u128(uuid),
        Uuid::from_u128(uuid + 1000),
    )
}

/// Every file below `dir`, by its path relative to `base`.
fn files(dir: &Path, base: &Path, out: &mut Vec<(String, Vec<u8>)>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            files(&path, base, out);
        } else {
            let relative = path.strip_prefix(base).unwrap().to_string_lossy();
            let relative = relative.replace('\\', "/");
            if relative != "expected.json" {
                out.push((relative, std::fs::read(&path).unwrap()));
            }
        }
    }
}

/// A pack of `origin` from its files (a manifest is added unless one is among them).
pub fn pack_of(uuid: u128, files: Vec<(String, Vec<u8>)>, origin: PackOrigin) -> Pack {
    let mut all = Vec::new();
    if !files.iter().any(|(path, _)| path == "manifest.json") {
        all.push((
            PackPath::new("manifest.json").unwrap(),
            manifest(uuid, &format!("pack {uuid}")).into_bytes(),
        ));
    }
    all.extend(
        files
            .into_iter()
            .map(|(path, bytes)| (PackPath::new(&path).expect("a pack path"), bytes)),
    );
    let options = OpenOptions {
        origin,
        ..OpenOptions::default()
    };
    Pack::from_files(all, &options).expect("the pack opens")
}

/// A user pack from its files.
pub fn pack(uuid: u128, files: Vec<(String, Vec<u8>)>) -> Pack {
    pack_of(uuid, files, PackOrigin::User)
}

/// The packs of a fixture, top first.
pub fn fixture_packs(name: &str) -> Vec<Pack> {
    let dir = fixture_dir(name);
    let stack = dir.join("stack");
    if stack.is_dir() {
        let mut members: Vec<PathBuf> = std::fs::read_dir(&stack)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.is_dir())
            .collect();
        members.sort();
        members
            .iter()
            .enumerate()
            .map(|(i, member)| {
                let mut found = Vec::new();
                files(member, member, &mut found);
                pack(10 * (i as u128 + 1), found)
            })
            .collect()
    } else {
        let mut found = Vec::new();
        files(&dir, &dir, &mut found);
        vec![pack(10, found)]
    }
}

/// A behaviour stack of `packs`, top first.
pub fn stack(packs: Vec<Pack>) -> PackStack<Behavior> {
    PackStack::<Behavior>::of(packs, LoadOptions::default()).expect("a behaviour stack")
}

/// A behaviour stack of `packs`, top first, that keeps shadowed definitions.
pub fn stack_keeping_shadowed(packs: Vec<Pack>) -> PackStack<Behavior> {
    let options = LoadOptions {
        keep_shadowed: true,
        ..LoadOptions::default()
    };
    PackStack::<Behavior>::of(packs, options).expect("a behaviour stack")
}

/// Loads a fixture and checks it against its `expected.json`; the stack, for further checks.
#[track_caller]
pub fn load_fixture(name: &str) -> PackStack<Behavior> {
    let stack = stack_keeping_shadowed(fixture_packs(name));
    check_expected(name, stack.dialogue(), &expected(name));
    stack
}

/// The effective scene `tag` of a registry.
#[track_caller]
pub fn scene<'r>(registry: &'r Registry<DialogueScene>, tag: &str) -> &'r Document<DialogueScene> {
    registry
        .get(&DialogueSceneTag::parse(tag))
        .unwrap_or_else(|| panic!("no scene {tag}"))
}
