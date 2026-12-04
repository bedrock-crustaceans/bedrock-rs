//! The voxel shape a block's geometry culls with (`src/pack/link/content/block_voxel_shape.rs`).

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::common::block::*;
use super::common::{NO_LINTS, block, one, said, said_of, text};
use crate::link::common::hosted;

const SLAB: (&str, &str) = (
    "shapes/slab.json",
    r#"{"format_version": "1.21.110", "minecraft:voxel_shape": {"description": {"identifier": "demo:slab"}, "shape": {"boxes": [{"min": [0, 0, 0], "max": [16, 8, 16]}]}}}"#,
);

fn culled(shape: &str) -> String {
    block(
        "demo:lamp",
        &format!(
            r#""minecraft:geometry": {{"identifier": "minecraft:geometry.cross", "culling_shape": "{shape}"}}, "minecraft:material_instances": {{"*": {{"texture": "demo_lamp"}}}}"#
        ),
    )
}

#[test]
fn a_shape_of_the_stack_and_the_two_of_the_game_resolve() {
    for shape in ["demo:slab", "minecraft:empty", "minecraft:unit_cube"] {
        let found = link(&[(FILE, &culled(shape)), SLAB], &[]);
        assert_eq!(said(&found, &["voxel shape"]), [], "{shape}");
        // The two built-in shapes are the rule's own: a host is not asked about them.
        let found = link_with(
            &[(FILE, &culled(shape)), SLAB],
            &[],
            hosted(&[]),
            LinkOptions::default(),
        );
        assert_eq!(said(&found, &["voxel shape"]), [], "{shape} hosted");
    }
}

#[test]
fn a_shape_the_host_says_the_game_has_resolves() {
    let host = hosted(&[("voxel shape", "host:shape")]);
    let found = link_with(
        &[(FILE, &culled("host:shape"))],
        &[],
        host,
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &["voxel shape"]), []);
}

/// The game logs the line at level 3 and assigns the default shape: a kept error. The text is
/// retail 1.26.45's, which names the default shape's identifier; 1.26.20 said "Defaulting to
/// empty shape".
#[test]
fn a_shape_nothing_defines_is_the_game_s_kept_error() {
    let found = link_with(
        &[(FILE, &culled("demo:slabs")), SLAB],
        &[],
        LoadOptions::default(),
        NO_LINTS,
    );
    assert_eq!(
        said(&found, &["voxel shape"]),
        [one(
            "core/unresolved_reference_worded",
            Severity::Error,
            FILE,
            "minecraft:block/components/minecraft:geometry/culling_shape",
            "voxel shape",
            "demo:slabs"
        )]
    );
    let finding = found
        .iter()
        .find(|finding| said_of(finding).4 == "voxel shape")
        .unwrap();
    assert!(finding.kept, "{finding:?}");
    assert_eq!(
        text(finding).as_deref(),
        Some(
            "Voxel shape with name \"demo:slabs\" doesn't exist in the registry. Defaulting to minecraft:empty for identifier."
        )
    );
    assert_eq!(
        finding
            .location
            .pack
            .as_ref()
            .map(bedrock_addon::pack::PackRef::name),
        Some("bp 1")
    );
}
