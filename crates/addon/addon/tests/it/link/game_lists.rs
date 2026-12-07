//! The names of the game's lists are those 1.26.70 registers. The freezing files of the shipped
//! install name a block, a potion, a level sound event and a particle type that older lists
//! lacked; each resolves. The entity, recipe and feature are the shipped files
//! (`behavior_packs/vanilla_1.26.70`); the two items are written here in JSON (the install
//! ships them as MCB) with the block their `block_placer` names.

use bedrock_addon::diagnostic::{DiagnosticDetail, Diagnostics};

use super::common::{link, reference};

const ICE_BALL: &str = include_str!("../../fixtures/link/vanilla_1.26.70/entities/ice_ball.json");
const BREW: &str =
    include_str!("../../fixtures/link/vanilla_1.26.70/recipes/brew_awkward_iceball_potion.json");
const CRYSTAL_FEATURE: &str = include_str!(
    "../../fixtures/link/vanilla_1.26.70/features/ice_crystal_single_block_feature.json"
);

const BLANK_DISC: &str = include_str!("../../fixtures/link/music_features/recipes/blank_disc.json");
const DISC_PRESS: &str = include_str!("../../fixtures/link/music_features/recipes/disc_press.json");
const IGLOO_CHEST: &str =
    include_str!("../../fixtures/link/vanilla_1.26.70/loot_tables/chests/igloo_chest.json");
const CALCITE_DOUBLE_SLAB: &str =
    include_str!("../../fixtures/link/vanilla_1.26.70/loot_tables/blocks/calcite_double_slab.json");
const POLISHED_CALCITE_SLAB: &str = include_str!(
    "../../fixtures/link/vanilla_1.26.70/recipes/stonecutter_polished_calcite_slab_from_polished_calcite.json"
);

/// An item `minecraft:<name>` at 1.26.50 that places the block `minecraft:<block>`.
fn placer(name: &str, block: &str) -> String {
    format!(
        r#"{{"format_version": "1.26.50", "minecraft:item": {{"description": {{"identifier": "demo:{name}"}}, "components": {{"minecraft:block_placer": {{"block": "minecraft:{block}"}}}}}}}}"#
    )
}

/// The names the findings of `found` are about: the reference's name, or the text of a finding
/// without one.
fn named(found: &Diagnostics) -> Vec<String> {
    found
        .iter()
        .map(|finding| match finding.detail.as_deref() {
            Some(DiagnosticDetail::Reference { id, .. }) => id.clone(),
            _ => finding.code.to_string(),
        })
        .collect()
}

#[test]
fn the_names_the_freezing_files_take_from_the_1_26_70_lists_resolve() {
    let crystal = placer("ice_crystal", "ice_crystal");
    let icicle = placer("icicle", "icicle");
    let found = link(
        &[
            ("entities/ice_ball.json", ICE_BALL),
            ("recipes/brew_awkward_iceball_potion.json", BREW),
            (
                "features/ice_crystal_single_block_feature.json",
                CRYSTAL_FEATURE,
            ),
            ("items/ice_crystal.json", &crystal),
            ("items/icicle.json", &icicle),
        ],
        &[],
    );
    let names = named(&found);
    for name in [
        "land",
        "iceballbreak",
        "minecraft:potion_type:freezing",
        "minecraft:ice_crystal",
        "minecraft:icicle",
    ] {
        assert!(
            !names.iter().any(|said| said.contains(name)),
            "{name}: {found:#?}"
        );
    }
}

/// The items and blocks 1.26.70 added (the music items, the calcite family and its slabs) are
/// in the lists, with no block on the stack to define them.
#[test]
fn the_names_the_music_and_calcite_files_take_from_the_1_26_70_lists_resolve() {
    let found = link(
        &[
            ("recipes/blank_disc.json", BLANK_DISC),
            ("recipes/disc_press.json", DISC_PRESS),
            ("loot_tables/chests/igloo_chest.json", IGLOO_CHEST),
            (
                "loot_tables/blocks/calcite_double_slab.json",
                CALCITE_DOUBLE_SLAB,
            ),
            (
                "recipes/stonecutter_polished_calcite_slab_from_polished_calcite.json",
                POLISHED_CALCITE_SLAB,
            ),
        ],
        &[],
    );
    let names = named(&found);
    for name in [
        "minecraft:blank_disc",
        "minecraft:music_disc_flurry",
        "minecraft:polished_calcite",
        "minecraft:polished_calcite_slab",
        "minecraft:calcite_slab",
    ] {
        assert!(
            !names.iter().any(|said| said.contains(name)),
            "{name}: {found:#?}"
        );
    }
}

/// The check of the lists runs: a block name one letter off the new block is told.
#[test]
fn a_block_name_the_game_does_not_register_is_unresolved() {
    let found = link(&[("items/x.json", &placer("x", "ice_crystals"))], &[]);
    let told: Vec<_> = found
        .iter()
        .filter_map(reference)
        .map(|(kind, name, _, path)| (kind, name, path))
        .collect();
    assert_eq!(
        told,
        [(
            "block",
            "minecraft:ice_crystals".to_owned(),
            "minecraft:item/components/minecraft:block_placer/block".to_owned()
        )],
        "{found:#?}"
    );
}
