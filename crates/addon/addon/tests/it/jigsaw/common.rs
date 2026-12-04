//! What the jigsaw stack and link tests share: packs and stacks of the family's fixture trees,
//! and their `expected.json`.
//!
//! A fixture is a folder of the family's `tests/fixtures/`: either one behaviour-pack tree
//! (`worldgen/…`) or, for a stack, `stack/<n>_<pack>/worldgen/…` with `0_…` the highest
//! priority. `expected.json` (the family's `expected.rs`) lists what the load gives.

#![allow(dead_code, reason = "each test module uses part of the helpers")]

use std::path::{Path, PathBuf};

use bedrock_addon::json::Value;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{Behavior, OpenOptions, Pack, PackOrigin, PackStack};
use bedrock_addon::storage::PackPath;
use uuid::Uuid;

use super::expected::check_expected;

/// The fixture directory `<name>` of the jigsaw family.
pub fn fixture_dir(name: &str) -> PathBuf {
    bedrock_addon_test_support::fixture::of("families/jigsaw").join(name)
}

/// A fixture file's bytes.
pub fn fixture(rest: &str) -> Vec<u8> {
    let path = fixture_dir(rest);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A format-2 behaviour-pack manifest.
pub fn manifest(uuid: u128, name: &str) -> String {
    format!(
        r#"{{"format_version": 2, "header": {{"name": "{name}", "uuid": "{}", "version": [1, 0, 0], "min_engine_version": [1, 26, 20]}}, "modules": [{{"type": "data", "uuid": "{}", "version": [1, 0, 0]}}]}}"#,
        Uuid::from_u128(uuid),
        Uuid::from_u128(uuid + 1000),
    )
}

/// Every file below `dir`, by its path relative to `dir`.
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

/// A pack from its files (a manifest is added).
pub fn pack(uuid: u128, files: Vec<(String, Vec<u8>)>) -> Pack {
    let mut all = vec![(
        PackPath::new("manifest.json").unwrap(),
        manifest(uuid, &format!("pack {uuid}")).into_bytes(),
    )];
    all.extend(
        files
            .into_iter()
            .map(|(path, bytes)| (PackPath::new(&path).expect("a pack path"), bytes)),
    );
    let options = OpenOptions {
        origin: PackOrigin::User,
        ..OpenOptions::default()
    };
    Pack::from_files(all, &options).expect("the pack opens")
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

/// Loads a fixture and checks it against its `expected.json`; the stack, for further checks.
#[track_caller]
pub fn load_fixture(name: &str) -> PackStack<Behavior> {
    let stack = stack(fixture_packs(name));
    let expected: Value = bedrock_addon::json::parse::parse_bytes(
        &fixture(&format!("{name}/expected.json")),
        bedrock_addon::json::parse::Options::default(),
    )
    .expect("expected.json is JSON");
    check_expected(name, stack.jigsaw(), &expected);
    stack
}

/// A document of `version` with `payload` under `key`.
pub fn document(version: &str, key: &str, payload: &str) -> String {
    format!(r#"{{"format_version": "{version}", "{key}": {payload}}}"#)
}
