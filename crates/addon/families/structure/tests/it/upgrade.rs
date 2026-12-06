//! The step from format 1 to format 2 (`history::v1::Structure`): what it carries over of the
//! two layers of Ints and what the game's own load drops.

use bedrock_addon_core::version::FormatVersion;

use super::common::{bytes, fixture, loads, loads_v1};

/// A 1x1x1 format 1 structure with the `block_indices` text `indices`.
fn format_1(indices: &str) -> Vec<u8> {
    bytes(&format!(
        "{{format_version: 1, size: [1, 1, 1], structure_world_origin: [0, 0, 0], structure: {{block_indices: {indices}, entities: [], palette: {{}}}}}}"
    ))
}

#[test]
fn a_format_1_capture_is_read_as_written_before_the_upgrade() {
    let old = loads_v1(&fixture("capture_processors_test"));
    assert_eq!(
        old.structure.block_indices,
        [vec![0, 1, 2], vec![-1, -1, -1]]
    );
}

#[test]
fn the_upgrade_carries_layer_0_over_as_the_primary_layer() {
    let upgraded = loads(&fixture("capture_processors_test")).into_value();
    assert_eq!(upgraded.structure.block_indices.primary, [0, 1, 2]);
}

#[test]
fn the_upgrade_drops_a_second_layer_of_all_minus_1() {
    let upgraded = loads(&fixture("capture_processors_test")).into_value();
    assert_eq!(upgraded.structure.block_indices.secondary, None);
}

#[test]
fn the_upgrade_keeps_a_second_layer_that_places_blocks() {
    let upgraded = loads(&format_1("[[0], [0]]")).into_value();
    assert_eq!(upgraded.structure.block_indices.secondary, Some(vec![0]));
}

#[test]
fn an_upgraded_document_records_the_format_it_was_parsed_as() {
    let document = loads(&fixture("capture_processors_test"));
    assert!(document.version().upgraded);
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 0, 0));
}
