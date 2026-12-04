//! The `format_version` of a document: what it parses as, the floor and the ceiling, the
//! chains' plans.

use bedrock_addon_core::version::{ENGINE_VERSION, FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{
    EnvelopeCheck, Family, MissingVersion, RangeModel, Selection, VersionChain, check_chain, select,
};
use bedrock_addon_family_aim_assist::history::{
    CategoriesFamily, CategoriesHistory, PresetFamily, PresetHistory,
};

use crate::common::*;

const NO_VERSION: &str = "no valid version passed by the caller or found in the input";

fn selects<F: Family>(version: &str) -> Selection {
    select::<F>(&FormatVersionInput::parse(version).expect("a version"))
}

/// The finding of a document whose version has no parser.
fn no_parser(version: &str) -> [(&'static str, String, String); 1] {
    [finding(
        "core/no_parser_for_version",
        "format_version",
        &format!("unsupported version: no parser available for version {version}"),
    )]
}

#[test]
fn a_format_version_below_1_21_50_is_refused() {
    for version in ["1.21.40", "1.0.0"] {
        let d = rejects(preset(&preset_json(version, r#""identifier": "test:p""#)));
        assert_eq!(errors(&d), no_parser(version), "{version}");
        let d = rejects(categories(&categories_json(version, "")));
        assert_eq!(errors(&d), no_parser(version), "{version}");
    }
}

#[test]
fn a_format_version_of_1_21_50_loads() {
    loads(preset(&preset_json("1.21.50", r#""identifier": "test:p""#)));
    loads(categories(&categories_json("1.21.50", "")));
}

#[test]
fn a_format_version_above_the_engine_is_refused() {
    let above = format!(
        "{}.{}.{}",
        ENGINE_VERSION.major,
        ENGINE_VERSION.minor,
        ENGINE_VERSION.patch + 10
    );
    let d = rejects(preset(&preset_json(&above, r#""identifier": "test:p""#)));
    assert_eq!(errors(&d), no_parser(&above));
    let d = rejects(categories(&categories_json(&above, "")));
    assert_eq!(errors(&d), no_parser(&above));
}

#[test]
fn the_engine_version_itself_loads() {
    loads(preset(&preset_json(
        &ENGINE_VERSION.to_string(),
        r#""identifier": "test:p""#,
    )));
    loads(categories(&categories_json(
        &ENGINE_VERSION.to_string(),
        "",
    )));
}

#[test]
fn exclusion_settings_is_unknown_to_a_preset_below_1_21_120() {
    let d = rejects(preset(&preset_json(
        "1.21.110",
        r#""identifier": "test:p", "exclusion_settings": {}"#,
    )));
    assert_eq!(
        errors(&d),
        [finding(
            "core/unrecognized_field_worded",
            &at_preset("exclusion_settings"),
            NOT_IN_SCHEMA
        )]
    );
}

#[test]
fn exclusion_list_is_unknown_to_a_preset_of_1_21_120() {
    let d = rejects(preset(&preset_json(
        "1.21.120",
        r#""identifier": "test:p", "exclusion_list": []"#,
    )));
    assert_eq!(
        errors(&d),
        [finding(
            "core/unrecognized_field_worded",
            &at_preset("exclusion_list"),
            NOT_IN_SCHEMA
        )]
    );
}

#[test]
fn a_missing_format_version_is_refused() {
    let d = rejects(preset(
        r#"{"minecraft:aim_assist_preset": {"identifier": "test:p"}}"#,
    ));
    assert_eq!(
        errors(&d),
        [finding("core/no_valid_version", "", NO_VERSION)]
    );
    let d = rejects(categories(
        r#"{"minecraft:aim_assist_categories": {"categories": []}}"#,
    ));
    assert_eq!(
        errors(&d),
        [finding("core/no_valid_version", "", NO_VERSION)]
    );
}

#[test]
fn a_malformed_format_version_is_refused() {
    let malformed = [finding(
        "core/malformed_format_version",
        "format_version",
        "Malformed format version",
    )];
    for version in [r#""abc""#, "true", "null", "{}", "[1, 21]"] {
        let d = rejects(preset(&format!(
            r#"{{"format_version": {version}, "minecraft:aim_assist_preset": {{"identifier": "test:p"}}}}"#
        )));
        assert_eq!(errors(&d), malformed, "{version}");
        let d = rejects(categories(&format!(
            r#"{{"format_version": {version}, "minecraft:aim_assist_categories": {{"categories": []}}}}"#
        )));
        assert_eq!(errors(&d), malformed, "{version}");
    }
}

#[test]
fn three_integers_as_the_format_version_route_then_fail_the_string_bind() {
    let d = rejects(preset(
        r#"{"format_version": [1, 21, 120], "minecraft:aim_assist_preset": {"identifier": "test:p"}}"#,
    ));
    let found = errors(&d);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        (found[0].0, found[0].1.as_str()),
        ("core/invalid_type", "format_version")
    );
}

#[test]
fn a_number_as_the_format_version_is_read_as_its_text_then_fails_the_string_bind() {
    let d = rejects(preset(
        r#"{"format_version": 1.22, "minecraft:aim_assist_preset": {"identifier": "test:p"}}"#,
    ));
    let found = errors(&d);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        (found[0].0, found[0].1.as_str()),
        ("core/invalid_type", "format_version")
    );
    let d = rejects(categories(
        r#"{"format_version": 1.22, "minecraft:aim_assist_categories": {"categories": []}}"#,
    ));
    let found = errors(&d);
    assert_eq!(
        (found[0].0, found[0].1.as_str()),
        ("core/invalid_type", "format_version")
    );
}

#[test]
fn a_number_below_the_floor_as_the_format_version_has_no_parser() {
    let d = rejects(categories(
        r#"{"format_version": 1.20, "minecraft:aim_assist_categories": {"categories": []}}"#,
    ));
    assert_eq!(errors(&d)[0].0, "core/no_parser_for_version");
}

#[test]
fn the_preset_chain_is_1_21_50_then_1_21_120() {
    assert_eq!(
        <PresetHistory as VersionChain<PresetFamily>>::VERSIONS,
        [
            FormatVersion::new(1, 21, 50),
            FormatVersion::new(1, 21, 120)
        ]
    );
}

#[test]
fn the_categories_chain_is_1_21_50_alone() {
    assert_eq!(
        <CategoriesHistory as VersionChain<CategoriesFamily>>::VERSIONS,
        [FormatVersion::new(1, 21, 50)]
    );
}

#[test]
fn both_chains_pass_the_chain_check() {
    check_chain::<PresetFamily>().expect("presets");
    check_chain::<CategoriesFamily>().expect("categories");
}

#[test]
fn each_family_reads_its_own_payload_key() {
    assert_eq!(PresetFamily::PAYLOAD_KEY, "minecraft:aim_assist_preset");
    assert_eq!(
        CategoriesFamily::PAYLOAD_KEY,
        "minecraft:aim_assist_categories"
    );
}

#[test]
fn the_loader_walks_the_categories_and_presets_folders() {
    assert_eq!(
        bedrock_addon_family_aim_assist::LOADER.walk.directories,
        ["aim_assist/categories", "aim_assist/presets"]
    );
}

#[test]
fn both_families_share_the_floor_the_range_model_and_the_envelope() {
    for (floor, model, envelope, missing) in [
        (
            PresetFamily::FLOOR,
            PresetFamily::RANGE_MODEL,
            PresetFamily::ENVELOPE.check,
            PresetFamily::ENVELOPE.missing,
        ),
        (
            CategoriesFamily::FLOOR,
            CategoriesFamily::RANGE_MODEL,
            CategoriesFamily::ENVELOPE.check,
            CategoriesFamily::ENVELOPE.missing,
        ),
    ] {
        assert_eq!(floor, FormatVersion::new(1, 21, 50));
        assert_eq!(model, RangeModel::ClosedToEngine);
        assert_eq!(envelope, EnvelopeCheck::Never);
        assert!(matches!(missing, MissingVersion::Reject { .. }));
    }
}

#[test]
fn the_preset_chain_has_no_beta() {
    const HAS_BETA: bool = <PresetHistory as VersionChain<PresetFamily>>::HAS_BETA;
    let has_beta = HAS_BETA;
    assert!(!has_beta, "Beta = Infallible");
}

#[test]
fn each_version_selects_the_preset_struct_whose_range_holds_it() {
    assert_eq!(selects::<PresetFamily>("1.21.40"), Selection::BelowFloor);
    assert_eq!(selects::<PresetFamily>("1.21.50"), Selection::Struct(0));
    assert_eq!(selects::<PresetFamily>("1.21.110"), Selection::Struct(0));
    assert_eq!(selects::<PresetFamily>("1.21.120"), Selection::Struct(1));
    assert_eq!(
        selects::<PresetFamily>(&ENGINE_VERSION.to_string()),
        Selection::Struct(1)
    );
    assert_eq!(selects::<PresetFamily>("1.26.61"), Selection::Unsupported);
}

#[test]
fn each_version_selects_the_categories_struct_whose_range_holds_it() {
    assert_eq!(
        selects::<CategoriesFamily>("1.21.40"),
        Selection::BelowFloor
    );
    assert_eq!(selects::<CategoriesFamily>("1.21.50"), Selection::Struct(0));
    assert_eq!(
        selects::<CategoriesFamily>("1.21.120"),
        Selection::Struct(0)
    );
    assert_eq!(
        selects::<CategoriesFamily>(&ENGINE_VERSION.to_string()),
        Selection::Struct(0)
    );
    assert_eq!(
        selects::<CategoriesFamily>("1.26.61"),
        Selection::Unsupported
    );
}
