//! The document around the payload: its JSON, its root members and the payload's key.

use crate::common::{
    CEREAL, LEGACY, assert_lacks, context, effect, effect_with, findings, load, loaded, refusals,
    rejected, texts,
};

/// A plain effect loads in both eras, and at the boundary between them, without a finding.
#[test]
fn a_plain_effect_loads_in_both_eras_without_a_finding() {
    for version in [LEGACY, "1.20.79", "1.20.80", CEREAL, "1.26.30"] {
        let document = load(&effect(version, ""), &context()).expect(version);
        assert_eq!(
            findings(document.diagnostics()),
            [] as [&str; 0],
            "{version}"
        );
        assert_eq!(document.description.identifier.as_str(), "demo:spark");
    }
    assert_lacks(loaded(&effect(LEGACY, "")).diagnostics(), "component!");
}

#[test]
fn text_that_is_no_json_is_refused() {
    assert_eq!(
        rejected("{").iter().next().map(|d| d.code.id()),
        Some("core/document_json")
    );
}

/// Content after the root value refuses the document in both eras: the particle effect is a
/// `MinecraftDocumentInput`, whose JSON parse stops at it.
#[test]
fn content_after_the_root_value_refuses_the_document() {
    for version in [LEGACY, CEREAL] {
        let plain = effect(version, "");
        for tail in [
            " garbage",
            "\n{\"format_version\": \"1.0.0\"}",
            " ] 100000000000000000000",
        ] {
            let refused = rejected(&format!("{plain}{tail}"));
            assert_eq!(
                texts(&refused),
                [
                    "Error  core/document_json: Failed to parse the Minecraft Document JSON: The document root must not be followed by other values."
                ],
                "{version}{tail}"
            );
            let span = refused.iter().next().unwrap().location.span;
            let span = span.expect("the finding is on the content");
            assert_eq!(span.offset as usize, plain.len() + 1, "{version}{tail}");
            assert_eq!(span.len as usize, tail.trim().len(), "{version}{tail}");
        }
    }
}

#[test]
fn white_space_and_a_comment_after_the_root_value_are_no_content() {
    for version in [LEGACY, CEREAL] {
        let plain = effect(version, "");
        let effect = loaded(&format!("{plain} \n// the end\n"));
        assert_eq!(findings(effect.diagnostics()), [] as [&str; 0], "{version}");
    }
}

/// A document from 1.20.80 has exactly two root members.
#[test]
fn a_third_root_member_refuses_a_document_from_1_20_80() {
    let text = effect("1.26.30", "");
    let with_extra = format!(r#"{{"x": 1, {}"#, &text[1..]);
    assert_eq!(
        texts(&rejected(&with_extra)),
        [
            "Error  core/document_member_count: A Minecraft Document must have exactly two members: \"format_version\" and a payload member"
        ]
    );
}

#[test]
fn a_document_from_1_20_80_without_a_payload_is_refused() {
    assert_eq!(
        texts(&rejected(r#"{"format_version": "1.26.30"}"#)),
        ["Error  core/payload_missing: The payload of the Minecraft Document is missing"]
    );
}

#[test]
fn a_legacy_document_without_a_payload_is_refused() {
    assert_eq!(
        texts(&rejected(r#"{"format_version": "1.10.0"}"#)),
        ["Error particle_effect particle/no_payload: no particle_effect field was given"]
    );
}

/// The game builds its input with the key `particle_effect`, so a payload keyed
/// `particle_effects` fails the payload-key check.
#[test]
fn a_payload_under_another_key_is_refused() {
    let renamed = effect("1.26.30", "").replace("\"particle_effect\"", "\"particle_effects\"");
    assert_eq!(
        texts(&rejected(&renamed)),
        [
            "Error  core/payload_under_other_key: The payload key does not match the expected one. Expected: 'particle_effect'. Actual: 'particle_effects'."
        ]
    );
}

/// A file nested deeper than the limit is refused before it is parsed.
#[test]
fn a_file_nested_past_the_limit_is_refused() {
    let nested = format!("{}1{}", "[".repeat(200), "]".repeat(200));
    let text = effect_with(CEREAL, &format!(r#""x": {nested}"#));
    assert_eq!(refusals(&text), [(String::new(), "core/syntax")]);
}
