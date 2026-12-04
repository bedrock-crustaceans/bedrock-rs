//! The version range [1.20.60, 1.21.80]: a version below the floor or that is none is "Missing
//! object"; above the ceiling there is no parser, then "Failed to parse".

use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{Family, RangeModel, VersionChain};
use bedrock_addon_family_block_culling::history::{CullingFamily, CullingHistory, v1_20_60};
use bedrock_addon_family_block_culling::{CullingRules, Facing, GeometryPart};

use crate::common::{
    base_game, document, error, errors, failed_to_parse, loads, missing_object, rejects, rejects_in,
};

const PAYLOAD: &str = r#"{"description": {"identifier": "a:b"}, "rules": []}"#;

/// "no parser available" for `version`.
fn no_parser(version: &str) -> (&'static str, String, String) {
    error(
        "core/no_parser_for_version",
        &format!("unsupported version: no parser available for version {version}"),
        "format_version",
    )
}

#[test]
fn the_chain_is_two_structs_closed_at_the_newest() {
    assert_eq!(
        <CullingHistory as VersionChain<CullingFamily>>::VERSIONS,
        [FormatVersion::new(1, 20, 60), FormatVersion::new(1, 21, 80)]
    );
    assert_eq!(CullingFamily::FLOOR, FormatVersion::new(1, 20, 60));
    assert_eq!(CullingFamily::RANGE_MODEL, RangeModel::ClosedToLatest);
    assert_eq!(CullingFamily::PAYLOAD_KEY, "minecraft:block_culling_rules");
    assert_eq!(CullingRules::FORMAT_VERSION, FormatVersion::new(1, 21, 80));
    bedrock_addon_core::versioning::check_chain::<CullingFamily>().expect("a contiguous chain");
}

#[test]
fn the_loader_walks_the_block_culling_folder() {
    assert_eq!(
        bedrock_addon_family_block_culling::LOADER.walk.directories,
        ["block_culling"]
    );
}

#[test]
fn the_1_20_60_struct_is_what_the_file_holds_before_the_step() {
    use bedrock_addon_core::diagnostic::Diagnostics;
    use bedrock_addon_core::load::LoadContext;
    use bedrock_addon_json::JsonSlice;
    let payload = r#"{"description": {"identifier": "a:b"}, "rules": [{"geometry_part": {"bone": "x"}, "direction": "up"}]}"#;
    let mut d = Diagnostics::default();
    let parsed = <CullingHistory as VersionChain<CullingFamily>>::parse(
        JsonSlice::new(payload),
        FormatVersion::new(1, 21, 79),
        &LoadContext::detached(),
        &mut d,
    );
    assert!(d.is_empty(), "{d:#?}");
    let Some(CullingHistory::V1_20_60(document)) = parsed else {
        panic!("1.21.79 is the 1.20.60 struct's: {parsed:#?}");
    };
    assert_eq!(
        document.rules,
        [v1_20_60::Rule {
            geometry_part: GeometryPart::whole_bone("x"),
            direction: Facing::Up,
        }]
    );
    let parsed = <CullingHistory as VersionChain<CullingFamily>>::parse(
        JsonSlice::new(payload),
        FormatVersion::new(1, 21, 80),
        &LoadContext::detached(),
        &mut d,
    );
    assert!(
        matches!(parsed, Some(CullingHistory::V1_21_80(_))),
        "{parsed:#?}"
    );
}

#[test]
fn the_floor_itself_loads_through_the_1_20_60_struct() {
    let document_ = loads(&document("1.20.60", "a:b", &[]));
    assert_eq!(document_.version().parsed_as, FormatVersion::new(1, 20, 60));
    assert!(document_.version().upgraded);
    // The newest version loads without a step; one patch below it is still the old struct.
    let newest = loads(&document("1.21.80", "a:b", &[]));
    assert_eq!(newest.version().parsed_as, FormatVersion::new(1, 21, 80));
    assert!(!newest.version().upgraded);
    let below = loads(&document("1.21.79", "a:b", &[]));
    assert_eq!(below.version().parsed_as, FormatVersion::new(1, 20, 60));
    assert_eq!(below.source_format_version, FormatVersion::new(1, 21, 79));
}

#[test]
fn the_1_21_80_members_are_unknown_one_patch_below_and_known_at_1_21_80() {
    let rule = r#"{"condition": "same_block", "cull_against_full_and_opaque": true, "geometry_part": {"bone": "b"}, "direction": "up"}"#;
    let below = crate::common::document("1.21.79", "a:b", &[rule]);
    let found = errors(&rejects(&below));
    let codes: Vec<&str> = found.iter().map(|f| f.0).collect();
    assert_eq!(
        codes,
        [
            "core/unrecognized_field_worded",
            "core/unrecognized_field_worded",
            "block_culling/failed_to_parse"
        ]
    );
    loads(&crate::common::document("1.21.80", "a:b", &[rule]));
}

