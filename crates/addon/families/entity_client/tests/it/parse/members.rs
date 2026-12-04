//! The members of a client entity file: the payload, the members a schema declares and the
//! ones it does not, wrong JSON types and nulls, and a member written twice.

use bedrock_addon_core::diagnostic::Severity;

use crate::common::*;

#[test]
fn a_document_without_the_payload_is_refused() {
    let d = rejected(entity(r#"{"format_version": "1.10.0"}"#, &cx()));
    assert!(find(&d, "visual/no_entity_definition", Severity::Error).is_some());
}

/// An `entity/` file whose payload is `minecraft:attachable` is the attachable family's: read
/// as a client entity, it has no client entity payload.
#[test]
fn an_attachable_payload_read_as_a_client_entity_is_refused() {
    let attachable = r#"{"format_version": "1.8.0", "minecraft:attachable": {"description": {"identifier": "demo:sword", "animation_controllers": [{"a": "controller.animation.a"}]}}}"#;
    let d = rejected(entity(attachable, &cx()));
    assert!(find(&d, "visual/no_entity_definition", Severity::Error).is_some());
}

/// A file with both payloads loads only the client entity. The game says nothing of the
/// attachable payload beside it; we note it at the member.
#[test]
fn the_attachable_payload_beside_a_client_entity_is_dropped_with_a_note() {
    for version in ["1.8.0", "1.10.0", "1.26.0"] {
        let document = loaded(entity(&both_payloads(version), &cx()));
        expect_at(
            document.diagnostics(),
            "core/dropped_field",
            Severity::Info,
            "minecraft:attachable",
        );
    }
}

/// `item` is the attachable's member; no schema declares it under
/// `minecraft:client_entity/description`, so the file is skipped.
#[test]
fn an_item_member_is_refused_as_not_valid_here() {
    for version in ["1.8.0", "1.10.0", "1.26.0"] {
        for item in [
            r#""item": "demo:sword""#,
            r#""item": {"demo:sword": "query.is_baby"}"#,
        ] {
            let d = rejected(entity(&ghost(version, item), &cx()));
            expect(&d, NOT_VALID, Severity::Error, &child("item"));
            expect_at(
                &d,
                NOT_VALID,
                Severity::Error,
                "minecraft:client_entity/description/item",
            );
        }
    }
}

#[test]
fn an_undeclared_root_or_payload_member_is_refused() {
    let text = r#"{"format_version": "1.10.0", "minecraft:client_entity": {"description": {"identifier": "demo:ghost"}}, "extra": 1}"#;
    let d = rejected(entity(text, &cx()));
    expect(&d, NOT_VALID, Severity::Error, &child("extra"));
    let text = r#"{"format_version": "1.10.0", "minecraft:client_entity": {"description": {"identifier": "demo:ghost"}, "components": {}}}"#;
    let d = rejected(entity(text, &cx()));
    expect(&d, NOT_VALID, Severity::Error, &child("components"));
    expect_at(
        &d,
        NOT_VALID,
        Severity::Error,
        "minecraft:client_entity/components",
    );
}

#[test]
fn a_member_named_extra_is_an_undeclared_member_like_any_other() {
    // The structs have no `extra` field to bind the name to.
    let d = rejected(entity(&ghost("1.26.0", r#""extra": 1"#), &cx()));
    expect(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'extra' not valid here.",
    );
}

#[test]
fn a_member_of_the_wrong_json_type_is_refused() {
    for (members, allowed) in [
        (r#""enable_attachables": "true""#, "bool"),
        (r#""materials": {"default": 3}"#, "string"),
        (r#""spawn_egg": {"texture_index": "3"}"#, "int"),
        (r#""min_engine_version": 3"#, "string, array"),
        (r#""scripts": {"scale": [1]}"#, "molang"),
        (r#""render_controllers": [3]"#, "string, object"),
        (r#""geometry": []"#, "object"),
    ] {
        let d = rejected(entity(&ghost("1.10.0", members), &cx()));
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
fn a_min_engine_version_string_that_is_no_version_reads_as_0_0_0() {
    let document = loaded(entity(
        &ghost("1.10.0", r#""min_engine_version": "soon""#),
        &cx(),
    ));
    silent(document.diagnostics());
    assert_eq!(
        document.min_engine_version(),
        bedrock_addon_core::version::SemVersion::new(0, 0, 0)
    );
}

/// An array or an object as the condition of a list entry is a wrong type the client entity
/// words by the member's name ("string"); the attachable's twin of the schema says "molang".
#[test]
fn a_list_entry_condition_of_the_wrong_type_is_refused_as_allowing_a_string() {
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
            let found = rejected(entity(&ghost(version, members), &cx()));
            assert_eq!(
                lines(&found),
                [format!(
                    "Error core/unknown_child_option minecraft:client_entity/description/{at} unknown child schema option type.  Allowed types: string"
                )],
                "{version} {members}"
            );
        }
    }
}

/// a `null` where the description declares a member is no value of that member. The strict
/// schema finds the child by name and no type option takes a null, so the file is refused
/// with the schema's text at the null, in every era (as the attachable family refuses it); it
/// is never read as an absent member and written back without it.
#[test]
fn a_null_where_a_member_is_declared_is_refused_at_the_null() {
    let wrong = "unknown child schema option type.  Allowed types: ";
    for version in ["1.8.0", "1.10.0", "1.26.0"] {
        for (members, tail, allowed) in [
            (r#""materials": null"#, "materials", "object"),
            (
                r#""materials": {"default": null}"#,
                "materials/default",
                "string",
            ),
            (
                r#""textures": {"default": "textures/a"}, "geometry": null"#,
                "geometry",
                "object",
            ),
            (
                r#""render_controllers": [null]"#,
                "render_controllers/0",
                "",
            ),
            (r#""scripts": null"#, "scripts", "object"),
            (
                r#""enable_attachables": null"#,
                "enable_attachables",
                "bool",
            ),
            (
                r#""spawn_egg": {"texture": null}"#,
                "spawn_egg/texture",
                "string",
            ),
        ] {
            let text = ghost(version, members);
            let d = rejected(entity(&text, &cx()));
            let errors: Vec<_> = d.iter().filter(|f| f.severity == Severity::Error).collect();
            assert_eq!(errors.len(), 1, "{version} {members}: {d:#?}");
            let found = errors[0];
            assert_eq!(
                found.code.id(),
                "core/unknown_child_option",
                "{version} {members}"
            );
            assert_eq!(
                found.location.json_path.to_string(),
                format!("minecraft:client_entity/description/{tail}"),
                "{version} {members}"
            );
            let message = found.code.to_string();
            assert!(message.starts_with(wrong), "{version} {members}: {message}");
            if !allowed.is_empty() {
                assert_eq!(&message[wrong.len()..], allowed, "{version} {members}");
            }
            // On the null itself.
            let span = found.location.span.expect("the null's span");
            assert_eq!(
                &text[span.offset as usize..(span.offset + span.len) as usize],
                "null",
                "{version} {members}"
            );
        }
    }
}

/// A `null` in a member the schema does not declare is that member's finding alone: "child
/// 'nonsense' not valid here.", and no word about the null.
#[test]
fn a_null_in_an_undeclared_member_is_that_member_s_finding_alone() {
    for version in ["1.8.0", "1.10.0", "1.26.0"] {
        let d = rejected(entity(&ghost(version, r#""nonsense": null"#), &cx()));
        let errors: Vec<_> = d
            .iter()
            .filter(|f| f.severity == Severity::Error)
            .map(|f| f.code.id())
            .collect();
        assert_eq!(errors, ["core/child_not_valid"], "{version}");
    }
}

/// Of a member written twice, the last value stands.
#[test]
fn of_a_member_written_twice_the_last_stands() {
    let text = r#"{"format_version": "1.26.0", "minecraft:client_entity": {"description": {"identifier": "demo:first", "identifier": "demo:ghost", "hide_armor": true, "hide_armor": false}}}"#;
    let document = loaded(entity(text, &cx()));
    assert_eq!(document.description.identifier.as_str(), "demo:ghost");
    assert!(!document.hide_armor());
}

#[test]
fn a_scripts_animate_is_no_member_of_1_8_0() {
    // A 1.8.0 `scripts.animate`: the 1.8.0 schema does not declare it and fails the file.
    let members = r#""animations": {"walk": "animation.x.walk"}, "animation_controllers": [{"move": "controller.animation.x.move"}], "scripts": {"animate": ["walk"]}"#;
    let d = rejected(entity(&ghost("1.8.0", members), &cx()));
    expect(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'animate' not valid here.",
    );
}
