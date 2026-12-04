//! The geometry a block names and the bones it shows or hides
//! (`src/pack/link/content/block_geometry.rs`).

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::common::block::*;
use super::common::{NO_LINTS, block, one, said, said_of, text};
use crate::link::common::hosted;

/// `geometry.Lamp` with the bones `Body` and `shade`.
const LAMP_GEOMETRY: (&str, &str) = (
    "models/blocks/lamp.geo.json",
    r#"{"format_version": "1.16.0", "minecraft:geometry": [{"description": {"identifier": "geometry.Lamp"}, "bones": [{"name": "Body", "cubes": [{"origin": [0, 0, 0], "size": [1, 1, 1], "uv": [0, 0]}]}, {"name": "shade"}]}]}"#,
);

const KINDS: [&str; 2] = ["geometry", "bone"];

fn lamp(geometry: &str) -> String {
    block(
        "demo:lamp",
        &format!(
            r#""minecraft:geometry": {geometry}, "minecraft:material_instances": {{"*": {{"texture": "demo_lamp"}}}}"#
        ),
    )
}

#[test]
fn a_geometry_a_resource_pack_defines_resolves() {
    for written in [r#""geometry.Lamp""#, r#"{"identifier": "geometry.Lamp"}"#] {
        let found = link(&[(FILE, &lamp(written))], &[LAMP_GEOMETRY]);
        assert_eq!(said(&found, &KINDS), [], "{written}");
    }
}

