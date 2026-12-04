//! The description's members and the document around them: which members each version
//! declares, the JSON type of each, and the payload a file must have.

use bedrock_addon_core::diagnostic::Severity;

use crate::common::*;

const NOT_VALID: &str = "core/child_not_valid";

const TYPE_ERROR: &str = "unknown child schema option type.  Allowed types: ";

fn child(name: &str) -> String {
    format!("child '{name}' not valid here.")
}

const ENTITY: &str = r#"{"format_version": "1.10.0", "minecraft:client_entity": {"description": {"identifier": "example:ghost"}}}"#;

const BOTH: &str = r#"{"format_version": "1.10.0", "minecraft:client_entity": {"description": {"identifier": "example:ghost"}}, "minecraft:attachable": {"description": {"identifier": "example:sword", "item": "example:blade"}}}"#;

#[test]
fn a_document_without_the_payload_is_refused() {
    let d = rejected(attachable(r#"{"format_version": "1.10.0"}"#, &cx()));
    assert!(find(&d, "visual/no_entity_definition", Severity::Error).is_some());
}

#[test]
fn an_undeclared_root_or_payload_member_fails_the_file() {
    let text = r#"{"format_version": "1.10.0", "minecraft:attachable": {"description": {"identifier": "demo:ghost"}}, "extra": 1}"#;
    let d = rejected(attachable(text, &cx()));
    expect(&d, NOT_VALID, Severity::Error, &child("extra"));
    let text = r#"{"format_version": "1.10.0", "minecraft:attachable": {"description": {"identifier": "demo:ghost"}, "components": {}}}"#;
    let d = rejected(attachable(text, &cx()));
    expect(&d, NOT_VALID, Severity::Error, &child("components"));
    expect_at(
        &d,
        NOT_VALID,
        Severity::Error,
        "minecraft:attachable/components",
    );
}

#[test]
fn a_member_of_the_wrong_json_type_fails_the_file() {
    for (members, allowed) in [
        (r#""enable_attachables": "true""#, "bool"),
        (r#""materials": {"default": 3}"#, "string"),
        (r#""spawn_egg": {"texture_index": "3"}"#, "int"),
        (r#""min_engine_version": 3"#, "string, array"),
        (r#""scripts": {"scale": [1]}"#, "molang"),
        (r#""render_controllers": [3]"#, "string, object"),
        (r#""geometry": []"#, "object"),
    ] {
        let d = rejected(attachable(&ghost("1.10.0", members), &cx()));
        expect(
            &d,
            "core/unknown_child_option",
            Severity::Error,
            &format!("{TYPE_ERROR}{allowed}"),
        );
    }
}

/// A string that is no version passes the schema and reads as 0.0.0.
#[test]
fn a_min_engine_version_that_is_no_version_reads_as_0_0_0() {
    let document = loaded(attachable(
        &ghost("1.10.0", r#""min_engine_version": "soon""#),
        &cx(),
    ));
    silent(document.diagnostics());
    assert_eq!(
        document.min_engine_version(),
        bedrock_addon_core::version::SemVersion::new(0, 0, 0)
    );
}

#[test]
fn held_item_scale_is_a_description_member_from_1_26_0_only() {
    let members = r#""held_item_scale": 0.5"#;
    for version in ["1.8.0", "1.10.0", "1.25.99"] {
        let d = rejected(attachable(&ghost(version, members), &cx()));
        expect(&d, NOT_VALID, Severity::Error, &child("held_item_scale"));
        assert_eq!(d.len(), 1);
    }
    let document = loaded(attachable(&ghost("1.26.0", members), &cx()));
    silent(document.diagnostics());
    assert_eq!(document.held_item_scale(), 0.5);
}

/// `offset` is an animation key in vanilla's files, never a description member.
#[test]
fn offset_is_no_description_member() {
    for version in ["1.8.0", "1.10.0", "1.26.0"] {
        let d = rejected(attachable(&ghost(version, r#""offset": [0, 1, 0]"#), &cx()));
        expect(&d, NOT_VALID, Severity::Error, &child("offset"));
    }
}

#[test]
fn animation_controllers_is_no_member_from_1_10_0() {
    for version in ["1.10.0", "1.26.0"] {
        let d = rejected(attachable(
            &ghost(version, r#""animation_controllers": []"#),
            &cx(),
        ));
        expect(
            &d,
            NOT_VALID,
            Severity::Error,
            &child("animation_controllers"),
        );
    }
}

#[test]
fn a_member_named_extra_is_an_undeclared_member_like_any_other() {
    // The structs have no `extra` field to bind the name to.
    let d = rejected(attachable(&ghost("1.26.0", r#""extra": 1"#), &cx()));
    expect(
        &d,
        "core/child_not_valid",
        bedrock_addon_core::diagnostic::Severity::Error,
        "child 'extra' not valid here.",
    );
}

#[test]
fn of_a_description_member_written_twice_the_last_stands() {
    let text = r#"{"format_version": "1.26.0", "minecraft:attachable": {"description": {"identifier": "demo:first", "identifier": "demo:ghost", "hide_armor": true, "hide_armor": false}}}"#;
    let document = loaded(attachable(text, &cx()));
    assert_eq!(document.description.identifier.as_str(), "demo:ghost");
    assert!(!document.hide_armor());
}

#[test]
fn a_file_with_both_payloads_read_alone_is_refused() {
    let d = rejected(attachable(BOTH, &cx()));
    expect_at(
        &d,
        "core/ignored_payload",
        Severity::Error,
        "minecraft:attachable",
    );
    assert_eq!(d.len(), 1);
}

/// A client entity is no attachable: read alone as one, it is refused at its payload.
#[test]
fn a_client_entity_read_alone_as_an_attachable_is_refused_at_its_payload() {
    let d = rejected(attachable(ENTITY, &cx()));
    expect_at(
        &d,
        "core/ignored_payload",
        Severity::Error,
        "minecraft:client_entity",
    );
}

/// An array or an object as the condition of a list entry is a wrong type the attachable
/// words as Molang; the client entity says "string".
#[test]
fn a_list_entry_condition_of_the_wrong_type_is_refused_naming_molang() {
    for version in ["1.10.0", "1.26.0"] {
        for (members, at) in [
            (
                r#""render_controllers": [{"c": []}]"#,
                "render_controllers/0/c",
            ),
            (
                r#""scripts": {"animate": [{"w": []}]}"#,
                "scripts/animate/0/w",
            ),
        ] {
            let found = rejected(attachable(&ghost(version, members), &cx()));
            assert_eq!(
                lines(&found),
                [format!(
                    "Error core/unknown_child_option minecraft:attachable/description/{at} unknown child schema option type.  Allowed types: molang"
                )],
                "{version} {members}"
            );
        }
    }
}
