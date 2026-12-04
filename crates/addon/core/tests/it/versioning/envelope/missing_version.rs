//! A document without a `format_version`: parsed at the floor and told, silently, as a warning
//! with the family's text, or rejected, as the family says.

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Code, Severity};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::version::FormatVersion;

use crate::versioning::common::{codes, load_toy, load_with, the_only_error};
use crate::versioning::toy_variants::{Document, Quiet, Strict, StrictTexted, Texted, TextedInfo};

const WITHOUT_A_VERSION: &str = r#"{"minecraft:toy": {"description": {"identifier": "demo:x"}}}"#;

/// Without a text of the game the note is an information of the crate's own.
#[test]
fn a_missing_version_is_told_and_parses_at_the_floor() {
    let outcome = load_toy(WITHOUT_A_VERSION);
    assert!(outcome.value.is_some(), "{:?}", outcome.diagnostics);
    assert_eq!(
        codes(&outcome),
        [(
            Code::from(&core_codes::MISSING_FORMAT_VERSION),
            Severity::Info
        )]
    );
    assert_eq!(outcome.version.written, None);
    assert_eq!(outcome.version.effective, FormatVersion::new(1, 0, 0));
    assert_eq!(outcome.version.parsed_as, FormatVersion::new(1, 0, 0));
    assert!(outcome.version.upgraded);
}

/// No `"format_version"` anywhere in a `MinecraftDocumentInput`: the missing-version rule, as on
/// the root reading.
#[test]
fn a_document_input_without_any_format_version_takes_the_missing_version_rule() {
    let outcome = load_with::<Document>(WITHOUT_A_VERSION, &LoadContext::detached());
    assert!(outcome.value.is_some(), "{:?}", outcome.diagnostics);
    assert_eq!(outcome.version.written, None);
}

/// Without a version the root's members are not counted; one beside the payload
/// is read by nothing and held nowhere, and is told where it is.
#[test]
fn a_root_member_beside_the_payload_of_a_document_without_a_version_is_told() {
    let outcome =
        load_toy(r#"{"minecraft:toy": {"description": {"identifier": "demo:x"}}, "third": 3}"#);
    assert!(outcome.value.is_some(), "{:?}", outcome.diagnostics);
    let third = outcome
        .diagnostics
        .iter()
        .find(|d| d.location.json_path.to_string() == "third")
        .expect("a finding at the member");
    assert!(
        third.code.id() == "core/unrecognized_field",
        "{:?}",
        third.code
    );
    // The game says nothing here; the crate reports an information.
    assert_eq!(third.severity, Severity::Info);
}

#[test]
fn a_missing_version_is_silent_where_the_family_says_so() {
    let outcome = load_with::<Quiet>(WITHOUT_A_VERSION, &LoadContext::detached());
    assert!(outcome.value.is_some());
    assert!(outcome.diagnostics.is_empty(), "{:?}", outcome.diagnostics);
}

#[test]
fn a_missing_version_is_an_error_in_a_rejecting_family() {
    let code = the_only_error(&load_with::<Strict>(
        WITHOUT_A_VERSION,
        &LoadContext::detached(),
    ));
    assert_eq!(code, Code::from(&core_codes::NO_VALID_VERSION));
}

/// A family with a text of the game for the missing version is told it as a warning.
#[test]
fn a_missing_version_with_the_family_s_text_is_a_warning() {
    let outcome = load_with::<Texted>(WITHOUT_A_VERSION, &LoadContext::detached());
    assert!(outcome.value.is_some(), "{:?}", outcome.diagnostics);
    assert_eq!(
        codes(&outcome),
        [(
            Code::from(&core_codes::NO_FORMAT_VERSION_FIELD),
            Severity::Warning
        )]
    );
    assert_eq!(outcome.version.effective, FormatVersion::new(1, 0, 0));
}

/// The family's text at the severity the family names.
#[test]
fn a_missing_version_with_the_family_s_text_takes_its_severity() {
    let outcome = load_with::<TextedInfo>(WITHOUT_A_VERSION, &LoadContext::detached());
    assert!(outcome.value.is_some(), "{:?}", outcome.diagnostics);
    assert_eq!(
        codes(&outcome),
        [(
            Code::from(&core_codes::NO_FORMAT_VERSION_FIELD),
            Severity::Info
        )]
    );
}

#[test]
fn a_missing_version_is_rejected_with_the_family_s_text() {
    let code = the_only_error(&load_with::<StrictTexted>(
        WITHOUT_A_VERSION,
        &LoadContext::detached(),
    ));
    assert_eq!(code, Code::from(&core_codes::NO_FORMAT_VERSION_FIELD));
}
