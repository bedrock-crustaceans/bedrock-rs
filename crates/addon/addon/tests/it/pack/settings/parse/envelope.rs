//! The envelope: `format_version` and one payload member, under the right key or a foreign one.

use bedrock_addon::diagnostic::codes;
use bedrock_addon::diagnostic::{Code as C, Diagnostics, Severity};

use crate::pack::settings::common::{
    EMPTY_ENTRY, PACK, WORLD, at, closes, document, fails_at, loads, loads_text, names, parse_text,
    refused, refused_text,
};

/// Whether `found` holds a `PayloadKeyMismatch`.
fn mismatch(found: &Diagnostics) -> bool {
    found
        .iter()
        .any(|d| matches!(d.code.id(), "core/payload_key_mismatch"))
}

#[test]
fn a_foreign_payload_key_is_not_looked_at_below_the_floor() {
    let text = format!(r#"{{"format_version": "1.21.99", "x": {EMPTY_ENTRY}}}"#);
    let found = refused_text(WORLD, &text);
    assert!(!mismatch(&found), "{found:#?}");
    assert_eq!(
        names(&found, Severity::Error),
        ["core/no_parser_for_version", "pack_settings/load_failed"]
    );
}

#[test]
fn a_foreign_payload_key_loads_under_an_array_version_and_in_either_member_order() {
    for text in [
        format!(r#"{{"format_version": [1, 21, 100], "x": {EMPTY_ENTRY}}}"#),
        format!(r#"{{"x": {EMPTY_ENTRY}, "format_version": "1.21.100"}}"#),
        format!("{{\"format_version\": \"1.26.40\", \"x\"\n\t :\n {EMPTY_ENTRY}}}"),
    ] {
        let loaded = parse_text(WORLD, &text).unwrap_or_else(|r| panic!("{:#?}", r.diagnostics));
        assert_eq!(loaded.settings[0].pack_id, PACK, "{text}");
        assert!(mismatch(loaded.diagnostics()), "{text}");
        let warning = loaded
            .diagnostics()
            .iter()
            .find(|d| matches!(d.code.id(), "core/payload_key_mismatch"))
            .unwrap();
        let span = warning.location.span.unwrap();
        let start = usize::try_from(span.offset).unwrap();
        let end = start + usize::try_from(span.len).unwrap();
        assert_eq!(&text[start..end], "\"x\"", "the quoted name");
    }
}

#[test]
fn a_foreign_payload_key_with_an_escaped_quote_is_found_whole() {
    let text = format!(r#"{{"format_version": "1.21.100", "a\"b": {EMPTY_ENTRY}}}"#);
    let loaded = parse_text(WORLD, &text).unwrap_or_else(|r| panic!("{:#?}", r.diagnostics));
    let warning = loaded
        .diagnostics()
        .iter()
        .find(|d| matches!(d.code.id(), "core/payload_key_mismatch"))
        .unwrap();
    assert_eq!(warning.location.json_path.to_string(), "a\"b");
    let span = warning.location.span.unwrap();
    let start = usize::try_from(span.offset).unwrap();
    let end = start + usize::try_from(span.len).unwrap();
    assert_eq!(&text[start..end], r#""a\"b""#);
}

#[test]
fn two_foreign_members_are_the_envelope_error_without_a_mismatch_finding() {
    let text = format!(r#"{{"format_version": "1.21.100", "x": {EMPTY_ENTRY}, "y": 1}}"#);
    let found = refused_text(WORLD, &text);
    assert!(!mismatch(&found));
    assert_eq!(
        names(&found, Severity::Error),
        ["core/document_member_count", "pack_settings/load_failed"]
    );
}

#[test]
fn the_right_payload_key_has_no_mismatch_finding() {
    assert!(!mismatch(
        loads_text(&document("\"1.21.100\"", EMPTY_ENTRY)).diagnostics()
    ));
}

/// The `PayloadKeyMismatch` findings of `found`.
fn mismatches(found: &Diagnostics) -> usize {
    found
        .iter()
        .filter(|d| matches!(d.code.id(), "core/payload_key_mismatch"))
        .count()
}

#[test]
fn a_comment_between_a_foreign_key_and_its_value_does_not_hide_the_key() {
    for text in [
        format!("{{\"format_version\": \"1.21.100\", \"x\" /* a */ : {EMPTY_ENTRY}}}"),
        format!("{{\"format_version\": \"1.21.100\", \"x\": /* b */ {EMPTY_ENTRY}}}"),
        format!("{{\"format_version\": \"1.21.100\", \"x\" // a\n : // b: \"y\"\n {EMPTY_ENTRY}}}"),
        format!(
            "{{// \"z\":\n \"x\": {EMPTY_ENTRY}, /* \"w\": */ \"format_version\": \"1.21.100\"}}"
        ),
    ] {
        let loaded =
            parse_text(WORLD, &text).unwrap_or_else(|r| panic!("{text}: {:#?}", r.diagnostics));
        assert_eq!(loaded.settings.len(), 1, "{text}");
        assert_eq!(mismatches(loaded.diagnostics()), 1, "{text}");
        let warning = loaded
            .diagnostics()
            .iter()
            .find(|d| matches!(d.code.id(), "core/payload_key_mismatch"))
            .unwrap();
        let span = warning.location.span.unwrap();
        let start = usize::try_from(span.offset).unwrap();
        let end = start + usize::try_from(span.len).unwrap();
        assert_eq!(&text[start..end], "\"x\"", "{text}");
    }
}

#[test]
fn a_foreign_key_under_a_version_without_a_parser_is_the_version_finding_alone() {
    for (version, written) in [
        ("\"1.21.100-beta.1\"", "1.21.100-beta.1"),
        ("\"beta\"", "beta"),
        ("\"1.27.0\"", "1.27.0"),
        ("\"1.26.41\"", "1.26.41"),
        ("[1, 26, 41]", "1.26.41"),
        ("\"1.26.40-beta.1\"", "1.26.40-beta.1"),
    ] {
        let text = format!(r#"{{"format_version": {version}, "x": {EMPTY_ENTRY}}}"#);
        let found = refused_text(WORLD, &text);
        assert_eq!(mismatches(&found), 0, "{version}: {found:#?}");
        let errors: Vec<&C> = found
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .map(|d| &d.code)
            .collect();
        assert_eq!(errors.len(), 2, "{version}: {found:#?}");
        assert_eq!(
            errors[0],
            &codes::NO_PARSER_FOR_VERSION.with([written.to_owned()]),
            "{version}"
        );
        closes(&found, WORLD);
    }
}

#[test]
fn a_foreign_key_is_told_at_both_ends_of_the_versions_with_a_parser() {
    for version in ["1.21.100", "1.26.39", "1.26.40"] {
        let text = format!(r#"{{"format_version": "{version}", "x": {EMPTY_ENTRY}}}"#);
        let loaded = loads_text(&text);
        assert_eq!(mismatches(loaded.diagnostics()), 1, "{version}");
    }
}

#[test]
fn a_third_root_member_is_the_envelope_error() {
    let name = "third_root_member.json";
    fails_at(&refused(name), name, "", |c| {
        c.is(&codes::DOCUMENT_MEMBER_COUNT)
    });
}

/// The game reads the payload under a foreign key in silence; we add an information.
#[test]
fn a_foreign_payload_key_loads_with_an_information() {
    let loaded = loads("foreign_payload_key.json");
    assert_eq!(loaded.settings.len(), 1);
    assert_eq!(loaded.settings[0].pack_id, PACK);
    assert_eq!(
        names(loaded.diagnostics(), Severity::Info),
        ["core/payload_key_mismatch"]
    );
    assert_eq!(at(loaded.diagnostics(), "minecraft:settings").len(), 1);
}

#[test]
fn findings_under_a_foreign_payload_key_keep_their_file_offsets() {
    let text =
        r#"{"format_version": "1.21.100", "x": {"settings": [{"pack_id": 5, "values": {}}]}}"#;
    let found = refused_text(WORLD, text);
    let typed = found
        .iter()
        .find(|d| matches!(d.code.id(), "core/invalid_type"))
        .expect("the type error");
    let span = typed.location.span.expect("a span");
    let start = usize::try_from(span.offset).unwrap();
    assert_eq!(
        &text[start..start + usize::try_from(span.len).unwrap()],
        "5"
    );
}

#[test]
fn a_missing_payload_is_the_envelope_error_not_a_missing_field() {
    // A missing `minecraft:pack_settings` is also a missing required member; with one root
    // member the envelope check comes first.
    let found = refused_text(WORLD, r#"{"format_version": "1.21.100"}"#);
    fails_at(&found, WORLD, "", |c| c.is(&codes::DOCUMENT_MEMBER_COUNT));
}
