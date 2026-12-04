//! The `format_version` of a meta file: the one slice at exactly 1.26.40, and the envelope of a
//! document that names it.

use bedrock_addon_family_persona::PieceType;
use bedrock_addon_json::Value;

use crate::common::{first, found, hat_with, load_hat, message, only, refused, value};

#[test]
fn a_1_26_40_format_version_beside_flat_members_has_the_wrong_member_count() {
    // From 1.26.40 the version is read; a flat file with one fails the two-member envelope
    // check.
    let pieces = hat_with(r#""format_version": "1.26.40""#);
    assert_eq!(refused(&pieces), ["error core/document_member_count"]);
    assert_eq!(
        message(&first(&pieces, "core/document_member_count")),
        "A Minecraft Document must have exactly two members: \"format_version\" and a payload member"
    );
}

#[test]
fn an_older_format_version_beside_flat_members_has_no_parser() {
    let pieces = hat_with(r#""format_version": "1.20.0""#);
    assert_eq!(
        refused(&pieces),
        ["error core/no_parser_for_version format_version"]
    );
}

#[test]
fn a_document_with_the_envelope_is_read_from_its_payload() {
    // At exactly 1.26.40 the envelope is the loader's document form.
    let pieces = load_hat(
        r#"{ "format_version": "1.26.40", "minecraft:persona_piece_meta": { "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "hat", "piece_type": "persona_top" } }"#,
    );
    assert_eq!(found(&pieces), Vec::<String>::new());
    let meta = value(&pieces);
    assert_eq!(meta.piece_type(), PieceType::Top);
    assert_eq!(
        meta.envelope.as_ref().and_then(Value::as_str),
        Some("1.26.40")
    );
    assert_eq!(only(&pieces).name_key(), "persona.hat.title");
}

#[test]
fn the_payload_of_an_envelope_is_read_as_strictly_as_a_flat_file() {
    let pieces = load_hat(
        r#"{ "format_version": "1.26.40", "minecraft:persona_piece_meta": { "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "hat", "piece_type": "persona_top", "foo": 1, "body_variant": "huge" } }"#,
    );
    assert_eq!(
        refused(&pieces),
        [
            "error core/unrecognized_field minecraft:persona_piece_meta/foo",
            "error core/invalid_enum_line minecraft:persona_piece_meta/body_variant",
        ]
    );
}

#[test]
fn a_version_other_than_1_26_40_has_no_parser() {
    // The loader's range is [1.26.40, 1.26.40]: every other version, the newer ones and a
    // pre-release of 1.26.40 included; `beta` has no slice either.
    for version in [
        r#""1.26.50""#,
        r#""1.26.60""#,
        r#""1.26.30""#,
        r#""1.26.40-beta.1""#,
        r#""beta""#,
        "[1, 26, 50]",
    ] {
        let pieces = load_hat(&format!(
            r#"{{ "format_version": {version}, "minecraft:persona_piece_meta": {{ "piece_id": "x", "piece_name": "hat", "piece_type": "persona_top" }} }}"#
        ));
        assert_eq!(
            refused(&pieces),
            ["error core/no_parser_for_version format_version"],
            "{version}"
        );
        assert!(
            message(&first(&pieces, "core/no_parser_for_version"))
                .starts_with("unsupported version: no parser available for version "),
            "{version}"
        );
    }
}

#[test]
fn the_array_form_of_1_26_40_is_1_26_40() {
    let pieces = load_hat(
        r#"{ "format_version": [1, 26, 40], "minecraft:persona_piece_meta": { "piece_id": "x", "piece_name": "hat", "piece_type": "persona_top" } }"#,
    );
    assert_eq!(found(&pieces), Vec::<String>::new());
}

#[test]
fn a_format_version_that_is_no_version_is_malformed() {
    for version in ["true", r#""one""#, "1.5", "null"] {
        let pieces = load_hat(&format!(
            r#"{{ "format_version": {version}, "minecraft:persona_piece_meta": {{}} }}"#
        ));
        assert_eq!(
            refused(&pieces),
            ["error core/malformed_format_version format_version"],
            "{version}"
        );
    }
}

#[test]
fn a_third_member_beside_the_version_and_the_payload_has_the_wrong_member_count() {
    let pieces = load_hat(
        r#"{ "format_version": "1.26.40", "minecraft:persona_piece_meta": { "piece_type": "persona_top" }, "piece_name": "hat" }"#,
    );
    assert_eq!(refused(&pieces), ["error core/document_member_count"]);
}

#[test]
fn a_document_without_its_payload_member_is_missing_the_payload() {
    let pieces = load_hat(r#"{ "format_version": "1.26.40", "minecraft:persona_piece": {} }"#);
    assert_eq!(refused(&pieces), ["error core/missing_payload"]);
}

#[test]
fn a_payload_that_is_no_object_is_of_the_wrong_type() {
    let pieces = load_hat(r#"{ "format_version": "1.26.40", "minecraft:persona_piece_meta": 3 }"#);
    assert_eq!(
        refused(&pieces),
        ["error core/invalid_type minecraft:persona_piece_meta"]
    );
}

#[test]
fn without_a_version_the_payload_key_is_an_unknown_member_of_the_flat_file() {
    let pieces = load_hat(r#"{ "minecraft:persona_piece_meta": {} }"#);
    assert_eq!(
        refused(&pieces),
        [
            "error core/unrecognized_field minecraft:persona_piece_meta",
            "error core/missing_required_field piece_id",
            "error core/missing_required_field piece_name",
            "error core/missing_required_field piece_type",
        ]
    );
}
