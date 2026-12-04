//! `format_version` handling of a spawn group: the version chain, the floor, the ceiling, what
//! is malformed or missing.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::version::{ENGINE_VERSION, FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{
    Family, RangeModel, Selection, VersionChain, check_chain, select,
};
use bedrock_addon_family_spawn_groups::{GroupFamily, GroupHistory};

use super::common::{closes_with, has_text, loads, names, rejected};

/// A group document of `version` (a JSON value) for `x:g` with one empty condition.
fn versioned(version: &str) -> String {
    format!(
        r#"{{"format_version": {version}, "minecraft:spawn_groups": {{"description": {{"identifier": "x:g"}}, "conditions": [{{}}]}}}}"#
    )
}

#[test]
fn a_format_version_below_1_8_0_is_refused() {
    let d = rejected(&versioned(r#""1.7.0""#));
    assert!(
        has_text(
            &d,
            |c| matches!(c.id(), "core/no_parser_for_version"),
            Severity::Error,
            "unsupported version: no parser available for version 1.7.0"
        ),
        "{d:#?}"
    );
    assert!(closes_with(&d, "Failed to load spawn groups"));
}

#[test]
fn a_format_version_above_the_engine_is_refused() {
    let d = rejected(&versioned(r#""99.0.0""#));
    assert_eq!(names(&d, Severity::Error)[0], "core/no_parser_for_version");
}

#[test]
fn a_group_without_a_format_version_is_refused() {
    let d = rejected(
        r#"{"minecraft:spawn_groups": {"description": {"identifier": "x:g"}, "conditions": [{}]}}"#,
    );
    assert!(
        has_text(
            &d,
            |c| matches!(c.id(), "core/no_valid_version"),
            Severity::Error,
            "no valid version passed by the caller or found in the input"
        ),
        "{d:#?}"
    );
    assert!(closes_with(&d, "Failed to load spawn groups"));
}

#[test]
fn a_malformed_format_version_is_refused() {
    for version in [r#""abc""#, "1.11", "true"] {
        let d = rejected(&versioned(version));
        assert!(
            has_text(
                &d,
                |c| matches!(c.id(), "core/malformed_format_version"),
                Severity::Error,
                "Malformed format version"
            ),
            "{version}: {d:#?}"
        );
    }
}

#[test]
fn a_format_version_written_as_an_array_reads_as_that_version() {
    let document = loads(&versioned("[1, 11, 0]"));
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    assert_eq!(document.format_version.to_string(), "1.11.0");
}

#[test]
fn the_engine_version_loads() {
    let engine = bedrock_addon_core::version::ENGINE_VERSION;
    assert!(
        loads(&versioned(&format!(r#""{engine}""#)))
            .diagnostics()
            .is_empty()
    );
}

/// The game routes on a `format_version` nested in the payload and then fails with "Spawn rules
/// format for x:g is invalid"; this crate reads the root member only and reports it missing.
#[test]
fn a_format_version_only_inside_the_payload_is_reported_missing() {
    let d = rejected(
        r#"{"minecraft:spawn_groups": { "format_version": "1.11.0", "description": { "identifier": "x:g" }, "conditions": [ {} ] }}"#,
    );
    assert_eq!(
        names(&d, Severity::Error)[0],
        "core/no_valid_version",
        "{d:#?}"
    );
    assert!(!d.iter().any(|f| f.code.to_string().contains("is invalid")));
}

fn engine() -> String {
    ENGINE_VERSION.to_string()
}

fn selects<F: Family>(version: &str) -> Selection {
    select::<F>(&FormatVersionInput::parse(version).expect("a version"))
}

#[test]
fn the_chain_is_one_struct_without_beta() {
    check_chain::<GroupFamily>().unwrap();
    assert_eq!(
        <GroupHistory as VersionChain<GroupFamily>>::VERSIONS,
        [FormatVersion::new(1, 8, 0)]
    );
    const { assert!(!<GroupHistory as VersionChain<GroupFamily>>::HAS_BETA) };
}

#[test]
fn spawn_groups_select_from_1_8_0_up_to_the_engine() {
    assert_eq!(GroupFamily::RANGE_MODEL, RangeModel::ClosedToEngine);
    assert_eq!(selects::<GroupFamily>("1.7.0"), Selection::BelowFloor);
    assert_eq!(selects::<GroupFamily>("1.11.0"), Selection::Struct(0));
    assert_eq!(selects::<GroupFamily>(&engine()), Selection::Struct(0));
}
