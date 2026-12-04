//! The blocks an aim-assist document names: the blocks a preset excludes and the blocks a
//! category gives a priority.

use bedrock_addon::pack::LinkOptions;

use super::super::common::{hosted, link, link_with};
use super::aim_assist::{CATEGORIES, PRESET, naming};
use super::common::{block, said, unresolved_error, unresolved_info};

/// The category of [`naming`]'s priorities.
const CATEGORY: &str = "minecraft:aim_assist_categories/categories/0/priorities";

/// The aim-assist preset of [`naming`].
const AIM: &str = "minecraft:aim_assist_preset";

#[test]
fn a_block_a_pack_defines_or_the_game_has_resolves_in_its_normalised_form() {
    let defined = block("demo:lamp");
    for name in [
        "demo:lamp",
        "Demo:Lamp",
        "minecraft:stone",
        "minecraft:STONE",
    ] {
        let (aim, targets) = naming(name, "demo:pet", "demo:wand");
        let found = link(
            &[
                ("blocks/lamp.json", defined.as_str()),
                (PRESET, aim.as_str()),
                (CATEGORIES, targets.as_str()),
            ],
            &[],
        );
        assert_eq!(said(&found, &["block"]), [], "{name}");
    }
}

/// The keys of a category's priorities and of a preset's `item_settings` are no references the
/// game's validator holds (`CategoryPriorities`: an associative container with no key
/// constraint): the game keeps them silently, so a finding there is ours, an information.
#[test]
fn a_block_nothing_defines_is_told_at_each_member() {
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
        said(&found, &["block"]),
        [
            unresolved_info(
                CATEGORIES,
                &format!("{CATEGORY}/blocks/demo:Lamp"),
                "block",
                "demo:Lamp"
            ),
            unresolved_error(
                PRESET,
                &format!("{AIM}/exclusion_settings/blocks/0"),
                "block",
                "demo:Lamp"
            )
        ]
    );
}

#[test]
fn a_host_is_asked_for_the_normalised_name_of_a_block() {
    let (aim, targets) = naming(
        "demo:Lamp",
        "demo:Pet<minecraft:entity_born>",
        "demo:Wand:3",
    );
    let found = link_with(
        &[(PRESET, aim.as_str()), (CATEGORIES, targets.as_str())],
        &[],
        hosted(&[("block", "demo:lamp")]),
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &["block"]), []);
}
