//! The root of the file and the tags beside `structure`: the NBT itself, `size`,
//! `structure_world_origin` and the `structure` compound.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_family_structure::{Palette, Structure};

use crate::common::{
    BODY, bytes, document, fails_with, fixture, loads, one_block, rejects, required, with_palette,
};

#[test]
fn a_file_that_is_not_nbt_reads_as_an_empty_compound() {
    // `NbtIo::readOrGetEmpty`: a corrupt file is an empty root compound, which fails with the
    // `format_version` text.
    let truncated = &bytes("{format_version: 1, size: [1, 1, 1]}")[..12];
    let not_a_compound = bytes("[1, 2, 3]");
    for input in [
        &b""[..],
        &b"{\"format_version\": 1}"[..],
        truncated,
        &not_a_compound,
    ] {
        let finding = fails_with(input, "structure/not_nbt", &required("format_version"));
        assert_eq!(finding.location.json_path.to_string(), "");
    }
}

#[test]
fn a_missing_size_is_required() {
    fails_with(
        &bytes(&format!(
            "{{format_version: 1, structure_world_origin: [0, 0, 0], structure: {{{BODY}}}}}"
        )),
        "structure/required",
        &required("size"),
    );
}

#[test]
fn a_size_that_is_an_int_array_is_missing() {
    fails_with(
        &fixture("size_int_array"),
        "structure/required",
        &required("size"),
    );
}

#[test]
fn a_size_of_2_or_4_ints_expects_3_elements() {
    for name in ["size_of_2_ints", "size_of_4_ints"] {
        let finding = fails_with(
            &fixture(name),
            "structure/three_elements",
            "The \"size\" field expects 3 elements.",
        );
        assert_eq!(finding.location.json_path.to_string(), "size");
    }
}

#[test]
fn a_negative_size_fails_in_every_component_and_zero_does_not() {
    // The fixture: `[1, -1, 1]` beside a valid body.
    fails_with(
        &fixture("size_negative"),
        "structure/negative",
        "The \"size\" field shouldn't have any negative values.",
    );
    for size in [
        "[-1, 1, 1]",
        "[1, -1, 1]",
        "[1, 1, -1]",
        "[-2147483648, 0, 0]",
    ] {
        fails_with(
            &bytes(&document(
                &format!("size: {size}, structure_world_origin: [0, 0, 0]"),
                "block_indices: [[], []], entities: [], palette: {}",
            )),
            "structure/negative",
            "The \"size\" field shouldn't have any negative values.",
        );
    }
    let empty = loads(&bytes(&document(
        "size: [0, 0, 0], structure_world_origin: [0, 0, 0]",
        "block_indices: [[], []], entities: [], palette: {}",
    )));
    assert_eq!(empty.size, [0, 0, 0]);
}

#[test]
fn a_missing_world_origin_is_required() {
    for origin in [
        "",
        "structure_world_origin: 3,",
        "structure_world_origin: [I; 0, 0, 0],",
    ] {
        let finding = fails_with(
            &one_block(origin, BODY),
            "structure/required",
            &required("structure_world_origin"),
        );
        assert_eq!(
            finding.location.json_path.to_string(),
            "structure_world_origin"
        );
    }
}

#[test]
fn a_world_origin_of_2_or_4_ints_expects_3_elements() {
    for origin in ["[1, 2]", "[1, 2, 3, 4]"] {
        fails_with(
            &one_block(&format!("structure_world_origin: {origin},"), BODY),
            "structure/three_elements",
            "The \"structure_world_origin\" field expects 3 elements.",
        );
    }
}

#[test]
fn a_root_without_structure_is_the_required_field_error() {
    let finding = fails_with(
        &fixture("structure_missing"),
        "structure/required",
        &required("structure"),
    );
    assert_eq!(finding.location.json_path.to_string(), "structure");
}

