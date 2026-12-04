//! The world of an item: one behaviour pack with the item files, and one resource pack,
//! linked.

#![allow(dead_code, reason = "each feature set uses part of the helpers")]

use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::item;
use crate::link::common::stacks;

pub const FILE: &str = "items/wand.json";
pub const COMPONENTS: &str = "minecraft:item/components";

/// The link findings of a world whose behaviour pack must load `items` items.
pub fn linked(
    behavior: &[(&'static str, &str)],
    resource: &[(&'static str, &str)],
    load: LoadOptions,
    options: LinkOptions,
) -> bedrock_addon::diagnostic::Diagnostics {
    let set = stacks(behavior, resource, load);
    let items = behavior
        .iter()
        .filter(|(path, _)| path.starts_with("items/"))
        .count();
    let loaded = set.behavior.items();
    let beta = loaded
        .beta()
        .map_or(0, bedrock_addon::document::Registry::len);
    assert_eq!(
        loaded.len() + beta,
        items,
        "{:#?}",
        loaded
            .diagnostics()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    );
    set.link_with(&options)
}

pub fn link(
    behavior: &[(&'static str, &str)],
    resource: &[(&'static str, &str)],
) -> bedrock_addon::diagnostic::Diagnostics {
    linked(
        behavior,
        resource,
        LoadOptions::default(),
        LinkOptions::default(),
    )
}

pub fn wand(components: &str) -> String {
    item("demo:wand", components)
}
