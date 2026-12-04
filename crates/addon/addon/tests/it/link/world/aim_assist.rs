//! The aim-assist preset a camera preset turns on and the categories an aim-assist preset
//! names. The blocks, entities and items an aim-assist document names are the pair modules';
//! its block tags and entity families are plain strings nothing checks.

#![allow(unused_imports, reason = "which tests compile depends on the features")]

use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::super::common::{hosted, link, link_with, stacks};
use super::common::{said, tells_no_reference, unresolved_error, unresolved_info};

#[cfg(feature = "camera")]
const PRESET_KIND: &str = "aim assist preset";

const CATEGORY_KIND: &str = "aim assist category";

pub(super) const PRESET: &str = "aim_assist/presets/p.json";

pub(super) const CATEGORIES: &str = "aim_assist/categories/c.json";

/// An aim-assist preset `demo:aim` at `version` with `members` after its identifier.
pub(super) fn preset(version: &str, members: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:aim_assist_preset": {{"identifier": "demo:aim"{members}}}}}"#
    )
}

/// A categories file with the categories `categories` (the elements of the array).
pub(super) fn categories(categories: &str) -> String {
    format!(
        r#"{{"format_version": "1.21.50", "minecraft:aim_assist_categories": {{"categories": [{categories}]}}}}"#
    )
}

#[cfg(feature = "camera")]
/// A camera preset `demo:cam` that turns on the aim-assist preset `aim`.
fn camera(aim: &str) -> String {
    format!(
        r#"{{"format_version": "1.21.60", "minecraft:camera_preset": {{"identifier": "demo:cam", "inherit_from": "minecraft:free", "aim_assist": {{"preset": "{aim}"}}}}}}"#
    )
}

/// A preset and a category that name `block`, `entity` and `item` in every member that names a
/// block, an entity or an item.
pub(super) fn naming(block: &str, entity: &str, item: &str) -> (String, String) {
    let aim = preset(
        "1.21.120",
        &format!(
            r#", "exclusion_settings": {{"blocks": ["{block}"], "entities": ["{entity}"]}}, "liquid_targeting_list": ["{item}"], "item_settings": {{"{item}": "minecraft:default"}}"#
        ),
    );
    let targets = categories(&format!(
        r#"{{"name": "demo:targets", "priorities": {{"entities": {{"{entity}": 1}}, "blocks": {{"{block}": 2}}}}}}"#
    ));
    (aim, targets)
}

#[cfg(feature = "camera")]
#[test]
fn an_aim_assist_preset_a_pack_defines_or_the_game_has_resolves_in_lower_case() {
    let aim = preset("1.21.120", "");
    // The source member is compared in lower case, as the game registers every name.
    for name in ["demo:aim", "Demo:Aim", "minecraft:aim_assist_default"] {
        let camera = camera(name);
        let found = link(
            &[(PRESET, aim.as_str()), ("cameras/presets/c.json", &camera)],
            &[],
        );
        assert_eq!(said(&found, &[PRESET_KIND]), [], "{name}");
    }
}

/// A host answers for a preset of the game the crate does not know.
#[cfg(feature = "camera")]
#[test]
fn a_host_answers_for_an_aim_assist_preset_of_the_game() {
    let camera = camera("minecraft:other_default");
    let found = link_with(
        &[("cameras/presets/c.json", &camera)],
        &[],
        hosted(&[
            ("aim assist preset", "minecraft:other_default"),
            ("camera preset", "minecraft:free"),
        ]),
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &[PRESET_KIND]), []);
}

#[cfg(feature = "camera")]
#[test]
fn an_aim_assist_preset_nothing_defines_is_an_information_at_the_member() {
    let (aim, camera) = (preset("1.21.120", ""), camera("demo:other"));
    let found = link(
        &[(PRESET, aim.as_str()), ("cameras/presets/c.json", &camera)],
        &[],
    );
    assert_eq!(
        said(&found, &[PRESET_KIND]),
        [unresolved_info(
            "cameras/presets/c.json",
            "minecraft:camera_preset/aim_assist/preset",
            PRESET_KIND,
            "demo:other"
        )]
    );
}

