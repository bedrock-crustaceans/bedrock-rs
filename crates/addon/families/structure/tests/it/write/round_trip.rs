//! A structure read as written is written back at its own format byte for byte, except a format 2
//! file whose second layer is all -1, which the game drops on load and so does the writer.

use bedrock_addon_core::document::Content;
use bedrock_addon_family_structure::{Palette, Structure};
use bedrock_addon_json::{EncodeError, WriteStyle};

use super::exact;
use crate::common::{bytes, empty_lists_of_other_tags, fixture, loads, loads_v1, tree};

/// Real files: the game's own, and third-party format 2 files (Pokedrock, Bedrock Reimagined).
/// `tick_block_structure` has tags out of name order and an empty entity list of Compound tags;
/// `reimagined_iris_tower_bottom` is compressed.
const CAPTURES: [&str; 8] = [
    "capture_functional_test_root",
    "capture_processors_test",
    "capture_tick_block_structure",
    "capture_sulfur_spring_small_1",
    "capture_hoglin",
    "capture_pokedrock_pokestreet",
    "capture_reimagined_tall_seagrass",
    "capture_reimagined_iris_tower_bottom",
];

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
    assert_eq!(loads_v1(&input).to_bytes().unwrap(), input);
}

#[test]
fn a_format_2_second_layer_of_all_minus_1_is_written_as_one_layer() {
    let input = bytes(
        "{format_version: 2, size: [1, 1, 1], structure_world_origin: [0, 0, 0], structure: {block_indices: [[I; 0], [I; -1]], entities: [], palette: {default: {block_palette: [{name: \"minecraft:stone\"}], block_position_data: {}}}}}",
    );
    let expected = bytes(
        "{format_version: 2, size: [1, 1, 1], structure_world_origin: [0, 0, 0], structure: {block_indices: [[I; 0]], entities: [], palette: {default: {block_palette: [{name: \"minecraft:stone\"}], block_position_data: {}}}}}",
    );
    assert_eq!(loads(&input).to_bytes().unwrap(), expected);
}

#[test]
fn a_new_structure_round_trips() {
    let structure = Structure::new([2, 3, 4]);
    let again = loads(&structure.to_bytes().unwrap()).into_value();
    assert_eq!(again, structure);
}

#[test]
fn write_json_writes_the_nbt_file() {
    let structure = loads(&fixture("format_2_1x1x1")).into_value();
    let mut out = Vec::new();
    structure
        .write_json(&mut out, WriteStyle::default())
        .unwrap();
    assert_eq!(out, fixture("format_2_1x1x1"));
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
