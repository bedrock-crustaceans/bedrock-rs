//! The blocks of a structure's palettes.

use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{LinkOptions, StackSet};

use super::super::common::hosted;
use super::common::{block, said, unresolved_info};
use super::structure::{HUT, structure, world};

#[test]
fn a_palette_block_a_pack_defines_or_the_game_has_resolves() {
    let lamp = block("demo:lamp");
    let bytes = structure(&[(
        "default",
        &["minecraft:stone", "demo:lamp", "minecraft:air"],
    )]);
    let set = world(
        bytes,
        &[("blocks/lamp.json", lamp.as_str())],
        LoadOptions::default(),
    );
    assert_eq!(said(&set.link(), &["block"]), []);
}

#[test]
fn a_host_answers_for_a_palette_block() {
    let bytes = structure(&[("default", &["demo:lamp"])]);
    let set = world(bytes, &[], hosted(&[("block", "demo:lamp")]));
    assert_eq!(said(&set.link(), &["block"]), []);
}

/// A world with a structure of two palettes, each with a block nothing defines.
fn palettes_with_unknown_blocks() -> StackSet {
    let bytes = structure(&[
        ("default", &["minecraft:stone", "demo:lamp"]),
        ("mossy", &["demo:moss", "minecraft:stone"]),
    ]);
    world(bytes, &[], LoadOptions::default())
}

#[test]
fn a_palette_block_nothing_defines_is_an_information_at_its_name_in_every_palette() {
    assert_eq!(
        said(&palettes_with_unknown_blocks().link(), &["block"]),
        [
            unresolved_info(
                HUT,
                "structure/palette/default/block_palette/1/name",
                "block",
                "demo:lamp"
            ),
            unresolved_info(
                HUT,
                "structure/palette/mossy/block_palette/0/name",
                "block",
                "demo:moss"
            ),
        ]
    );
}

/// The game puts the placeholder there in silence (`tryGetBlock`): an information, a lint.
#[test]
fn a_palette_block_nothing_defines_is_a_lint() {
    assert_eq!(
        said(
            &palettes_with_unknown_blocks().link_with(&LinkOptions {
                lints: false,
                ..Default::default()
            }),
            &["block"]
        ),
        []
    );
}