#[test]
fn a_structure_that_is_not_a_compound_is_required() {
    fails_with(
        &bytes(
            "{format_version: 1, size: [1, 1, 1], structure_world_origin: [0, 0, 0], structure: [1]}",
        ),
        "structure/required",
        &required("structure"),
    );
}

#[test]
fn a_container_tag_of_another_type_is_missing_as_vanilla_reads_it() {
    // `getList` / `getCompound` give vanilla nothing for a tag of another type, and its
    // text says "missing"; our code is `MissingRequiredField` for the absent and the mistyped
    // tag alike, at each of the seven reads.
    let origin = "structure_world_origin: [0, 0, 0],";
    let palette = "block_palette: [], block_position_data: {}";
    let cases: [(&str, Vec<u8>, &str); 7] = [
        (
            "size",
            bytes(&format!(
                "{{format_version: 1, size: \"1x1x1\", {origin} structure: {{{BODY}}}}}"
            )),
            "size",
        ),
        (
            "structure_world_origin",
            one_block("structure_world_origin: {},", BODY),
            "structure_world_origin",
        ),
        (
            "structure",
            bytes(&format!(
                "{{format_version: 1, size: [1, 1, 1], {origin} structure: 1b}}"
            )),
            "structure",
        ),
        (
            "block_indices",
            one_block(origin, "block_indices: {}, entities: [], palette: {}"),
            "structure/block_indices",
        ),
        (
            "palette",
            one_block(
                origin,
                "block_indices: [[0], [-1]], entities: [], palette: \"default\"",
            ),
            "structure/palette",
        ),
        (
            "block_position_data",
            with_palette("block_palette: [], block_position_data: [1]", "[]"),
            "structure/palette/default/block_position_data",
        ),
        (
            "entities",
            with_palette(palette, "{}"),
            "structure/entities",
        ),
    ];
    for (field, input, at) in cases {
        let finding = fails_with(&input, "structure/required", &required(field));
        assert_eq!(finding.location.json_path.to_string(), at);
    }
    // `block_palette` of another type: `palette.rs`.
}

#[test]
fn every_finding_of_a_structure_file_carries_its_pack_and_path() {
    use bedrock_addon_core::pack_identity::{PackPath, PackRef};
    let path = PackPath::from_static("structures/demo/test.mcstructure");
    let check = |found: &bedrock_addon_core::diagnostic::Diagnostics| {
        assert!(!found.is_empty());
        for finding in found {
            assert_eq!(
                finding.location.pack,
                Some(PackRef::app_data()),
                "{finding:#?}"
            );
            assert_eq!(finding.location.path.as_ref(), Some(&path), "{finding:#?}");
        }
    };
    // Loaded with an information.
    check(loads(&fixture("negative_indices")).diagnostics());
    // Rejected: no NBT at all.
    check(&rejects(b"not nbt"));
}

#[test]
fn a_new_structure_has_no_findings() {
    let structure = Structure::new([2, 3, 4]);
    assert!(structure.validate(&LoadContext::detached()).is_empty());
}

#[test]
fn validate_runs_the_load_rules() {
    let mut structure = Structure::new([1, 1, 1]);
    structure.size = [1, -1, 1];
    let findings = structure.validate(&LoadContext::detached());
    assert_eq!(findings.len(), 1);
    let finding = findings.iter().next().unwrap();
    assert_eq!(finding.code.id(), "structure/negative");
    assert_eq!(
        finding.code.to_string(),
        "The \"size\" field shouldn't have any negative values."
    );
}

#[test]
fn what_nbt_cannot_hold_is_a_syntax_error() {
    let mut structure = Structure::new([0, 0, 0]);
    structure
        .structure
        .palette
        .insert("p".repeat(40_000), Palette::default());
    let findings = structure.validate(&LoadContext::detached());
    assert_eq!(findings.len(), 1);
    let finding = findings.iter().next().unwrap();
    assert_eq!(finding.code.id(), "core/syntax");
    assert_eq!(finding.severity, Severity::Error);
}