/// The identifier kind folds case: a reference that differs from the definition only in case
/// resolves.
#[test]
fn a_geometry_named_in_another_case_resolves() {
    let found = link(&[(FILE, &lamp(r#""geometry.lamp""#))], &[LAMP_GEOMETRY]);
    assert_eq!(said(&found, &KINDS), []);
}

#[test]
fn the_geometries_of_the_game_resolve_with_or_without_a_host() {
    for name in [
        "minecraft:geometry.full_block",
        "minecraft:geometry.cross",
        "minecraft:geometry.full_block_v1",
    ] {
        let file = lamp(&format!(r#""{name}""#));
        let found = link(&[(FILE, &file)], &[]);
        assert_eq!(said(&found, &KINDS), [], "{name}");
        // A host that knows no geometry is not asked about the game's own.
        let found = link_with(&[(FILE, &file)], &[], hosted(&[]), LinkOptions::default());
        assert_eq!(said(&found, &KINDS), [], "{name} hosted");
    }
}

/// What the host says the game has is the game's.
#[test]
fn a_geometry_the_host_says_the_game_has_resolves() {
    let file = lamp(r#""geometry.host_only""#);
    let host = hosted(&[("geometry", "geometry.host_only")]);
    let found = link_with(&[(FILE, &file)], &[], host, LinkOptions::default());
    assert_eq!(said(&found, &KINDS), []);
}

#[test]
fn a_geometry_nothing_defines_is_an_information_at_the_member_that_names_it() {
    let found = link(&[(FILE, &lamp(r#""geometry.none""#))], &[LAMP_GEOMETRY]);
    assert_eq!(
        said(&found, &KINDS),
        [one(
            "core/unresolved_reference",
            Severity::Info,
            FILE,
            "minecraft:block/components/minecraft:geometry",
            "geometry",
            "geometry.none"
        )]
    );
    let finding = found
        .iter()
        .find(|finding| said_of(finding).4 == "geometry")
        .unwrap();
    assert_eq!(
        finding
            .location
            .pack
            .as_ref()
            .map(bedrock_addon::pack::PackRef::name),
        Some("bp 1")
    );
    assert_eq!(text(finding), None);
    // The object form names it in `identifier`.
    let object = lamp(r#"{"identifier": "geometry.none"}"#);
    let found = link(&[(FILE, &object)], &[]);
    assert_eq!(
        said(&found, &KINDS),
        [one(
            "core/unresolved_reference",
            Severity::Info,
            FILE,
            "minecraft:block/components/minecraft:geometry/identifier",
            "geometry",
            "geometry.none"
        )]
    );
}

#[test]
fn a_geometry_nothing_defines_is_a_lint_left_out_without_the_lints() {
    let file = lamp(r#""geometry.none""#);
    let found = link_with(&[(FILE, &file)], &[], LoadOptions::default(), NO_LINTS);
    assert_eq!(said(&found, &KINDS), []);
}

#[test]
fn a_permutation_s_geometry_is_told_at_the_permutation() {
    let file = r#"{"format_version": "1.26.20", "minecraft:block": {"description": {"identifier": "demo:lamp", "states": {"demo:lit": [false, true]}}, "components": {}, "permutations": [{"condition": "q.block_state('demo:lit') == true", "components": {"minecraft:geometry": "geometry.none", "minecraft:material_instances": {"*": {"texture": "demo_lamp"}}}}]}}"#;
    let found = link(&[(FILE, file)], &[]);
    assert_eq!(
        said(&found, &KINDS),
        [one(
            "core/unresolved_reference",
            Severity::Info,
            FILE,
            "minecraft:block/permutations/0/components/minecraft:geometry",
            "geometry",
            "geometry.none"
        )]
    );
}

#[test]
fn a_bone_of_the_geometry_resolves_whatever_its_case() {
    // The geometry keeps `Body` lower-cased; the block may write either.
    let file = lamp(
        r#"{"identifier": "geometry.lamp", "bone_visibility": {"body": true, "Shade": false, "BODY": true}}"#,
    );
    let found = link(&[(FILE, &file)], &[LAMP_GEOMETRY]);
    assert_eq!(said(&found, &KINDS), [], "{found:#?}");
}

/// The tail bone `demo:lamp`'s geometry does not have.
fn tailed() -> String {
    lamp(r#"{"identifier": "geometry.lamp", "bone_visibility": {"body": true, "tail": false}}"#)
}

/// The finding of the tail bone of [`tailed`].
fn tail() -> super::common::Said {
    one(
        "core/unresolved_reference",
        Severity::Error,
        FILE,
        "minecraft:block/components/minecraft:geometry/bone_visibility/tail",
        "bone",
        "tail",
    )
}

/// The client's bone-visibility check logs
/// "Geometry Component `bone_visibilities` bone %s is invalid, in block %s" at level 3
/// and goes on with the expression: a kept error.
#[test]
fn a_bone_the_geometry_does_not_have_is_a_kept_error() {
    let found = link(&[(FILE, &tailed())], &[LAMP_GEOMETRY]);
    assert_eq!(said(&found, &KINDS), [tail()]);
    let finding = found
        .iter()
        .find(|finding| said_of(finding).4 == "bone")
        .unwrap();
    assert!(finding.kept, "{finding:?}");
}

/// An error is no lint: it is told without the lints too.
#[test]
fn a_bone_the_geometry_does_not_have_is_told_without_the_lints() {
    let found = link_with(
        &[(FILE, &tailed())],
        &[LAMP_GEOMETRY],
        LoadOptions::default(),
        NO_LINTS,
    );
    assert_eq!(said(&found, &KINDS), [tail()]);
}

/// Only the geometry is missing: its bones cannot be known.
#[test]
fn the_bones_of_a_geometry_no_pack_defines_are_not_judged() {
    let file = lamp(r#"{"identifier": "geometry.none", "bone_visibility": {"tail": false}}"#);
    let found = link(&[(FILE, &file)], &[LAMP_GEOMETRY]);
    assert_eq!(
        said(&found, &KINDS),
        [one(
            "core/unresolved_reference",
            Severity::Info,
            FILE,
            "minecraft:block/components/minecraft:geometry/identifier",
            "geometry",
            "geometry.none"
        )],
        "{found:#?}"
    );
}

#[test]
fn the_bones_of_a_geometry_the_host_says_the_game_has_are_not_judged() {
    let file = lamp(r#"{"identifier": "geometry.host", "bone_visibility": {"tail": false}}"#);
    let host = hosted(&[("geometry", "geometry.host")]);
    let found = link_with(&[(FILE, &file)], &[], host, LinkOptions::default());
    assert_eq!(said(&found, &KINDS), []);
}

/// In an allow-listed pack the 1.19.10 unwrap of `minecraft:geometry` reaches the link pass:
/// the geometry is named at the identifier the file has.
#[cfg(feature = "molang")]
#[test]
fn a_geometry_identifier_an_unwrap_moved_in_an_allow_listed_pack_is_named_as_the_file_has_it() {
    let file = allow_listed_block(
        r#""minecraft:geometry": {"geometry": {"identifier": "geometry.none"}}"#,
    );
    let found = linked_allow_listed(&file);
    assert_eq!(
        paths(&found, &["geometry"]),
        [
            "minecraft:block/components/minecraft:geometry/geometry/identifier",
            "minecraft:block/permutations/1/components/minecraft:geometry/geometry/identifier",
        ],
        "{found:#?}"
    );
}
