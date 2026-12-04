//! The pack fragments of the stack that the determinism tests and the writer's round-trip suite
//! load: the folder `tests/fixtures/determinism/` of every family crate that has one. A
//! fragment's files are pack-relative paths (`determinism.rs` says how they are placed); each
//! family keeps the documents of its own format there.

#![allow(dead_code, reason = "each test binary uses part of the helpers")]

use std::path::{Path, PathBuf};

/// The `determinism/` fragment of every family crate that has one, sorted by path.
pub fn family_fragments() -> Vec<PathBuf> {
    let families = Path::new(env!("CARGO_MANIFEST_DIR")).join("../families");
    let mut found: Vec<PathBuf> = std::fs::read_dir(&families)
        .expect("the family crates")
        .map(|entry| entry.expect("a family crate").file_name())
        .map(|name| {
            bedrock_addon_test_support::fixture::of(&format!("families/{}", name.to_string_lossy()))
                .join("determinism")
        })
        .filter(|fragment| fragment.is_dir())
        .collect();
    found.sort();
    found
}

/// A fragment of this crate's own, the folder `name` below its `tests/fixtures/`.
pub fn own_fragment(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// Every folder named `determinism` below the `tests/fixtures/` of an add-on crate (the
/// composing crate, the family crates, the shared crates), sorted.
pub fn every_determinism_folder() -> Vec<PathBuf> {
    let addon = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut crates = vec![addon.join("addon")];
    for group in ["families", "shared"] {
        for entry in std::fs::read_dir(addon.join(group)).expect("a crate group") {
            crates.push(entry.expect("a crate").path());
        }
    }
    let mut found = Vec::new();
    let mut dirs: Vec<PathBuf> = crates
        .iter()
        .map(|krate| krate.join("tests/fixtures"))
        .filter(|fixtures| fixtures.is_dir())
        .collect();
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).expect("a fixture folder") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                if path.file_name().is_some_and(|name| name == "determinism") {
                    found.push(path.clone());
                }
                dirs.push(path);
            }
        }
    }
    found.sort();
    found
}
