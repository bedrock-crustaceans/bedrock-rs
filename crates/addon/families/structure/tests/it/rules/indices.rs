//! `block_indices`: its two layers, their lengths against each other and against the volume,
//! and our information on an index outside the `default` palette.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Document;
use bedrock_addon_family_structure::{BlockIndices, Structure};

use crate::common::{ROOT, bytes, document, fails_with, fixture, loads, one_block, required};

#[test]
fn block_indices_missing_or_not_a_list_are_required() {
    let rest = r"entities: [], palette: {}";
    for indices in ["", "block_indices: 0,", "block_indices: [I; 0, -1],"] {
        let finding = fails_with(
            &one_block(
                "structure_world_origin: [0, 0, 0],",
                &format!("{indices} {rest}"),
            ),
            "structure/required",
            &required("block_indices"),
        );
        assert_eq!(
            finding.location.json_path.to_string(),
            "structure/block_indices"
        );
    }
}

#[test]
fn format_1_block_indices_must_have_exactly_2_layers() {
    for (name, count) in [("indices_1_layer", 1), ("indices_3_layers", 3)] {
        let finding = fails_with(
            &fixture(name),
            "structure/two_arrays",
            &format!(
                "The \"block_indices\" field should be an array with 2 arrays for format version 1 and instead we have {count} arrays."
            ),
        );
        assert_eq!(
            finding.location.json_path.to_string(),
            "structure/block_indices"
        );
    }
    fails_with(
        &bytes(&document(
            ROOT,
            "block_indices: [], entities: [], palette: {}",
        )),
        "structure/two_arrays",
        "The \"block_indices\" field should be an array with 2 arrays for format version 1 and instead we have 0 arrays.",
    );
}

/// A 1x1x1 format 2 structure with the `block_indices` member `indices`.
fn format_2(indices: &str) -> Vec<u8> {
    bytes(&format!(
        "{{format_version: 2, {ROOT}, structure: {{{indices}, entities: [], palette: {{}}}}}}"
    ))
}

#[test]
fn format_2_block_indices_must_have_1_or_2_layers() {
    for (indices, count) in [
        ("block_indices: []", 0),
        ("block_indices: [[I; 0], [I; -1], [I; -1]]", 3),
    ] {
        fails_with(
            &format_2(indices),
            "structure/one_or_two_arrays",
            &format!(
                "The \"block_indices\" field should be an array with 1 or 2 arrays and instead we have {count} arrays."
            ),
        );
    }
}

#[test]
fn format_2_layers_that_are_lists_fail() {
    fails_with(
        &format_2("block_indices: [[0], [-1]]"),
        "structure/first_array",
        "The \"block_indices\" field's first array is either missing or not a list.",
    );
}

#[test]
fn format_2_layers_of_unequal_length_fail() {
    fails_with(
        &format_2("block_indices: [[I; 0], [I; -1, -1]]"),
        "structure/same_size",
        "The \"block_indices\" field's arrays need to both be the same size.",
    );
}

#[test]
fn a_layer_that_is_not_a_list_fails() {
    // An NBT list holds one tag type, so both layers of the fixture are IntArrays and the
    // first is reported.
    fails_with(
        &fixture("indices_layers_int_arrays"),
        "structure/first_array",
        "The \"block_indices\" field's first array is either missing or not a list.",
    );
}

#[test]
fn layers_of_unequal_length_fail() {
    fails_with(
        &fixture("indices_unequal_layers"),
        "structure/same_size",
        "The \"block_indices\" field's arrays need to both be the same size.",
    );
    // The shorter layer may be either one.
    for layers in ["[[0], []]", "[[], [-1]]", "[[0, 0], [-1]]"] {
        fails_with(
            &bytes(&document(
                ROOT,
                &format!("block_indices: {layers}, entities: [], palette: {{}}"),
            )),
            "structure/same_size",
            "The \"block_indices\" field's arrays need to both be the same size.",
        );
    }
}

