//! What the rules about `blocks.json` share: the file, the blocks it names and the selectors of
//! its findings; and the pack a finding about a member of a merged entry is told at.

#![allow(
    dead_code,
    reason = "each rule of blocks.json uses part of the helpers"
)]

use bedrock_addon::diagnostic::{Diagnostic, Diagnostics, Kind};
#[cfg(all(
    feature = "block_server",
    feature = "texture_atlas",
    feature = "sound_bindings"
))]
use bedrock_addon::load::LoadOptions;

#[cfg(all(
    feature = "block_server",
    feature = "texture_atlas",
    feature = "sound_bindings"
))]
use super::common::told;
#[cfg(all(
    feature = "block_server",
    feature = "texture_atlas",
    feature = "sound_bindings"
))]
use crate::link::common::{behavior_pack, resource_pack, stacks_of};

pub(super) const BLOCKS: &str = "blocks.json";

/// A `blocks.json` at 1.21.40 with `entries`.
pub(super) fn file(entries: &str) -> String {
    format!(r#"{{"format_version": "1.21.40", {entries}}}"#)
}

/// A custom block `id` with `components`.
pub(super) fn block(id: &str, components: &str) -> String {
    format!(
        r#"{{"format_version": "1.26.20", "minecraft:block": {{"description": {{"identifier": "{id}"}}, "components": {{{components}}}}}}}"#
    )
}

/// The components of a block drawn from a geometry: from 1.21.80 a block has both or neither.
pub(super) const DRAWN: &str = r#""minecraft:geometry": "minecraft:geometry.full_block", "minecraft:material_instances": {"*": {"texture": "lamp"}}"#;

/// The findings of `blocks.json` whose code is called `code`.
pub(super) fn of<'a>(found: &'a Diagnostics, code: &str) -> Vec<&'a Diagnostic> {
    found
        .iter()
        .filter(|finding| {
            finding.code.id() == code
                && finding
                    .location
                    .path
                    .as_ref()
                    .is_some_and(|path| path.as_str() == BLOCKS)
        })
        .collect()
}

/// The findings of `blocks.json` about an unknown sound, with the game's sentence or without.
pub(super) fn of_sounds(found: &Diagnostics) -> Vec<&Diagnostic> {
    let mut told = of(found, "core/unknown_sound");
    told.extend(of(found, "core/unknown_sound_worded"));
    told
}

/// The findings of `blocks.json` whose code is of the kind `kind`.
pub(super) fn of_kind(found: &Diagnostics, kind: Kind) -> Vec<&Diagnostic> {
    found
        .iter()
        .filter(|finding| {
            finding.code.kind() == kind
                && finding
                    .location
                    .path
                    .as_ref()
                    .is_some_and(|path| path.as_str() == BLOCKS)
        })
        .collect()
}

/// The merged entry of a block is placed at the highest pack that has an entry for it,
/// whichever pack wrote each member. A finding about a member is told at the pack and file
/// that wrote it: the ordinary shape of an add-on over another pack's `blocks.json`.
#[cfg(all(
    feature = "block_server",
    feature = "texture_atlas",
    feature = "sound_bindings"
))]
#[test]
fn a_member_a_lower_pack_wrote_is_told_at_that_packs_file() {
    const TERRAIN: (&str, &str) = (
        "textures/terrain_texture.json",
        r#"{"resource_pack_name": "t", "texture_name": "atlas.terrain", "texture_data": {"one": {"textures": ["textures/a"]}}}"#,
    );
    const SOUNDS: (&str, &str) = (
        "sounds.json",
        r#"{"block_sounds": {"normal": {"events": {}}}}"#,
    );
    let lower = file(
        r#""demo:lamp": {"textures": "ghost", "carried_textures": "ghost", "sound": "squeaky", "ambient_occlusion_exponent": 0.5}"#,
    );
    let told = |higher: &str| -> Vec<(String, String, &'static str)> {
        let set = stacks_of(
            vec![behavior_pack(
                1,
                &[("blocks/lamp.json", &block("demo:lamp", DRAWN))],
            )],
            vec![
                resource_pack(3, &[(BLOCKS, &file(higher))]),
                resource_pack(2, &[(BLOCKS, &lower), TERRAIN, SOUNDS]),
            ],
            LoadOptions::default(),
        );
        let found = set.link();
        let mut told: Vec<_> = found
            .iter()
            .filter(|finding| {
                matches!(
                    finding.code.id(),
                    "core/unresolved_reference_worded"
                        | "core/unknown_sound"
                        | "core/no_effect_worded"
                )
            })
            .map(told)
            .filter(|said| said.4 == BLOCKS)
            .map(|said| (said.3, said.5, said.0))
            .collect();
        told.sort();
        told
    };
    let at = |pack: &str, member: &str, code: &'static str| {
        (pack.to_owned(), format!("demo:lamp/{member}"), code)
    };
    // The higher pack has an entry for the block and none of the four members.
    assert_eq!(
        told(r#""demo:lamp": {"isotropic": true}"#),
        [
            at(
                "rp 2",
                "ambient_occlusion_exponent",
                "core/no_effect_worded"
            ),
            at(
                "rp 2",
                "carried_textures",
                "core/unresolved_reference_worded"
            ),
            at("rp 2", "sound", "core/unknown_sound"),
            at("rp 2", "textures", "core/unresolved_reference_worded"),
        ]
    );
    // A member the higher pack writes too is the higher pack's.
    assert_eq!(
        told(r#""demo:lamp": {"sound": "creaky", "textures": "phantom"}"#),
        [
            at(
                "rp 2",
                "ambient_occlusion_exponent",
                "core/no_effect_worded"
            ),
            at(
                "rp 2",
                "carried_textures",
                "core/unresolved_reference_worded"
            ),
            at("rp 3", "sound", "core/unknown_sound"),
            at("rp 3", "textures", "core/unresolved_reference_worded"),
        ]
    );
}
