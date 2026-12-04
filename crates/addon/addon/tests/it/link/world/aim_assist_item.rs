//! The items an aim-assist preset names: its liquid targeting list and the keys of its
//! `item_settings`, by their identifier without an auxiliary value.

#![allow(unused_imports, reason = "which tests compile depends on the features")]

use bedrock_addon::pack::LinkOptions;

use super::super::common::{hosted, link, link_with};
use super::aim_assist::{CATEGORIES, PRESET, naming};
use super::common::{item, said, unresolved_error, unresolved_info};

/// The aim-assist preset of [`naming`].
#[cfg(feature = "block_server")]
const AIM: &str = "minecraft:aim_assist_preset";

#[test]
fn an_item_a_pack_defines_or_the_game_has_resolves_in_its_normalised_form() {
    let defined = item("demo:wand");
    for name in [
        "demo:wand",
        "Demo:Wand:3",
        "minecraft:bucket",
        "minecraft:Bucket:1",
    ] {
        let (aim, targets) = naming("demo:lamp", "demo:pet", name);
        let found = link(
            &[
                ("items/wand.json", defined.as_str()),
                (PRESET, aim.as_str()),
                (CATEGORIES, targets.as_str()),
            ],
            &[],
        );
        assert_eq!(said(&found, &["item"]), [], "{name}");
    }
}

/// The keys of a category's priorities and of a preset's `item_settings` are no references the
/// game's validator holds (`CategoryPriorities`: an associative container with no key
/// constraint): the game keeps them silently, so a finding there is ours, an information.
// An item may be the item of a block: without the block family no item is told missing.
#[cfg(feature = "block_server")]
#[test]
fn an_item_nothing_defines_is_told_at_each_member() {
    let (aim, targets) = naming(
        "demo:Lamp",
        "demo:Pet<minecraft:entity_born>",
        "demo:Wand:3",
    );
    let found = link(
        &[(PRESET, aim.as_str()), (CATEGORIES, targets.as_str())],
        &[],
    );
    assert_eq!(
        said(&found, &["item"]),
        [
            unresolved_error(
                PRESET,
                &format!("{AIM}/liquid_targeting_list/0"),
                "item",
                "demo:Wand:3"
            ),
            unresolved_info(
                PRESET,
                &format!("{AIM}/item_settings/demo:Wand:3"),
                "item",
                "demo:Wand:3"
            )
        ]
    );
}

// An item may be the item of a block: without the block family no item is told missing.
#[cfg(feature = "block_server")]
#[test]
fn a_host_is_asked_for_the_normalised_name_of_an_item() {
    let (aim, targets) = naming(
        "demo:Lamp",
        "demo:Pet<minecraft:entity_born>",
        "demo:Wand:3",
    );
    let found = link_with(
        &[(PRESET, aim.as_str()), (CATEGORIES, targets.as_str())],
        &[],
        hosted(&[("item", "demo:wand")]),
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &["item"]), []);
}