#[test]
fn an_index_count_other_than_the_volume_fails() {
    // The fixture has fewer indices than its volume; the document below has more.
    fails_with(
        &fixture("indices_below_volume"),
        "structure/volume",
        "The \"block_indices\" field should have as many elements as defined by the \"size\" field.",
    );
    fails_with(
        &bytes(&document(
            ROOT,
            "block_indices: [[0, 0], [-1, -1]], entities: [], palette: {}",
        )),
        "structure/volume",
        "The \"block_indices\" field should have as many elements as defined by the \"size\" field.",
    );
}

#[test]
fn two_empty_layers_skip_the_volume_check() {
    let document = loads(&fixture("indices_empty_layers"));
    assert_eq!(document.size, [2, 2, 2]);
    assert_eq!(document.structure.block_indices, BlockIndices::default());
}

#[test]
fn the_volume_is_an_i32_product_and_wraps() {
    // 65537 × 65537 × 1 = 2^32 + 2^17 + 1, which wraps to 131 073 as an i32: layers of that
    // length load, and the true volume would not.
    let layer = vec!["0"; 131_073].join(",");
    let document = loads(&bytes(&format!(
        "{{format_version: 1, size: [65537, 65537, 1], structure_world_origin: [0, 0, 0], structure: {{block_indices: [[{layer}], [{layer}]], entities: [], palette: {{}}}}}}"
    )));
    assert_eq!(document.structure.block_indices.primary.len(), 131_073);
    // 65536 × 65536 × 1 wraps to 0, which a one-index layer does not match: the check is not
    // skipped.
    fails_with(
        &bytes(
            "{format_version: 1, size: [65536, 65536, 1], structure_world_origin: [0, 0, 0], structure: {block_indices: [[0], [-1]], entities: [], palette: {}}}",
        ),
        "structure/volume",
        "The \"block_indices\" field should have as many elements as defined by the \"size\" field.",
    );
}

/// The info findings of `document`, as `(code name, tag path)`.
fn infos(document: &Document<Structure>) -> Vec<(String, String)> {
    document
        .diagnostics()
        .iter()
        .filter(|f| f.severity == Severity::Info)
        .map(|f| (f.code.id().to_owned(), f.location.json_path.to_string()))
        .collect()
}

/// The tag paths of the info findings of `document`.
fn noted(document: &Document<Structure>) -> Vec<String> {
    infos(document).into_iter().map(|(_, path)| path).collect()
}

/// A 1x1x2 structure whose layers are `layers` and whose `default` palette has two entries.
fn indexed(layers: &str) -> Document<Structure> {
    loads(&bytes(&document(
        "size: [1, 1, 2], structure_world_origin: [0, 0, 0]",
        &format!(
            "block_indices: {layers}, entities: [], palette: {{default: {{block_palette: [{{name: \"minecraft:stone\"}}, {{name: \"minecraft:dirt\"}}], block_position_data: {{}}}}}}"
        ),
    )))
}

#[test]
fn indices_from_minus_1_to_the_last_palette_entry_are_not_noted() {
    assert!(noted(&indexed("[[-1, 0], [1, -1]]")).is_empty());
    // Index 0 and -1 against a one-entry `default` palette.
    assert!(infos(&loads(&fixture("vanilla_1x1x1"))).is_empty());
}

#[test]
fn the_first_index_outside_the_palette_is_noted_per_layer() {
    // The palette length itself is outside; -2 is outside.
    assert_eq!(
        noted(&indexed("[[0, 2], [-1, -1]]")),
        ["structure/block_indices/0/1"]
    );
    assert_eq!(
        noted(&indexed("[[-2, 0], [-1, -1]]")),
        ["structure/block_indices/0/0"]
    );
    // Layer 1 is checked too, and each layer notes only its first.
    assert_eq!(
        noted(&indexed("[[9, 9], [-1, 7]]")),
        ["structure/block_indices/0/0", "structure/block_indices/1/1"]
    );
}

#[test]
fn only_the_default_palette_is_measured() {
    // No palettes at all: nothing is checked.
    assert!(infos(&loads(&fixture("palette_empty"))).is_empty());
    // Another palette is no `default`.
    let document = loads(&bytes(&document(
        ROOT,
        "block_indices: [[3], [-1]], entities: [], palette: {other: {block_palette: [], block_position_data: {}}}",
    )));
    assert!(noted(&document).is_empty());
}
