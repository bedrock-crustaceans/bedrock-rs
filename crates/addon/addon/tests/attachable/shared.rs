//! The rules an attachable shares with a client entity (the entry-level rules and the
//! description members, which refer to the client entity's schema): the version gate and the description's schema. The tests keep the
//! client entity fixture ids (`v00`–`v09`, `l01`–`l23`) the rules were first pinned under.
//! Resource pack at `min_engine_version` 1.21.0 unless the row says otherwise.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::families::attachable::AnimationKind;
use bedrock_addon::version::FormatVersion;

use super::common::*;
use super::entity_rules::{NOT_VALID, TYPE_ERROR, child, entity_findings, scale_at};

#[test]
fn v08_prerelease() {
    let members = r#""animations": {"walk": "animation.ghost.walk"}"#;
    let document = loaded(attachable(&ghost("1.10.0-beta.1", members), &cx()));
    assert!(
        find(
            document.diagnostics(),
            "core/prerelease_format_version",
            Severity::Info
        )
        .is_some()
    );
    // Below 1.10.0, so the 1.8 struct and its step.
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 8, 0));
    assert!(document.version().upgraded);
}

#[test]
fn rule_7_a_document_without_the_payload_is_rejected() {
    let d = rejected(attachable(r#"{"format_version": "1.10.0"}"#, &cx()));
    assert!(find(&d, "visual/no_entity_definition", Severity::Error).is_some());
}

#[test]
fn rule_6a_an_undeclared_root_or_payload_member_fails_the_file() {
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
fn rule_6_wrong_json_types_fail_the_file() {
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
    // A string that is no version passes the schema and reads as 0.0.0.
    let document = loaded(attachable(
        &ghost("1.10.0", r#""min_engine_version": "soon""#),
        &cx(),
    ));
    silent(document.diagnostics());
    assert_eq!(
        document.min_engine_version(),
        bedrock_addon::version::SemVersion::new(0, 0, 0)
    );
}

#[test]
fn a_clamped_scale_leaves_the_path_of_a_later_wrong_type_where_it_is() {
    // An array is no Molang: the finding is `scripts.scale`'s, not the clamped member's. (A
    // number beyond `f32` there is clamped as the scale is: families/attachable/tests/attachable/numbers.rs.)
    let members = r#""held_item_scale": 1e39, "scripts": {"scale": []}"#;
    let text = ghost("1.26.0", members);
    clamp_changes_no_other_finding(&text, &[("1e39", "1e30", &scale_at())], entity_findings);
    let found = entity_findings(&text);
    expect_at(
        &found,
        "core/unknown_child_option",
        Severity::Error,
        "minecraft:attachable/description/scripts/scale",
    );
    expect(
        &found,
        "core/unknown_child_option",
        Severity::Error,
        "unknown child schema option type.  Allowed types: molang",
    );
}

/// The kind of an `animations` entry is one fact, so one type: a linker that asks a client
/// entity and an attachable for it compares the answers without a conversion.
#[cfg(feature = "client_entity")]
#[test]
fn the_kind_of_an_animations_entry_is_one_type_for_entities_and_attachables() {
    use std::any::TypeId;
    assert_eq!(
        TypeId::of::<bedrock_addon::families::client_entity::AnimationKind>(),
        TypeId::of::<AnimationKind>(),
        "the entity and attachable families share one AnimationKind"
    );
    assert_eq!(
        TypeId::of::<bedrock_addon::visual::AnimationKind>(),
        TypeId::of::<AnimationKind>()
    );
}
