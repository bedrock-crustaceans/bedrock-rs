//! `format_version`: the floor and the ceiling, the forms of the version the envelope reads,
//! the chain's versions and the struct a version is read by.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::JsonDocument;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::VersionChain;
use bedrock_addon_family_dimension::Dimension;
use bedrock_addon_family_dimension::history::DimensionHistory;

use crate::common::*;

#[test]
fn a_format_version_below_1_18_0_has_no_parser() {
    let d = rejects(&dimension(
        "1.17.40",
        "minecraft:overworld",
        &bounds(-64, 320),
    ));
    let found = with_code(&d, "core/no_parser_for_version");
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(
        found[0].code.to_string(),
        "unsupported version: no parser available for version 1.17.40"
    );
}

#[test]
fn a_format_version_above_the_engine_has_no_parser() {
    let d = rejects(&dimension("1.27.50", "minecraft:nether", VOID));
    let found = with_code(&d, "core/no_parser_for_version");
    assert_eq!(found.len(), 1);
    assert_eq!(
        found[0].code.to_string(),
        "unsupported version: no parser available for version 1.27.50"
    );
}

#[test]
fn an_empty_object_has_no_valid_version() {
    // No `format_version`: the version check rejects it before any struct reads it.
    let d = rejects("{}");
    assert_eq!(with_code(&d, "core/no_valid_version").len(), 1, "{d:#?}");
}

#[test]
fn a_document_without_a_format_version_has_no_valid_version() {
    // The loader passes a zeroed version as the caller's version:
    // no key and no caller version is 0x8 "no valid version passed by
    // the caller or found in the input", rejected.
    let text = dimension("X", "minecraft:nether", VOID).replace(r#""format_version": "X", "#, "");
    let d = rejects(&text);
    let found = with_code(&d, "core/no_valid_version");
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!(
        found[0].code.to_string(),
        "no valid version passed by the caller or found in the input"
    );
}

#[test]
fn a_format_version_that_is_no_version_text_is_malformed() {
    for version in [r#""abc""#, "true"] {
        let text = dimension("X", "minecraft:nether", VOID).replace(r#""X""#, version);
        let d = rejects(&text);
        assert_eq!(
            with_code(&d, "core/malformed_format_version").len(),
            1,
            "{version}"
        );
    }
}

#[test]
fn a_format_version_array_is_read_as_its_three_numbers() {
    let text = dimension("X", "minecraft:nether", VOID).replace(r#""X""#, "[1, 21, 60]");
    assert_eq!(
        loads(&text).version().written,
        Some(FormatVersion::new(1, 21, 60))
    );
}

#[test]
fn a_number_format_version_is_read_as_its_text() {
    // `initAsJson`: a number is read as its text.
    let text = dimension("X", "minecraft:nether", VOID).replace(r#""X""#, "1.21");
    let document = loads(&text);
    assert_eq!(
        document.version().written,
        Some(FormatVersion::new(1, 21, 0))
    );
}

/// No dimension struct binds `format_version`, so the game's cereal slice presumably reports
/// it as an unrecognised member; we read it as the envelope and say nothing.
#[test]
fn the_format_version_member_is_not_an_unknown_member() {
    let document = loads(&dimension("1.21.60", "minecraft:nether", VOID));
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
}

#[test]
fn the_chain_is_1_18_0_then_1_26_50() {
    let versions = <DimensionHistory as VersionChain<_>>::VERSIONS;
    assert_eq!(
        versions,
        [FormatVersion::new(1, 18, 0), FormatVersion::new(1, 26, 50)]
    );
}

#[test]
fn a_1_21_60_document_is_read_as_written_by_the_1_18_0_struct() {
    let text = dimension("1.21.60", "minecraft:overworld", &bounds(-64, 320));
    let written = Dimension::parse_as_written(
        &PackPath::from_static("dimensions/overworld.json"),
        text.as_bytes(),
        &LoadContext::detached(),
    )
    .unwrap();
    assert_eq!(written.parsed_version(), FormatVersion::new(1, 18, 0));
}
