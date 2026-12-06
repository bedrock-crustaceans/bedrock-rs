//! The two versions a structure file carries: `format_version` (1 and 2, the two the game
//! reads; format 1 is read as written and upgraded to 2) and
//! `neighbor_aware_block_upgrade_version` (0 or 1), each refused outside its range with
//! vanilla's text.

use bedrock_addon_core::document::Content;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_structure::Structure;
use nbtx::Value;

use super::common::{BODY, bytes, fails_with, fixture, loads, loads_v2, required};

/// A valid structure with the `format_version` `value`.
fn with_format_version(value: i32) -> Vec<u8> {
    bytes(&format!(
        "{{format_version: {value}, size: [1, 1, 1], structure_world_origin: [0, 0, 0], structure: {{{BODY}}}}}"
    ))
}

#[test]
fn a_format_version_of_0_or_none_is_the_required_field_error() {
    for name in ["format_version_0", "format_version_missing"] {
        let finding = fails_with(
            &fixture(name),
            "structure/required",
            &required("format_version"),
        );
        assert_eq!(finding.location.json_path.to_string(), "format_version");
    }
}

#[test]
fn a_format_version_short_reads_as_0_which_is_required() {
    fails_with(
        &fixture("format_version_short"),
        "structure/required",
        &required("format_version"),
    );
}

#[test]
fn a_format_2_capture_is_read_as_written_with_its_one_layer() {
    let input = fixture("capture_pokedrock_pokestreet");
    let structure = loads_v2(&input);
    assert_eq!(structure.size, [3, 1, 15]);
    assert_eq!(
        structure.structure.palette["default"].block_palette.len(),
        5
    );
    assert_eq!(structure.structure.block_indices.primary.len(), 45);
    assert_eq!(structure.structure.block_indices.secondary, None);
    assert!(!loads(&input).version().upgraded);
}

#[test]
fn a_format_2_capture_keeps_its_second_layer() {
    let structure = loads_v2(&fixture("capture_reimagined_tall_seagrass"));
    let second = structure.structure.block_indices.secondary.unwrap();
    assert_eq!(
        second.len(),
        structure.structure.block_indices.primary.len()
    );
    assert!(second.iter().any(|index| *index != -1));
}

#[test]
fn a_format_version_above_2_is_larger_than_the_current_version() {
    let finding = fails_with(
        &with_format_version(3),
        "structure/larger_version",
        "\"format_version\" field has a value larger than the current version.  We expect a format version with a value at most 2 and got 3.",
    );
    assert_eq!(finding.location.json_path.to_string(), "format_version");
    fails_with(
        &with_format_version(i32::MAX),
        "structure/larger_version",
        "\"format_version\" field has a value larger than the current version.  We expect a format version with a value at most 2 and got 2147483647.",
    );
}

#[test]
fn a_negative_format_version_is_smaller_than_the_current_version() {
    fails_with(
        &fixture("format_version_minus_1"),
        "structure/smaller_version",
        "\"format_version\" field has a value smaller than the current version.  We expect a format version with a value at most 2 and got -1.",
    );
    fails_with(
        &with_format_version(i32::MIN),
        "structure/smaller_version",
        "\"format_version\" field has a value smaller than the current version.  We expect a format version with a value at most 2 and got -2147483648.",
    );
}

#[test]
fn a_neighbor_aware_version_outside_0_to_1_is_an_invalid_value() {
    for (name, value) in [
        ("neighbor_aware_version_2", 2),
        ("neighbor_aware_version_minus_1", -1),
    ] {
        let finding = fails_with(
            &fixture(name),
            "structure/invalid_value",
            &format!(
                "\"neighbor_aware_block_upgrade_version\" field has an invalid value of {value}. Valid values are 0 and up to 1."
            ),
        );
        assert_eq!(
            finding.location.json_path.to_string(),
            "neighbor_aware_block_upgrade_version"
        );
    }
}

#[test]
fn a_neighbor_aware_version_string_is_not_an_integer() {
    fails_with(
        &fixture("neighbor_aware_version_string"),
        "structure/not_an_integer",
        "\"neighbor_aware_block_upgrade_version\" field is not an integer.",
    );
}

#[test]
fn an_absent_neighbor_aware_version_reads_as_0() {
    let document = loads(&fixture("neighbor_aware_version_absent"));
    assert_eq!(document.neighbor_aware_block_upgrade_version, None);
    // Absent is version 0 (`None`): walls are re-connected when placed.
    assert_eq!(document.neighbor_aware_block_upgrade_version(), 0);
    let wall = &document.structure.palette["default"].block_palette[0];
    assert_eq!(
        wall.get(b"name".as_slice()),
        Some(&Value::String("minecraft:cobblestone_wall".into()))
    );
}

/// A valid structure with `neighbor_aware_block_upgrade_version` `value`.
fn with_neighbor_aware_version(value: i32) -> Vec<u8> {
    bytes(&format!(
        "{{format_version: 1, neighbor_aware_block_upgrade_version: {value}, size: [1, 1, 1], structure_world_origin: [0, 0, 0], structure: {{block_indices: [[], []], entities: [], palette: {{}}}}}}"
    ))
}

#[test]
fn the_neighbor_aware_bound_is_1_for_every_engine() {
    // 1.26.20 accepts 0..=1 (`WallBlock`); the 1.26.51 headers know up to 4
    // (`ThinFenceAndTripWireBlock`) but not the release that raised the bound, so we keep 1
    // for every target engine.
    let path = PackPath::from_static("structures/demo/x.mcstructure");
    for engine in [FormatVersion::new(1, 26, 20), FormatVersion::new(1, 26, 50)] {
        let mut cx = LoadContext::detached();
        cx.engine_version = engine;
        for value in [0, 1] {
            let loaded = Structure::parse(&path, &with_neighbor_aware_version(value), &cx);
            assert!(loaded.is_ok(), "{engine}: {value}");
        }
        for value in [2, 3, 4] {
            let rejected = Structure::parse(&path, &with_neighbor_aware_version(value), &cx)
                .expect_err("rejected");
            let finding = rejected.diagnostics.iter().next().unwrap();
            assert_eq!(
                finding.code.id(),
                "structure/invalid_value",
                "{engine}: {value}"
            );
            assert_eq!(
                finding.code.to_string(),
                format!(
                    "\"neighbor_aware_block_upgrade_version\" field has an invalid value of {value}. Valid values are 0 and up to 1."
                )
            );
        }
    }
}
