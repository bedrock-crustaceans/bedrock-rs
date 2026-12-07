//! The `format_version` of a server sound definitions document: the one slice there is, the
//! gates on the engine version.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::version::FormatVersion;

use super::common::*;

#[test]
fn a_version_outside_1_26_60_to_the_engine_has_no_parser() {
    for (version, shown) in [
        ("\"1.26.40\"", "1.26.40"),
        ("\"1.26.50\"", "1.26.50"),
        ("[1, 26, 50]", "1.26.50"),
        ("\"1.26.71\"", "1.26.71"),
        ("\"9999.9999.9999\"", "9999.9999.9999"),
    ] {
        let text = format!(
            r#"{{"format_version": {version}, "minecraft:server_sound_definitions": [{CLICK}]}}"#
        );
        one_error(
            &rejected(&text),
            "core/no_parser_for_version",
            &format!("unsupported version: no parser available for version {shown}"),
        );
    }
}

#[test]
fn a_prerelease_version_is_an_ordinary_unsupported_version() {
    let text = format!(
        r#"{{"format_version": "1.26.40-beta.1", "minecraft:server_sound_definitions": [{CLICK}]}}"#
    );
    let diagnostics = rejected(&text);
    assert!(
        diagnostics
            .iter()
            .any(|d| d.code.id() == "core/no_parser_for_version" && d.severity == Severity::Error),
        "{:#?}",
        lines(&diagnostics)
    );
}

#[test]
fn a_beta_document_has_no_parser_whatever_the_permission() {
    // The game registers the 1.26.60
    // slice and closes: no Beta slice, so selection finds no parser for the sentinel before
    // any permission is asked. The sentinel written out is the
    // same literal.
    for version in ["beta", "9999.9999.9999-beta"] {
        let text = format!(
            r#"{{"format_version": "{version}", "minecraft:server_sound_definitions": [{CLICK}]}}"#
        );
        for cx in [
            context(true, false),
            context(false, true),
            context(false, false),
        ] {
            let refused = parse_with(&text, &cx).unwrap_err();
            one_error(
                &refused.diagnostics,
                "core/no_parser_for_version",
                "unsupported version: no parser available for version beta",
            );
        }
    }
}

/// The game's error is "no valid version passed by the caller or found in the input"; this
/// crate does not fall back to a floor, there is none.
#[test]
fn a_missing_version_is_an_error() {
    let text = format!(r#"{{"minecraft:server_sound_definitions": [{CLICK}]}}"#);
    one_error(
        &rejected(&text),
        "core/no_valid_version",
        "no valid version passed by the caller or found in the input",
    );
}

#[test]
fn a_1_26_60_document_needs_no_beta_toggle() {
    // The 1.26.45 beta gate is gone: `parseDefinitionDocument` builds a
    // `BedrockLoadContext` with no permission policy, and the slice is stable.
    let text = file(CLICK);
    for (beta_apis, base_game) in [(false, false), (false, true), (true, false)] {
        let document = parse_with(&text, &context(beta_apis, base_game))
            .unwrap_or_else(|rejected| panic!("{:#?}", lines(&rejected.diagnostics)));
        assert!(document.diagnostics().is_empty());
    }
}

#[test]
fn below_the_slice_s_version_the_envelope_is_not_looked_at() {
    let text = format!(
        r#"{{"format_version": "1.26.40", "minecraft:server_sound_definitions": [{CLICK}], "sound_definitions": {{}}}}"#
    );
    one_error(&rejected(&text), "core/no_parser_for_version", "1.26.40");
}

const RANGE: &str = r#"{"sound_event_name": "demo:x", "broadcast_range": 32}"#;

/// This crate accepts the member from engine 1.26.50; retail 1.26.45 does not bind it.
#[test]
fn a_broadcast_range_is_read_by_a_current_engine() {
    assert_eq!(loads(&file(RANGE)).0[0].broadcast_range.unwrap(), 32.0);
}

#[test]
fn a_broadcast_range_is_unknown_to_an_engine_before_1_26_50() {
    let mut old = context(true, false);
    old.engine_version = FormatVersion::new(1, 26, 45);
    let refused = parse_with(&file(RANGE), &old).unwrap_err();
    one_error(
        &refused.diagnostics,
        "core/unrecognized_field",
        "broadcast_range",
    );
}

#[test]
fn a_broadcast_range_is_read_by_engine_1_26_50_itself() {
    let mut old = context(true, false);
    old.engine_version = FormatVersion::new(1, 26, 50);
    assert!(parse_with(&file(RANGE), &old).is_ok());
}

#[test]
fn a_file_without_a_broadcast_range_is_fine_for_an_older_engine() {
    let mut old = context(true, false);
    old.engine_version = FormatVersion::new(1, 26, 45);
    assert!(parse_with(&file(CLICK), &old).is_ok());
}

/// The code and path of everything a refused `text` is told.
#[track_caller]
fn told(text: &str) -> Vec<(String, String)> {
    rejected(text)
        .iter()
        .map(|finding| {
            let at = finding.location.json_path.to_string();
            (finding.code.id().to_owned(), at)
        })
        .collect()
}

fn only(code: &str, at: &str) -> [(String, String); 1] {
    [(code.to_owned(), at.to_owned())]
}

// The game picks the version out of the raw text before it parses anything, and keeps a text it
// has no version for unparsed: `{` is the text of its own test of a music pack's server file.
#[test]
fn a_text_with_no_format_version_in_it_has_no_valid_version() {
    for text in ["", "{", "x", "[]", "\"x\"", "null", "{}"] {
        assert_eq!(told(text), only("core/no_valid_version", ""), "{text:?}");
    }
}

#[test]
fn a_format_version_value_that_nothing_ends_is_malformed() {
    for text in [
        r#"{"format_version":"1.26.60""#,
        r#"{"format_version":[1, 26, 60"#,
        r#"{"format_version""#,
    ] {
        assert_eq!(
            told(text),
            only("core/malformed_format_version", "format_version"),
            "{text}"
        );
    }
}

#[test]
fn a_text_below_the_slice_s_version_is_not_parsed() {
    for text in [
        r#"{"format_version":"1.20.0", "minecraft:server_sound_definitions": ["#,
        // The first `format_version` written is the version, also of a member written twice.
        r#"{"format_version":"1.20.0","format_version":"1.26.60","minecraft:server_sound_definitions":[]}"#,
    ] {
        assert_eq!(
            told(text),
            only("core/no_parser_for_version", "format_version"),
            "{text}"
        );
    }
}

#[test]
fn a_broken_text_of_the_slice_s_version_is_told_it_does_not_parse() {
    for text in [
        r#"{"format_version":"1.26.60","#,
        r#"{"format_version":"1.26.60","minecraft:server_sound_definitions":[,]}"#,
        r#"{"format_version":"1.26.60","minecraft:server_sound_definitions":[]} x"#,
    ] {
        assert_eq!(told(text), only("core/document_json", ""), "{text}");
    }
}
