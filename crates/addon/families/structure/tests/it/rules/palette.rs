//! `entities` and `palette`: the palettes, their block palettes, the block position data with
//! its block entities and ticks, and the order vanilla reads them in.

use crate::common::{
    ROOT, bytes, document, fails_with, fixture, loads, one_block, positions, required, with_palette,
};

#[test]
fn a_structure_without_entities_is_the_required_field_error() {
    let finding = fails_with(
        &fixture("entities_missing"),
        "structure/required",
        &required("entities"),
    );
    assert_eq!(finding.location.json_path.to_string(), "structure/entities");
}

#[test]
fn an_entity_that_is_not_a_compound_fails_the_file() {
    let finding = fails_with(
        &fixture("entities_of_ints"),
        "structure/invalid_entity",
        "At index 0 while reading \"entities\", we found an invalid entity in the list of entities.",
    );
    assert_eq!(
        finding.location.json_path.to_string(),
        "structure/entities/0"
    );
}

#[test]
fn a_structure_without_palette_is_the_required_field_error() {
    let finding = fails_with(
        &fixture("palette_missing"),
        "structure/required",
        &required("palette"),
    );
    assert_eq!(finding.location.json_path.to_string(), "structure/palette");
}

#[test]
fn a_palette_tag_that_is_not_a_compound_is_required() {
    fails_with(
        &one_block(
            "structure_world_origin: [0, 0, 0],",
            "block_indices: [[0], [-1]], entities: [], palette: [1]",
        ),
        "structure/required",
        &required("palette"),
    );
}

#[test]
fn a_named_palette_that_is_not_a_compound_fails() {
    let finding = fails_with(
        &fixture("palette_entry_int"),
        "structure/compound_elements",
        "Expected a compound tag when parsing elements of \"palette\" field.",
    );
    assert_eq!(
        finding.location.json_path.to_string(),
        "structure/palette/default"
    );
}

#[test]
fn a_palette_without_block_palette_is_the_required_field_error() {
    for block_palette in ["", "block_palette: 1,"] {
        let finding = fails_with(
            &with_palette(&format!("{block_palette} block_position_data: {{}}"), "[]"),
            "structure/required",
            &required("block_palette"),
        );
        assert_eq!(
            finding.location.json_path.to_string(),
            "structure/palette/default/block_palette"
        );
    }
}

#[test]
fn a_block_palette_entry_that_is_not_a_compound_fails() {
    let finding = fails_with(
        &fixture("block_palette_of_ints"),
        "structure/invalid_block",
        "At index 0 while reading \"block_palette\", we found an invalid block in the palette, we were expecting a compound tag here.",
    );
    assert_eq!(
        finding.location.json_path.to_string(),
        "structure/palette/default/block_palette/0"
    );
}

#[test]
fn palettes_are_read_before_entities() {
    fails_with(
        &with_palette("block_position_data: {}", "[4]"),
        "structure/required",
        &required("block_palette"),
    );
}

#[test]
fn the_first_bad_palette_by_name_is_the_one_reported() {
    // `b` is not a compound, `a` lacks `block_palette`: vanilla's sorted map reaches `a` first.
    let finding = fails_with(
        &bytes(&document(
            ROOT,
            "block_indices: [[0], [-1]], entities: [], palette: {b: 1, a: {block_position_data: {}}}",
        )),
        "structure/required",
        "\"block_palette\" field, a required field, is missing from the structure.",
    );
    assert_eq!(
        finding.location.json_path.to_string(),
        "structure/palette/a/block_palette"
    );
}

#[test]
fn a_palette_without_block_position_data_is_the_required_field_error() {
    let finding = fails_with(
        &fixture("block_position_data_missing"),
        "structure/required",
        &required("block_position_data"),
    );
    assert_eq!(
        finding.location.json_path.to_string(),
        "structure/palette/default/block_position_data"
    );
}

#[test]
fn a_block_position_key_that_is_not_a_number_fails() {
    fails_with(
        &fixture("block_position_key_not_a_number"),
        "structure/not_a_number",
        "Expected a string formatted as a number when parsing contents of the \"block_position_data\" field, but got \"a\"",
    );
}

#[test]
fn a_block_position_key_that_is_no_whole_decimal_i32_fails() {
    for key in [
        "\"\"",
        "\"1.5\"",
        "\" 1\"",
        "\"1 \"",
        "\"0x1\"",
        "\"2147483648\"",
        "\"-2147483649\"",
        "\"1a\"",
    ] {
        let text = key.trim_matches('"');
        fails_with(
            &positions(&format!("{key}: {{}}")),
            "structure/not_a_number",
            &format!(
                "Expected a string formatted as a number when parsing contents of the \"block_position_data\" field, but got \"{text}\""
            ),
        );
    }
}

#[test]
fn block_position_keys_are_not_checked_against_the_volume() {
    let document = loads(&with_palette(
        r#"block_palette: [], block_position_data: {"-5": {}, "900": {tick_queue_data: [{other: 1b}]}}"#,
        "[]",
    ));
    let positions = &document.structure.palette["default"].block_position_data;
    assert_eq!(positions.keys().copied().collect::<Vec<_>>(), [-5, 900]);
}

#[test]
fn a_block_position_value_that_is_not_a_compound_fails() {
    let finding = fails_with(
        &fixture("block_position_value_int"),
        "structure/compound_value",
        "Expected a compound tag when parsing elements of \"block_position_data\" field at the value for \"0\".",
    );
    assert_eq!(
        finding.location.json_path.to_string(),
        "structure/palette/default/block_position_data/0"
    );
}

#[test]
fn a_block_entity_that_is_not_a_compound_fails() {
    fails_with(
        &fixture("block_entity_data_int"),
        "structure/compound_field",
        "Expected a compound tag for the \"block_entity_data\" field.",
    );
}

#[test]
fn a_block_entity_is_read_before_the_tick_queue() {
    fails_with(
        &positions(r#""0": {tick_queue_data: 1, block_entity_data: 1}"#),
        "structure/compound_field",
        "Expected a compound tag for the \"block_entity_data\" field.",
    );
}

#[test]
fn tick_queue_data_that_is_not_a_list_fails() {
    fails_with(
        &fixture("tick_queue_data_int"),
        "structure/list_field",
        "Expected a list tag for the \"tick_queue_data\" field.",
    );
}

#[test]
fn a_tick_that_is_not_a_compound_fails() {
    let finding = fails_with(
        &fixture("tick_queue_data_of_ints"),
        "structure/compound_at",
        "Expected a compound tag at index 0 when parsing elements of \"tick_queue_data\" field.",
    );
    assert_eq!(
        finding.location.json_path.to_string(),
        "structure/palette/default/block_position_data/0/tick_queue_data/0"
    );
}