#[test]
fn a_category_a_pack_defines_or_the_game_has_resolves() {
    let aim = preset(
        "1.21.120",
        r#", "item_settings": {"minecraft:bow": "demo:ranged", "minecraft:stick": "Demo:Ranged", "minecraft:bucket": "minecraft:bucket"}, "default_item_settings": "minecraft:default", "hand_settings": "minecraft:empty_hand""#,
    );
    let ranged = categories(r#"{"name": "demo:ranged", "priorities": {}}"#);
    let found = link(&[(PRESET, aim.as_str()), (CATEGORIES, &ranged)], &[]);
    assert_eq!(said(&found, &[CATEGORY_KIND]), []);
}

/// A host answers for a category of the game the crate does not know.
#[test]
fn a_host_answers_for_a_category_of_the_game() {
    let aim = preset("1.21.120", r#", "hand_settings": "minecraft:fist""#);
    let found = link_with(
        &[(PRESET, aim.as_str())],
        &[],
        hosted(&[("aim assist category", "minecraft:fist")]),
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &[CATEGORY_KIND]), []);
}

#[test]
fn a_category_nothing_defines_is_an_error_at_each_member() {
    let aim = preset(
        "1.21.120",
        r#", "item_settings": {"minecraft:bow": "demo:a"}, "default_item_settings": "demo:b", "hand_settings": "demo:c""#,
    );
    let found = link(&[(PRESET, aim.as_str())], &[]);
    let at = |member: &str| format!("minecraft:aim_assist_preset/{member}");
    assert_eq!(
        said(&found, &[CATEGORY_KIND]),
        [
            unresolved_error(
                PRESET,
                &at("item_settings/minecraft:bow"),
                CATEGORY_KIND,
                "demo:a"
            ),
            unresolved_error(
                PRESET,
                &at("default_item_settings"),
                CATEGORY_KIND,
                "demo:b"
            ),
            unresolved_error(PRESET, &at("hand_settings"), CATEGORY_KIND, "demo:c"),
        ]
    );
}

/// The game's own categories are the crate's list only while no host answers: a host that does
/// not have one is believed.
#[test]
fn with_a_host_a_category_of_the_game_the_host_does_not_have_is_missing() {
    let aim = preset("1.21.120", r#", "hand_settings": "minecraft:default""#);
    let found = link_with(
        &[(PRESET, aim.as_str())],
        &[],
        hosted(&[]),
        LinkOptions::default(),
    );
    assert_eq!(
        said(&found, &[CATEGORY_KIND]),
        [unresolved_error(
            PRESET,
            "minecraft:aim_assist_preset/hand_settings",
            CATEGORY_KIND,
            "minecraft:default"
        )]
    );
}

/// Without the module of a target kind its names are not looked up.
#[cfg(not(any(feature = "block_server", feature = "entity_server", feature = "item")))]
#[test]
fn without_the_modules_of_the_targets_no_name_is_told() {
    let (aim, targets) = naming("demo:lamp", "demo:pet", "demo:wand");
    let found = link(
        &[(PRESET, aim.as_str()), (CATEGORIES, targets.as_str())],
        &[],
    );
    assert_eq!(said(&found, &["block", "entity", "item"]), []);
}

/// Block tags and entity families are plain strings.
#[test]
fn the_block_tags_and_the_entity_families_of_aim_assist_are_not_checked() {
    let preset = r#"{"format_version": "1.21.120", "minecraft:aim_assist_preset": {"identifier": "demo:aim", "exclusion_settings": {"block_tags": ["no_such_tag"], "entity_type_families": ["no_such_family"]}}}"#;
    let categories = r#"{"format_version": "1.21.50", "minecraft:aim_assist_categories": {"categories": [{"name": "demo:targets", "priorities": {"block_tags": {"no_such_tag": 1}, "entity_type_families": {"no_such_family": 2}}}]}}"#;
    let set = stacks(
        &[
            ("aim_assist/presets/p.json", preset),
            ("aim_assist/categories/c.json", categories),
        ],
        &[],
        LoadOptions::default(),
    );
    let aim = set.behavior.aim_assist();
    assert_eq!((aim.presets.len(), aim.categories.len()), (1, 1));
    tells_no_reference(aim.diagnostics(), &set.link());
}
