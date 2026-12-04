//! The resource stacks of the JSON UI stack tests: in-memory packs, and the fixture cases of
//! several packs held to their `expected.json` (the family's `expected.rs`).

#![allow(dead_code, reason = "each test module uses part of the helpers")]

use bedrock_addon::pack::{OpenOptions, Pack, PackStack, Resource};
use bedrock_addon::storage::PackPath;
use bedrock_addon_test_support::files_below;

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use super::expected::*;

impl HasUi for PackStack<Resource> {
    fn ui(&self) -> &Ui {
        PackStack::ui(self)
    }
}

/// A format-2 resource-pack manifest for pack `n`.
fn manifest(n: u128) -> String {
    let uuid = uuid::Uuid::from_u128(n + 1);
    let module = uuid::Uuid::from_u128((n + 1) ^ (0xabcd_u128 << 64));
    format!(
        r#"{{"format_version": 2, "header": {{"name": "pack {n}", "description": "", "uuid": "{uuid}", "version": [1, 0, 0], "min_engine_version": [1, 21, 0]}}, "modules": [{{"type": "resources", "uuid": "{module}", "version": [1, 0, 0]}}]}}"#
    )
}

/// Resource pack `n` holding `files`.
pub fn pack_of(n: usize, files: Vec<(String, Vec<u8>)>) -> Pack {
    let mut all: Vec<(PackPath, bytes::Bytes)> = vec![(
        PackPath::from_static("manifest.json"),
        bytes::Bytes::from(manifest(n as u128)),
    )];
    all.extend(
        files
            .into_iter()
            .filter(|(path, _)| path != "manifest.json")
            .map(|(path, bytes)| (PackPath::new(&path).unwrap(), bytes::Bytes::from(bytes))),
    );
    Pack::from_files(all, &OpenOptions::default()).expect("the pack opens")
}

/// A resource stack of in-memory packs, given lowest priority first.
pub fn stack_of(packs: &[&[(&str, &str)]]) -> PackStack<Resource> {
    let mut packs: Vec<Pack> = packs
        .iter()
        .enumerate()
        .map(|(n, files)| {
            pack_of(
                n,
                files
                    .iter()
                    .map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec()))
                    .collect(),
            )
        })
        .collect();
    packs.reverse();
    PackStack::of(packs, bedrock_addon::load::LoadOptions::default()).expect("resource packs")
}

/// The stack of fixture case `case`, and how many packs it has.
pub fn case_stack(case: &str) -> (PackStack<Resource>, usize) {
    let mut packs: Vec<Pack> = case_packs(case)
        .iter()
        .enumerate()
        .map(|(n, folder)| pack_of(n, files_below(folder)))
        .collect();
    let count = packs.len();
    packs.reverse();
    (
        PackStack::of(packs, bedrock_addon::load::LoadOptions::default()).expect("resource packs"),
        count,
    )
}

/// Loads fixture case `case` as a stack and holds it to its `expected.json`.
pub fn check(case: &str) -> PackStack<Resource> {
    let (stack, count) = case_stack(case);
    hold_to_expected(case, stack.ui(), count);
    stack
}

/// A stack of one pack that lists `ui/a.json` holding `text`.
pub fn one_file(text: &str) -> PackStack<Resource> {
    stack_of(&[&[
        ("ui/_ui_defs.json", r#"{ "ui_defs": ["ui/a.json"] }"#),
        ("ui/a.json", text),
    ]])
}
