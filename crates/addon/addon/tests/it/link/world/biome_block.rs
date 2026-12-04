//! The blocks a biome names: the materials of its terrain and its surface builders, and the
//! states of a block. A finding is an error, as for a biome a biome names.

use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::super::common::{hosted, link, link_with, stacks};
use super::biome::{MOOR, biome, error};
use super::common::{block, said, texts};

/// Components that name `block` in a member of every component that names a block, with the
/// member's path below `components` and the label vanilla's text gives it.
fn naming(block: &str) -> (String, Vec<(&'static str, &'static str)>) {
    let components = format!(
        r#""minecraft:mountain_parameters": {{"steep_material_adjustment": {{"material": "{block}"}}}}, "minecraft:surface_material_adjustments": {{"adjustments": [{{"materials": {{"top_material": "{block}", "sea_material": {{"name": "{block}"}}}}}}]}}, "minecraft:surface_builder": {{"builder": {{"type": "minecraft:capped", "floor_materials": ["minecraft:netherrack", "{block}"], "ceiling_materials": ["minecraft:netherrack"], "sea_material": "minecraft:lava", "foundation_material": "{block}"}}}}, "minecraft:subsurface_builder": {{"builder": {{"type": "minecraft:noise_gradient", "noise_descriptor": {{"name": "demo:gradient", "first_octave": -5, "amplitudes": [1.0]}}, "non_replaceable_blocks": ["{block}"], "noise_block_specifiers": [{{"range": {{"min": 0.0, "max": 0.4}}, "block": "{block}"}}]}}}}"#
    );
    let members = vec![
        (
            "minecraft:mountain_parameters/steep_material_adjustment/material",
            "material",
        ),
        (
            "minecraft:surface_material_adjustments/adjustments/0/materials/top_material",
            "top_material",
        ),
        (
            "minecraft:surface_material_adjustments/adjustments/0/materials/sea_material/name",
            "sea_material",
        ),
        (
            "minecraft:surface_builder/builder/floor_materials/1",
            "floor_materials",
        ),
        (
            "minecraft:surface_builder/builder/foundation_material",
            "foundation_material",
        ),
        (
            "minecraft:subsurface_builder/builder/non_replaceable_blocks/0",
            "non_replaceable_blocks",
        ),
        (
            "minecraft:subsurface_builder/builder/noise_block_specifiers/0/block",
            "noise_block_specifier -> block",
        ),
    ];
    (components, members)
}

#[test]
fn a_block_a_pack_defines_or_the_game_has_resolves() {
    let lamp = block("demo:lamp");
    for block in ["demo:lamp", "minecraft:stone"] {
        let moor = biome("demo:moor", &naming(block).0);
        let set = stacks(
            &[(MOOR, moor.as_str()), ("blocks/lamp.json", &lamp)],
            &[],
            LoadOptions::default(),
        );
        assert_eq!(
            set.behavior.biomes_server().len(),
            1,
            "{:#?}",
            set.behavior.biomes_server().rejected()
        );
        assert_eq!(said(&set.link(), &["block"]), [], "{block}");
    }
}

#[test]
fn a_host_answers_for_a_block_of_a_biome() {
    let moor = biome("demo:moor", &naming("demo:lamp").0);
    let found = link_with(
        &[(MOOR, moor.as_str())],
        &[],
        hosted(&[
            ("block", "demo:lamp"),
            ("block", "minecraft:netherrack"),
            ("block", "minecraft:lava"),
        ]),
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &["block"]), []);
}

#[test]
fn a_block_nothing_defines_is_an_error_at_each_member_with_vanilla_s_text() {
    let (components, members) = naming("demo:lamp");
    let moor = biome("demo:moor", &components);
    // The game's validator lines (at the member, a block object's at the object) are
    // `linked_asset_validator.rs`'s.
    let found = crate::link::common::without_validator_lines(&link(&[(MOOR, moor.as_str())], &[]));
    let expected: Vec<_> = members
        .iter()
        .map(|(member, _)| {
            error(
                "core/unresolved_reference_worded",
                member,
                "block",
                "demo:lamp",
            )
        })
        .collect();
    assert_eq!(said(&found, &["block"]), expected);
    let expected: Vec<String> = members
        .iter()
        .map(|(_, label)| format!("'{label}' block with name 'demo:lamp', failed to resolve."))
        .collect();
    assert_eq!(texts(&found, "block"), expected);
}

/// A state of a block of the stack that the block does not have fails the block as a name
/// nothing defines does.
#[test]
fn a_state_the_block_does_not_have_is_an_error() {
    let lamp = r#"{"format_version": "1.26.20", "minecraft:block": {"description": {"identifier": "demo:lamp", "states": {"demo:lit": [false, true]}}, "components": {}}}"#;
    let moor = biome(
        "demo:moor",
        r#""minecraft:mountain_parameters": {"steep_material_adjustment": {"material": {"name": "demo:lamp", "states": {"demo:dim": true, "demo:lit": true}}}}"#,
    );
    let found = link(&[(MOOR, moor.as_str()), ("blocks/lamp.json", lamp)], &[]);
    assert_eq!(
        said(&found, &["block", "block state"]),
        [error(
            "core/unresolved_reference",
            "minecraft:mountain_parameters/steep_material_adjustment/material/states/demo:dim",
            "block state",
            "demo:dim"
        )]
    );
}
