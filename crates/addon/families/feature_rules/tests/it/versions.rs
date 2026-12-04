//! `format_version`: the envelope's forms of the version, the floor at 1.12.0 and the ceiling
//! at the engine, and the one struct that reads every version.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::molang::Molang;
use bedrock_addon_core::version::{ENGINE_VERSION, FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{RangeModel, Selection, select_versions};
use bedrock_addon_family_feature_rules::{CoordinateRange, PlacementPass, RandomDistribution};

use crate::common::*;

/// `_parseAndInsertUnsorted` passes a zeroed `SemVersion` as the caller's version to
/// `loadWithArea`: no key and no caller version is 0x8 "no valid
/// version passed by the caller or found in the input", the rule skipped.
#[test]
fn a_rule_without_a_format_version_has_no_valid_version() {
    let text = vanilla_input("without_distribution", "1.13.0")
        .replace(r#""format_version": "1.13.0","#, "");
    let d = rejects(&text);
    let found = with_code(&d, "core/no_valid_version");
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(found[0].severity, Severity::Error);
    assert!(has_text(
        &d,
        "no valid version passed by the caller or found in the input"
    ));
    // The member is absent: the finding is at the document root.
    assert_eq!(found[0].location.json_path.to_string(), "", "{d:#?}");
}

#[test]
fn a_malformed_format_version_skips_the_file() {
    for version in [r#""abc""#, "true", "{}", "[1, 21]"] {
        let text = vanilla_input("without_distribution", "X").replace(r#""X""#, version);
        let d = rejects(&text);
        assert_eq!(
            with_code(&d, "core/malformed_format_version").len(),
            1,
            "{version}: {d:#?}"
        );
    }
}

/// `MinecraftDocumentInput::initAsJson` reads a number as its text: `1.21` is
/// 1.21.0.
#[test]
fn a_number_format_version_is_read_as_its_text() {
    let text = vanilla_input("without_distribution", "X").replace(r#""X""#, "1.21");
    let document = loads(&text);
    assert_eq!(
        document.version().written,
        Some(FormatVersion::new(1, 21, 0))
    );
}

#[test]
fn a_format_version_of_three_integers_is_a_version() {
    let text = vanilla_input("without_distribution", "X").replace(r#""X""#, "[1, 21, 20]");
    let document = loads(&text);
    assert_eq!(
        document.version().written,
        Some(FormatVersion::new(1, 21, 20))
    );
}

#[test]
fn a_beta_format_version_is_unsupported() {
    let d = rejects(&vanilla_input("without_distribution", "beta"));
    let found: Vec<(&str, String)> = d
        .iter()
        .map(|f| (f.code.id(), f.location.json_path.to_string()))
        .collect();
    assert_eq!(
        found,
        [("core/no_parser_for_version", "format_version".to_owned())]
    );
}

#[test]
fn a_format_version_below_the_1_12_0_floor_has_no_parser() {
    let d = rejects(&vanilla_input("without_distribution", "1.11.0"));
    let found = with_code(&d, "core/no_parser_for_version");
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!(
        found[0].code.to_string(),
        "unsupported version: no parser available for version 1.11.0"
    );
}

#[test]
fn the_game_s_test_input_loads_at_the_1_12_0_floor_and_at_1_13_0() {
    for version in ["1.12.0", "1.13.0"] {
        let document = loads(&vanilla_input("custom_feature_rule_v1_13", version));
        assert!(
            above_info(document.diagnostics()).is_empty(),
            "{version}: {:#?}",
            document.diagnostics()
        );
        assert_eq!(document.conditions.pass(), Some(PlacementPass::Surface));
        let distribution = document.distribution.as_ref().unwrap();
        assert!(matches!(&distribution.iterations, Molang::Expr(s) if s.as_str() == "2"));
        let distributions: Vec<_> = [&distribution.x, &distribution.y, &distribution.z]
            .into_iter()
            .map(|c| match c {
                Some(CoordinateRange::Object(o)) => o.distribution,
                _ => panic!("an object"),
            })
            .collect();
        assert_eq!(
            distributions,
            [
                RandomDistribution::Uniform,
                RandomDistribution::Gaussian,
                RandomDistribution::Triangle
            ]
        );
    }
}

#[test]
fn a_rule_above_the_engine_has_no_parser() {
    let d = rejects(&vanilla_input("without_distribution", "1.27.0"));
    let found = with_code(&d, "core/no_parser_for_version");
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(
        found[0].code.to_string(),
        "unsupported version: no parser available for version 1.27.0"
    );
}

#[test]
fn the_one_struct_covers_1_12_0_to_the_engine() {
    let select = |version| {
        select_versions(
            &[FormatVersion::new(1, 12, 0)],
            FormatVersion::new(1, 12, 0),
            RangeModel::ClosedToEngine,
            None,
            &FormatVersionInput {
                version: Some(version),
                beta_literal: false,
                prerelease: false,
            },
        )
    };
    assert_eq!(select(FormatVersion::new(1, 12, 0)), Selection::Struct(0));
    assert_eq!(select(ENGINE_VERSION), Selection::Struct(0));
    assert_eq!(select(FormatVersion::new(1, 11, 0)), Selection::BelowFloor);
    assert_eq!(select(FormatVersion::new(1, 27, 0)), Selection::Unsupported);
}

#[test]
fn on_an_engine_of_1_26_20_a_1_26_30_rule_selects_no_parser() {
    let versions = [FormatVersion::new(1, 12, 0)];
    let at = |version| FormatVersionInput {
        version: Some(version),
        beta_literal: false,
        prerelease: false,
    };
    let engine = Some(FormatVersion::new(1, 26, 20));
    assert_eq!(
        select_versions(
            &versions,
            FormatVersion::new(1, 12, 0),
            RangeModel::ClosedToEngine,
            engine,
            &at(FormatVersion::new(1, 26, 30))
        ),
        Selection::Unsupported
    );
    assert_eq!(
        select_versions(
            &versions,
            FormatVersion::new(1, 12, 0),
            RangeModel::ClosedToEngine,
            engine,
            &at(FormatVersion::new(1, 26, 10))
        ),
        Selection::Struct(0)
    );
}

#[test]
fn the_retail_files_are_read_by_the_one_struct_at_their_version() {
    assert!(ENGINE_VERSION >= FormatVersion::new(1, 26, 30));
    for (path, version) in [
        (SULFUR, FormatVersion::new(1, 26, 10)),
        (DAPPLED, FormatVersion::new(1, 26, 30)),
    ] {
        let text = fixture(&format!("retail/{path}"));
        let document = load_at(path, &text, &LoadContext::detached())
            .unwrap_or_else(|r| panic!("{path}: {:#?}", r.diagnostics));
        assert_eq!(document.version().written, Some(version));
        assert_eq!(document.version().parsed_as, FormatVersion::new(1, 12, 0));
        assert!(!document.version().upgraded);
    }
}
