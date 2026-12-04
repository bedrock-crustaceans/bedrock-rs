//! The world of a loot table: one behaviour pack with the table files, linked.

#![allow(dead_code, reason = "each feature set uses part of the helpers")]

use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::said;
use crate::link::common::stacks;

pub const FILE: &str = "loot_tables/refs.json";

/// The link findings of a world whose behaviour pack must load every loot table it has.
pub fn linked(
    behavior: &[(&'static str, &str)],
    load: LoadOptions,
    options: LinkOptions,
) -> bedrock_addon::diagnostic::Diagnostics {
    let set = stacks(behavior, &[], load);
    let tables = behavior
        .iter()
        .filter(|(path, _)| path.starts_with("loot_tables/"))
        .count();
    assert_eq!(set.behavior.loot_tables().iter().count(), tables);
    set.link_with(&options)
}

pub fn link(behavior: &[(&'static str, &str)]) -> bedrock_addon::diagnostic::Diagnostics {
    linked(behavior, LoadOptions::default(), LinkOptions::default())
}

/// A table of one pool with the JSON `entries`.
pub fn table(entries: &str) -> String {
    format!(r#"{{"pools": [{{"rolls": 1, "entries": [{entries}]}}]}}"#)
}

/// The paths of the findings about a reference of one of `kinds`, sorted.
pub fn paths(found: &bedrock_addon::diagnostic::Diagnostics, kinds: &[&str]) -> Vec<String> {
    let mut paths: Vec<String> = said(found, kinds).into_iter().map(|said| said.3).collect();
    paths.sort();
    paths
}

/// A table with an element the reader leaves out before each element that names something
/// missing, at every level: a pool, a condition and an entry that are no object, an entry
/// of an unknown type, a function and a condition that are no object or of an unknown name,
/// and the same in the table an entry nests.
pub const LEFT_OUT: &str = r#"{"pools": [
    7,
    {"rolls": 1,
     "conditions": [7, {"condition": "killed_by_entity", "entity_type": "demo:none_p"}],
     "entries": [
        7,
        {"type": "bogus"},
        {"type": "loot_table", "name": "loot_tables/none_a.json",
         "conditions": [{"condition": "no_such"}, {"condition": "entity_killed", "entity_type": "demo:none_e"}]},
        {"type": "item", "name": "minecraft:chest", "functions": [
            7,
            {"function": "no_such"},
            {"function": "fill_container", "loot_table": "loot_tables/none_b.json",
             "conditions": [7, {"condition": "killed_by_entity", "entity_type": "demo:none_f"}]}]},
        {"type": "empty", "pools": [
            7,
            {"rolls": 1, "entries": [7, {"type": "loot_table", "name": "loot_tables/none_c.json"}]}]}
     ]}
]}"#;
