//! Building a structure in code (`Structure::new`, a struct literal) and the index of a
//! position in its layers (`Structure::index`).

use bedrock_addon_core::load::LoadContext;
use bedrock_addon_family_structure::{BlockIndices, Contents, Palette, Structure};
use indexmap::IndexMap;

use super::common::{block, fixture, loads};

#[test]
fn new_is_a_valid_box_that_keeps_every_world_block() {
    let structure = Structure::new([2, 3, 4]);
    assert_eq!(structure.neighbor_aware_block_upgrade_version, None);
    assert_eq!(structure.size, [2, 3, 4]);
    assert_eq!(structure.structure_world_origin, [0, 0, 0]);
    assert_eq!(
        structure.structure.block_indices,
        BlockIndices {
            primary: vec![-1; 24],
            secondary: None,
        }
    );
    assert!(structure.structure.palette.is_empty());
}

#[test]
fn a_struct_literal_builds_a_structure_from_outside_the_crate() {
    let structure = Structure {
        size: [1, 1, 1],
        structure: Contents {
            block_indices: BlockIndices {
                primary: vec![0],
                secondary: None,
            },
            palette: IndexMap::from_iter([(
                Structure::DEFAULT_PALETTE.to_owned(),
                Palette {
                    block_palette: vec![block("minecraft:stone", 18_168_865)],
                    ..Palette::default()
                },
            )]),
            ..Contents::default()
        },
        structure_world_origin: [12, 64, -7],
        ..Structure::new([0, 0, 0])
    };
    // `format_2_1x1x1` is this structure in vanilla's layout.
    assert_eq!(structure.to_bytes().unwrap(), fixture("format_2_1x1x1"));
}

#[test]
fn new_with_a_component_below_1_has_an_empty_layer() {
    for size in [[2, -1, 2], [0, 4, 4], [3, 3, 0]] {
        let structure = Structure::new(size);
        assert_eq!(
            structure.structure.block_indices.primary,
            vec![],
            "{size:?}"
        );
    }
    assert_eq!(
        Structure::new([1, 1, 1]).structure.block_indices.primary,
        vec![-1]
    );
}

#[test]
fn new_fills_the_layer_up_to_the_largest_box_structure_save_takes() {
    // 64 × 384 × 64 positions (the `/structure save` limit in the overworld) are filled; one
    // more block on any axis, and any size whose volume overflows, gets empty layers, which
    // vanilla accepts for any size. No panic, no allocation of the volume.
    let full = Structure::new([64, 384, 64]);
    assert_eq!(full.structure.block_indices.primary.len(), 64 * 384 * 64);
    assert!(
        full.structure
            .block_indices
            .primary
            .iter()
            .all(|i| *i == -1)
    );
    for size in [
        [65, 384, 64],
        [64, 385, 64],
        [64, 384, 65],
        [1, 1, 64 * 384 * 64 + 1],
        [i32::MAX, 1, 1],
        [i32::MAX; 3],
        [65_536, 65_536, 1],
    ] {
        let structure = Structure::new(size);
        assert_eq!(structure.size, size);
        assert!(
            structure.structure.block_indices.primary.is_empty(),
            "{size:?}"
        );
        assert!(
            structure.validate(&LoadContext::detached()).is_empty(),
            "{size:?}"
        );
    }
    // The limit is on the volume, not on an axis.
    assert_eq!(
        Structure::new([1, 1, 64 * 384 * 64])
            .structure
            .block_indices
            .primary
            .len(),
        64 * 384 * 64
    );
}

#[test]
fn index_runs_z_fastest_then_y_then_x() {
    let structure = Structure::new([2, 3, 4]);
    assert_eq!(structure.index([0, 0, 0]), Some(0));
    assert_eq!(structure.index([0, 0, 1]), Some(1));
    assert_eq!(structure.index([0, 1, 0]), Some(4));
    assert_eq!(structure.index([1, 0, 0]), Some(12));
    assert_eq!(structure.index([1, 2, 3]), Some(23));
    // The jigsaw capture is 1x3x1: its three indices run up the y axis.
    let jigsaw = loads(&fixture("capture_processors_test"));
    assert_eq!(jigsaw.index([0, 2, 0]), Some(2));
}

#[test]
fn index_is_bounded_on_every_axis() {
    let structure = Structure::new([2, 3, 4]);
    for inside in [[1, 0, 0], [0, 2, 0], [0, 0, 3]] {
        assert!(structure.index(inside).is_some(), "{inside:?}");
    }
    for outside in [
        [2, 0, 0],
        [0, 3, 0],
        [0, 0, 4],
        [-1, 0, 0],
        [0, -1, 0],
        [0, 0, -1],
    ] {
        assert_eq!(structure.index(outside), None, "{outside:?}");
    }
    // A box with a negative size has no positions.
    let mut broken = Structure::new([1, 1, 1]);
    broken.size = [1, -1, 1];
    assert_eq!(broken.index([0, 0, 0]), None);
}

#[test]
fn index_of_a_position_past_what_an_index_can_count_is_none() {
    // The largest box: its far corner's index does not fit a `usize`; no panic.
    let huge = Structure::new([i32::MAX; 3]);
    assert_eq!(huge.index([i32::MAX - 1; 3]), None);
    // Its near positions still have one.
    assert_eq!(huge.index([0, 0, 5]), Some(5));
    assert_eq!(huge.index([0, 1, 0]), Some(2_147_483_647));
}