#[test]
fn a_missing_format_version_is_not_floored() {
    let json = format!(r#"{{"minecraft:block_culling_rules": {PAYLOAD}}}"#);
    assert_eq!(
        errors(&rejects(&json)),
        [missing_object(
            "block_culling/missing_object_missing_format_version",
            ""
        )]
    );
    // In a base-game pack too.
    assert_eq!(
        errors(&rejects_in(&json, &base_game())),
        [missing_object(
            "block_culling/missing_object_missing_format_version",
            ""
        )]
    );
}

#[test]
fn a_version_below_the_floor_is_missing_object_only() {
    for version in ["1.20.50", "1.20.59", "1.19.0", "0.0.0", "1.2.3"] {
        assert_eq!(
            errors(&rejects(&document(version, "a:b", &[]))),
            [missing_object(
                "block_culling/missing_object_unsupported_version",
                "format_version"
            )],
            "{version}"
        );
    }
}

#[test]
fn below_the_floor_the_envelope_is_not_looked_at() {
    // A third member changes nothing.
    let json = format!(
        r#"{{"format_version": "1.20.50", "minecraft:block_culling_rules": {PAYLOAD}, "extra": 1}}"#
    );
    assert_eq!(
        errors(&rejects(&json)),
        [missing_object(
            "block_culling/missing_object_unsupported_version",
            "format_version"
        )]
    );
}

#[test]
fn a_pre_release_of_the_floor_is_below_it() {
    assert_eq!(
        errors(&rejects(&document("1.20.60-beta.1", "a:b", &[]))),
        [missing_object(
            "block_culling/missing_object_unsupported_version",
            "format_version"
        )]
    );
}

#[test]
fn a_version_above_the_ceiling_has_no_parser() {
    for version in ["1.21.90", "1.21.81", "2.0.0"] {
        assert_eq!(
            errors(&rejects(&document(version, "a:b", &[]))),
            [no_parser(version), failed_to_parse()],
            "{version}"
        );
    }
}

/// The text prints the version as the game parsed it (`SemVersion::asString`): missing
/// numbers are 0 and build metadata is dropped; a pre-release and the beta literal stay as
/// written.
#[test]
fn the_no_parser_text_prints_the_version_as_parsed() {
    for (written, printed) in [
        ("1.26", "1.26.0"),
        ("2", "2.0.0"),
        ("1.21.90+abc", "1.21.90"),
    ] {
        assert_eq!(
            errors(&rejects(&document(written, "a:b", &[]))),
            [no_parser(printed), failed_to_parse()],
            "{written}"
        );
    }
}

#[test]
fn the_engine_s_own_version_is_above_the_ceiling() {
    for version in ["1.26.20", "1.26.50"] {
        assert_eq!(
            errors(&rejects(&document(version, "a:b", &[]))),
            [no_parser(version), failed_to_parse()],
            "{version}"
        );
    }
}

#[test]
fn a_pre_release_of_1_21_80_is_not_loaded() {
    // The folder has the 1.20.60 struct parse it and refuse `condition` as unknown; the chain
    //  has no parser for it.
    // Either way the file is skipped.
    let json = document(
        "1.21.80-beta.1",
        "a:b",
        &[r#"{"condition": "same_block", "geometry_part": {"bone": "b"}, "direction": "up"}"#],
    );
    assert_eq!(
        errors(&rejects(&json)),
        [no_parser("1.21.80-beta.1"), failed_to_parse()]
    );
}

#[test]
fn the_beta_literal_has_no_parser() {
    assert_eq!(
        errors(&rejects(&document("beta", "a:b", &[]))),
        [no_parser("beta"), failed_to_parse()]
    );
    // Not a matter of the pack's trust: a base-game pack has no beta parser either.
    assert_eq!(
        errors(&rejects_in(&document("beta", "a:b", &[]), &base_game())),
        [no_parser("beta"), failed_to_parse()]
    );
}

#[test]
fn a_version_that_is_not_one_is_missing_object() {
    for version in [
        r#""abc""#,
        "5",
        "true",
        "null",
        r#""1.21.x""#,
        "[1, 21]",
        "{}",
    ] {
        let json = format!(
            r#"{{"format_version": {version}, "minecraft:block_culling_rules": {PAYLOAD}}}"#
        );
        assert_eq!(
            errors(&rejects(&json)),
            [missing_object(
                "block_culling/missing_object_malformed_format_version",
                "format_version"
            )],
            "{version}"
        );
    }
}
