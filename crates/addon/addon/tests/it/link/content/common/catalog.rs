//! The world of a crafting catalogue: the game's pack with a base catalogue below one behaviour
//! pack and one resource pack, linked.

#![allow(dead_code, reason = "each feature set uses part of the helpers")]

use bedrock_addon::diagnostic::{Diagnostics, Severity};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{LinkOptions, PackOrigin, PackRepository, PackSelection, WorldPacks};
use uuid::Uuid;

use super::{said_of, text};
use crate::link::common::{behavior_pack, bp, leak, resource_pack};

pub const FILE: &str = "item_catalog/crafting_item_catalog.json";
pub const GROUP: &str = "minecraft:crafting_items_catalog/categories/0/groups/0";

/// The header UUID of the game's own behaviour pack, whose catalogue is the base.
pub const VANILLA: Uuid = Uuid::from_u128(0xfe9f8597_5454_481a_8730_8d070a8e2e58);

pub const EMPTY: &str =
    r#"{"format_version": "1.21.60", "minecraft:crafting_items_catalog": {"categories": []}}"#;

/// A catalogue of one group `group` (its `group_identifier` object) of `construction` with
/// the JSON `items`.
pub fn catalog(group: &str, items: &str) -> String {
    format!(
        r#"{{"format_version": "1.21.60", "minecraft:crafting_items_catalog": {{"categories": [{{"category_name": "construction", "groups": [{{"group_identifier": {group}, "items": [{items}]}}]}}]}}}}"#
    )
}

/// An item `id` with the JSON `menu_category` (or none).
pub fn item(id: &str, menu: Option<&str>) -> String {
    let menu = menu.map_or_else(String::new, |menu| format!(r#", "menu_category": {menu}"#));
    format!(
        r#"{{"format_version": "1.21.60", "minecraft:item": {{"description": {{"identifier": "{id}"{menu}}}, "components": {{"minecraft:max_stack_size": 64}}}}}}"#
    )
}

/// The link findings of a world whose pack `bp 1` has `files`, above the game's pack with an
/// empty base catalogue, with the resource files `resource`.
pub fn link(
    files: &[(&'static str, &str)],
    resource: &[(&'static str, &str)],
    options: LinkOptions,
) -> Diagnostics {
    link_over(&[(FILE, EMPTY)], files, resource, options)
}

/// [`link`] over the game's pack with the files `base`, its base catalogue among them.
pub fn link_over(
    base: &[(&'static str, &str)],
    files: &[(&'static str, &str)],
    resource: &[(&'static str, &str)],
    options: LinkOptions,
) -> Diagnostics {
    let mut base = base
        .iter()
        .fold(bp(9), |pack, (path, text)| pack.file(path, leak(text)));
    base.uuid = VANILLA;
    let world = behavior_pack(1, files);
    let resources = resource_pack(2, resource);
    let select = |pack: &bedrock_addon::pack::Pack| PackSelection {
        pack_id: pack.id().uuid,
        version: pack.id().version.clone(),
        subpack: None,
    };
    let selected = WorldPacks {
        behavior: vec![select(&world)],
        resource: vec![select(&resources)],
    };
    let mut repository = PackRepository::new();
    repository.add_pack(base.open(), PackOrigin::Package);
    repository.add_pack(world, PackOrigin::User);
    repository.add_pack(resources, PackOrigin::User);
    let set = repository.stacks(&selected, LoadOptions::default());
    // No finding of the load: the base catalogue is there and every placed item is one.
    let loud: Vec<String> = set
        .behavior
        .crafting_catalog()
        .diagnostics()
        .filter(|finding| finding.severity >= Severity::Warning)
        .map(ToString::to_string)
        .collect();
    assert_eq!(loud, [] as [String; 0]);
    set.link_with(&options)
}

/// (code, severity, JSON path, vanilla text or the reference's name) of the findings in the
/// catalogue file.
pub fn told(found: &Diagnostics) -> Vec<(&'static str, Severity, String, String)> {
    found
        .iter()
        .filter(|finding| said_of(finding).2 == FILE)
        .map(|finding| {
            let said = said_of(finding);
            (said.0, said.1, said.3, text(finding).unwrap_or(said.5))
        })
        .collect()
}
