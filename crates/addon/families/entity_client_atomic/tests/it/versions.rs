//! `format_version` of an atomic client entity: the beta struct is the only one, a stable or a
//! malformed version has no parser, and the root must hold the version and the payload alone.

use bedrock_addon_core::diagnostic::{Kind, Severity};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::BETA_VERSION;
use bedrock_addon_test_support::none_of_kind;

use crate::common::*;

/// No stable struct: a stable version of any height has no parser, and the document that
/// loads is the beta one, not upgraded.
#[test]
fn the_chain_is_the_beta_struct_alone() {
    let text = wisp("", "").replace("\"beta\"", "\"9999.0.0\"");
    let d = rejected(atomic(&text, &cx()));
    expect(
        &d,
        "core/no_parser_for_version",
        Severity::Error,
        &format!("{NO_PARSER}9999.0.0"),
    );
    let document = loaded(atomic(&wisp("", ""), &cx()));
    assert!(document.version().beta);
    assert_eq!(document.version().parsed_as, BETA_VERSION);
    assert!(!document.version().upgraded);
    assert_eq!(document.version().effective, BETA_VERSION);
    assert_ne!(document.version().effective, FormatVersion::new(0, 0, 0));
}

/// Any pack, the Beta APIs toggle off: vanilla hard-codes the permission.
#[test]
fn a_beta_document_loads_in_any_pack_without_the_beta_apis_toggle() {
    let cx: LoadContext = cx();
    assert!(!cx.beta_apis && !cx.is_base_game_pack);
    let document = loaded(atomic(&wisp("", ""), &cx));
    none_of_kind(document.diagnostics(), Kind::Toggle);
}

#[test]
fn a_stable_format_version_has_no_parser() {
    for version in ["1.26.45", "1.26.50", "1.0.0"] {
        let text = wisp("", "").replace("\"beta\"", &format!("\"{version}\""));
        let d = rejected(atomic(&text, &cx()));
        expect(
            &d,
            "core/no_parser_for_version",
            Severity::Error,
            &format!("{NO_PARSER}{version}"),
        );
    }
}

#[test]
fn a_prerelease_format_version_has_no_parser_and_no_prerelease_note() {
    let text = wisp("", "").replace("\"beta\"", "\"1.26.40-beta.1\"");
    let d = rejected(atomic(&text, &cx()));
    expect(
        &d,
        "core/no_parser_for_version",
        Severity::Error,
        &format!("{NO_PARSER}1.26.40-beta.1"),
    );
    none(&d, "core/prerelease_format_version");
}

/// The text of the two-member rule.
const TWO_MEMBERS: &str =
    "A Minecraft Document must have exactly two members: \"format_version\" and a payload member";

/// A root that holds only the payload fails the two-member rule first.
#[test]
fn a_root_of_the_payload_alone_fails_the_two_member_rule() {
    let text =
        r#"{"minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"}}}"#;
    let d = rejected(atomic(text, &cx()));
    expect(
        &d,
        "core/document_member_count",
        Severity::Error,
        TWO_MEMBERS,
    );
    none_of_kind(&d, Kind::FormatVersion);
}

/// Two members, neither of them the version: the game's loader's text.
#[test]
fn a_root_of_two_members_without_the_version_has_no_valid_version() {
    let text = r#"{"other": 1, "minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"}}}"#;
    let d = rejected(atomic(text, &cx()));
    expect(
        &d,
        "core/no_valid_version",
        Severity::Error,
        "no valid version passed by the caller or found in the input",
    );
}

/// Three members with the version: the two-member rule again.
#[test]
fn a_root_of_three_members_fails_the_two_member_rule() {
    let text = wisp("", "").replacen('{', r#"{"other": 1, "#, 1);
    let d = rejected(atomic(&text, &cx()));
    expect(
        &d,
        "core/document_member_count",
        Severity::Error,
        TWO_MEMBERS,
    );
}

/// The game's document input reads a number as its text: `1.26` is the version 1.26.0, which
/// has no parser.
#[test]
fn a_number_format_version_is_read_as_its_text_and_has_no_parser() {
    let text = wisp("", "").replace("\"beta\"", "1.26");
    let d = rejected(atomic(&text, &cx()));
    let codes: Vec<&str> = d.iter().map(|f| f.code.id()).collect();
    assert_eq!(codes, ["core/no_parser_for_version"]);
    expect_prefix(&d, "core/no_parser_for_version", Severity::Error, NO_PARSER);
}

#[test]
fn a_format_version_that_is_no_version_is_malformed() {
    for version in ["true", "{}", "\"soon\""] {
        let text = wisp("", "").replace("\"beta\"", version);
        let d = rejected(atomic(&text, &cx()));
        expect(
            &d,
            "core/malformed_format_version",
            Severity::Error,
            "Malformed format version",
        );
        expect(
            &d,
            "core/no_valid_version",
            Severity::Error,
            "no valid version passed by the caller or found in the input",
        );
        let texts: Vec<&str> = d.iter().map(|f| f.code.id()).collect();
        assert_eq!(
            texts,
            ["core/malformed_format_version", "core/no_valid_version"]
        );
    }
}

/// Vanilla compares the version with its sentinel 9999.9999.9999-beta, so the spelled-out
/// sentinel loads as the literal does.
#[test]
fn the_beta_sentinel_spelled_out_is_the_literal() {
    let text = wisp("", "").replace("\"beta\"", "\"9999.9999.9999-beta\"");
    let document = loaded(atomic(&text, &cx()));
    assert!(document.version().beta);
}
