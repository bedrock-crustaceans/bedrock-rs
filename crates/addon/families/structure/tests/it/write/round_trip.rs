//! Exact round trips: an unchanged structure is written back byte for byte, vanilla's own
//! files and the accepted fixtures alike; what NBT cannot hold is not written.

use bedrock_addon_core::document::Content;
use bedrock_addon_family_structure::{Palette, Structure};
use bedrock_addon_json::{EncodeError, WriteStyle};

use super::exact;
use crate::common::{empty_lists_of_other_tags, fixture, loads, tree};

/// Vanilla captures: `functional_test_root` and `processors_test` (GDK 1.26.20.04 dev test
/// assets), `tick_block_structure` (same, tags out of `std::map` order and an empty entity list
/// of Compound tags), `sulfur_spring_small_1` and the bastion `hoglin` (GDK retail 1.26.45.01
/// behaviour packs `vanilla_1.26.30` and `vanilla`).
const CAPTURES: [&str; 5] = [
    "capture_functional_test_root",
    "capture_processors_test",
    "capture_tick_block_structure",
    "capture_sulfur_spring_small_1",
    "capture_hoglin",
];

/// The accepted file fixtures.
const ACCEPTED: [&str; 11] = [
    "vanilla_1x1x1",
    "neighbor_aware_version_absent",
    "world_origin_negative",
    "indices_empty_layers",
    "indices_of_shorts",
    "palette_empty",
    "old_block_version",
    "unknown_block",
    "unknown_tags",
    "negative_indices",
    "index_past_palette",
];

#[test]
fn vanilla_captures_are_written_back_byte_for_byte() {
    for name in CAPTURES {
        exact(name, &fixture(name));
    }
}

#[test]
fn accepted_fixtures_are_written_back_byte_for_byte() {
    for name in ACCEPTED {
        exact(name, &fixture(name));
    }
}

#[test]
fn a_root_name_and_trailing_bytes_are_kept() {
    let mut input = nbtx::to_le_bytes(&nbtx::Named::new(
        "named",
        tree(
            r"{format_version: 1, size: [1, 1, 1], structure_world_origin: [0, 0, 0], structure: {block_indices: [[], []], entities: [], palette: {}}}",
        ),
    ))
    .unwrap();
    input.extend_from_slice(b"\x00junk");
    exact("named", &input);
}

#[test]
fn empty_lists_of_other_tags_are_written_back() {
    let input = empty_lists_of_other_tags();
    assert_eq!(loads(&input).to_bytes().unwrap(), input);
}

#[test]
fn a_new_structure_round_trips() {
    let structure = Structure::new([2, 3, 4]);
    let again = loads(&structure.to_bytes().unwrap()).into_value();
    assert_eq!(again, structure);
}

#[test]
fn write_json_writes_the_nbt_file() {
    let structure = loads(&fixture("vanilla_1x1x1")).into_value();
    let mut out = Vec::new();
    structure
        .write_json(&mut out, WriteStyle::default())
        .unwrap();
    assert_eq!(out, fixture("vanilla_1x1x1"));
}

#[test]
fn to_json_refuses_a_structure() {
    let structure = loads(&fixture("vanilla_1x1x1")).into_value();
    assert!(matches!(
        structure.to_json(),
        Err(EncodeError::NotRepresentable { .. })
    ));
}

#[test]
fn what_nbt_cannot_hold_is_not_representable() {
    let mut structure = Structure::new([0, 0, 0]);
    structure
        .structure
        .palette
        .insert("p".repeat(40_000), Palette::default());
    assert!(matches!(
        structure.to_bytes(),
        Err(EncodeError::NotRepresentable { .. })
    ));
}
