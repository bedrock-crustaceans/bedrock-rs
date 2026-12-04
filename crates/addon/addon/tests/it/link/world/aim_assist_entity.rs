//! The entities an aim-assist document names: the entities a preset excludes and the entities
//! a category gives a priority, by their identifier without an event.

#![allow(unused_imports, reason = "which tests compile depends on the features")]

use bedrock_addon::pack::LinkOptions;

use super::super::common::{hosted, link, link_with};
use super::aim_assist::{CATEGORIES, PRESET, naming};
use super::common::{entity, said, unresolved_error, unresolved_info};

/// The category of [`naming`]'s priorities.
const CATEGORY: &str = "minecraft:aim_assist_categories/categories/0/priorities";

/// The aim-assist preset of [`naming`].
const AIM: &str = "minecraft:aim_assist_preset";

#[test]
fn an_entity_a_pack_defines_or_the_game_has_resolves_in_its_normalised_form() {
    let defined = entity("demo:pet");
    for name in [
        "demo:pet",
        "Demo:Pet<minecraft:entity_born>",
        "minecraft:pig",
        "minecraft:PIG<minecraft:entity_born>",
    ] {
        let (aim, targets) = naming("demo:lamp", name, "demo:wand");
        let found = link(
            &[
                ("entities/pet.json", defined.as_str()),
                (PRESET, aim.as_str()),
                (CATEGORIES, targets.as_str()),
            ],
            &[],
        );
        assert_eq!(said(&found, &["entity"]), [], "{name}");
    }
}

/// The keys of a category's priorities and of a preset's `item_settings` are no references the
/// game's validator holds (`CategoryPriorities`: an associative container with no key
/// constraint): the game keeps them silently, so a finding there is ours, an information.
#[test]
fn an_entity_nothing_defines_is_told_at_each_member() {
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
        said(&found, &["entity"]),
        [
            unresolved_info(
                CATEGORIES,
                &format!("{CATEGORY}/entities/demo:Pet<minecraft:entity_born>"),
                "entity",
                "demo:Pet<minecraft:entity_born>"
            ),
            unresolved_error(
                PRESET,
                &format!("{AIM}/exclusion_settings/entities/0"),
                "entity",
                "demo:Pet<minecraft:entity_born>"
            )
        ]
    );
}

#[test]
fn a_host_is_asked_for_the_normalised_name_of_an_entity() {
    let (aim, targets) = naming(
        "demo:Lamp",
        "demo:Pet<minecraft:entity_born>",
        "demo:Wand:3",
    );
    let found = link_with(
        &[(PRESET, aim.as_str()), (CATEGORIES, targets.as_str())],
        &[],
        hosted(&[("entity", "demo:pet")]),
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &["entity"]), []);
}

/// An entry of a 1.21.50 `exclusion_list` is a block or an entity: it resolves as either, and
/// one that is neither is told once, where the file has it.
#[cfg(feature = "block_server")]
#[test]
fn an_entry_of_an_old_exclusion_list_is_a_block_or_an_entity() {
    let aim = super::aim_assist::preset(
        "1.21.50",
        r#", "exclusion_list": ["minecraft:stone", "minecraft:pig", "demo:neither"]"#,
    );
    let found = link(&[(PRESET, aim.as_str())], &[]);
    assert_eq!(
        said(&found, &["block", "entity", "block or entity"]),
        [unresolved_error(
            PRESET,
            "minecraft:aim_assist_preset/exclusion_list/2",
            "block or entity",
            "demo:neither"
        )]
    );
}

/// The identifier of the game's `pillager_patrol` spawn rules is no
/// entity an aim-assist preset can exclude.
#[cfg(feature = "block_server")]
#[test]
fn the_identifier_of_the_game_s_patrol_spawn_rules_is_no_entity() {
    let aim = super::aim_assist::preset(
        "1.21.50",
        r#", "exclusion_list": ["minecraft:pig", "minecraft:pillager_patrol"]"#,
    );
    let found = link(&[(PRESET, aim.as_str())], &[]);
    assert_eq!(
        said(&found, &["block", "entity", "block or entity"]),
        [unresolved_error(
            PRESET,
            "minecraft:aim_assist_preset/exclusion_list/1",
            "block or entity",
            "minecraft:pillager_patrol"
        )]
    );
}
