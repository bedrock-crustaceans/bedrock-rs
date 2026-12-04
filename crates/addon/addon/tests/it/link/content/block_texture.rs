//! The terrain-atlas tiles a block's materials name (`src/pack/link/content/block_texture.rs`).

use bedrock_addon::diagnostic::{ReferenceHint, Severity};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::common::block::*;
use super::common::{NO_LINTS, block, hint, one, said, said_of, text};
use crate::link::common::hosted;

const KINDS: [&str; 1] = ["atlas key"];

fn textured(texture: &str) -> String {
    block(
        "demo:lamp",
        &format!(
            r#""minecraft:geometry": "minecraft:geometry.cross", "minecraft:material_instances": {{"*": {{"texture": "{texture}"}}, "up": "*"}}, "minecraft:destruction_particles": {{"texture": "{texture}"}}"#
        ),
    )
}

#[test]
fn a_tile_of_the_terrain_atlas_resolves() {
    let found = link(&[(FILE, &textured("demo_lamp"))], &[TERRAIN]);
    assert_eq!(said(&found, &KINDS), [], "{found:#?}");
}

#[test]
fn a_tile_the_host_says_the_game_has_resolves() {
    let host = hosted(&[("atlas key", "stone")]);
    let found = link_with(
        &[(FILE, &textured("stone"))],
        &[],
        host,
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &KINDS), []);
}

/// The crate has no list of the game's tiles: without a host, the game's own tile is missing
/// from an atlas that lacks it like any other.
#[test]
fn a_tile_of_the_game_is_missing_without_a_host() {
    let found = link(&[(FILE, &textured("stone"))], &[TERRAIN]);
    assert_eq!(
        said(&found, &KINDS),
        [
            "minecraft:block/components/minecraft:material_instances/*/texture",
            "minecraft:block/components/minecraft:destruction_particles/texture",
        ]
        .map(|path| one(
            "core/unresolved_reference_worded",
            Severity::Error,
            FILE,
            path,
            "atlas key",
            "stone"
        ))
    );
}

/// A kind is judged only where the stack or a host has a view of it. Without
/// `textures/terrain_texture.json` on the resource stack and without a host, a tile of
/// the game cannot be told from a missing one, and nothing is said; with the atlas, or
/// with a host, the same name is the game's error.
#[test]
fn a_stack_without_the_terrain_atlas_and_without_a_host_judges_no_tile() {
    let file = textured("demo_lamps");
    let tiles = |found: &bedrock_addon::diagnostic::Diagnostics| {
        said(found, &KINDS)
            .into_iter()
            .map(|said| (said.0, said.1, said.5))
            .collect::<Vec<_>>()
    };
    let told = vec![
        (
            "core/unresolved_reference_worded",
            Severity::Error,
            "demo_lamps".to_owned()
        );
        2
    ];
    // No atlas, no host: nothing is said of the kind.
    assert_eq!(tiles(&link(&[(FILE, &file)], &[])), []);
    // The atlas is on the stack and lacks the tile.
    assert_eq!(tiles(&link(&[(FILE, &file)], &[TERRAIN])), told);
    // A host answers for the kind: its no is believed.
    let host = hosted(&[("atlas key", "stone")]);
    let found = link_with(&[(FILE, &file)], &[], host, LinkOptions::default());
    assert_eq!(tiles(&found), told);
}

#[test]
fn a_tile_nothing_defines_is_an_error_at_each_member_that_names_it() {
    let found = link_with(
        &[(FILE, &textured("demo_lamps"))],
        &[TERRAIN],
        LoadOptions::default(),
        NO_LINTS,
    );
    assert_eq!(
        said(&found, &KINDS),
        [
            one(
                "core/unresolved_reference_worded",
                Severity::Error,
                FILE,
                "minecraft:block/components/minecraft:material_instances/*/texture",
                "atlas key",
                "demo_lamps"
            ),
            one(
                "core/unresolved_reference_worded",
                Severity::Error,
                FILE,
                "minecraft:block/components/minecraft:destruction_particles/texture",
                "atlas key",
                "demo_lamps"
            ),
        ]
    );
    let finding = found
        .iter()
        .find(|finding| said_of(finding).4 == "atlas key")
        .unwrap();
    assert_eq!(
        finding
            .location
            .pack
            .as_ref()
            .map(bedrock_addon::pack::PackRef::name),
        Some("bp 1")
    );
    assert_eq!(
        text(finding).as_deref(),
        Some(
            "-> components -> minecraft:material_instances -> * -> texture:  Missing referenced asset demo_lamps"
        )
    );
    assert_eq!(hint(finding), None);
}

/// A key is compared as written; the tile that differs only in case is the hint.
#[test]
fn a_tile_named_in_another_case_is_missing_with_the_case_hint() {
    let found = link(&[(FILE, &textured("Demo_Lamp"))], &[TERRAIN]);
    let hints: Vec<_> = found
        .iter()
        .filter(|finding| said_of(finding).4 == "atlas key")
        .map(hint)
        .collect();
    assert_eq!(
        hints,
        [
            Some(ReferenceHint::CaseMismatch("demo_lamp".to_owned())),
            Some(ReferenceHint::CaseMismatch("demo_lamp".to_owned()))
        ]
    );
}

/// An instance that names another instance is no texture.
#[test]
fn an_instance_that_names_another_instance_is_not_looked_up_in_the_atlas() {
    let file = block(
        "demo:lamp",
        r#""minecraft:geometry": "minecraft:geometry.cross", "minecraft:material_instances": {"*": {"texture": "demo_lamp"}, "up": "*", "side": {"texture": "demo_lamp"}, "north": "side"}"#,
    );
    let found = link(&[(FILE, &file)], &[TERRAIN]);
    assert_eq!(said(&found, &KINDS), [], "{found:#?}");
}

/// A material instance that names another instance is the block's own to resolve when it
/// loads (the block family's `rules::references`): the link pass tells nothing of one that
/// names no instance.
#[test]
fn an_instance_that_names_no_instance_is_not_told_by_the_link_pass() {
    let file = block(
        "demo:lamp",
        r#""minecraft:geometry": "minecraft:geometry.cross", "minecraft:material_instances": {"*": {"texture": "demo_lamp"}, "up": "*", "side": {"texture": "demo_lamp"}, "north": "side", "south": "sides"}"#,
    );
    let found = link(&[(FILE, &file)], &[TERRAIN]);
    assert_eq!(found.iter().map(said_of).collect::<Vec<_>>(), []);
}
