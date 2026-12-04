//! The document as a whole: what it reads, the members it does not know, `null` members and
//! members of the wrong type.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_dimension::GeneratorType;

use crate::common::*;

#[test]
fn the_game_s_1_18_0_overworld_reads_its_identifier_height_and_generator() {
    let document = loads(&fixture("overworld_1_18_0.json"));
    assert!(
        above_info(document.diagnostics()).is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    assert_eq!(
        document.description.identifier.as_str(),
        "minecraft:overworld"
    );
    let height = document.components.dimension_height.as_ref().unwrap();
    assert_eq!((height.min_y, height.height_range), (-64, 384));
    assert_eq!(
        document.components.generation.generator(),
        Some(GeneratorType::Void)
    );
}

#[test]
fn a_string_bound_is_a_type_error_at_1_20_0_and_1_21_60() {
    // There is no lenient mode below 1.21.60.
    for version in ["1.20.0", "1.21.60"] {
        let text = dimension(version, "minecraft:overworld", &bounds(-64, 320))
            .replace(r#""min": -64"#, r#""min": "-64""#);
        let d = rejects(&text);
        assert_eq!(
            with_code(&d, "core/invalid_type").len(),
            1,
            "{version}: {d:#?}"
        );
    }
}

#[test]
fn an_unknown_member_of_the_bounds_is_a_warning_from_1_21_60_and_an_info_below() {
    for version in ["1.20.0", "1.21.60"] {
        let text = dimension(version, "minecraft:overworld", &bounds(-64, 320))
            .replace(r#""max": 320"#, r#""max": 320, "foo": 1"#);
        let document = loads(&text);
        let found = with_code(document.diagnostics(), "core/unrecognized_field");
        assert_eq!(found.len(), 1, "{version}");
        // Level 2 from the cereal slice (1.21.60), silent below it.
        let expected = if version == "1.21.60" {
            Severity::Warning
        } else {
            Severity::Info
        };
        assert_eq!(found[0].severity, expected, "{version}");
        assert_eq!(
            found[0].location.json_path.to_string(),
            "minecraft:dimension/components/minecraft:dimension_bounds/foo"
        );
    }
}

/// The game is silent about an unknown member below 1.21.60; we tell it, as an info.
#[test]
fn an_unknown_member_of_the_description_below_1_21_60_is_an_info() {
    let text = dimension("1.18.0", "minecraft:nether", VOID).replace(
        r#""identifier": "minecraft:nether""#,
        r#""identifier": "minecraft:nether", "foo": 1"#,
    );
    let document = loads(&text);
    let found = with_code(document.diagnostics(), "core/unrecognized_field");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].severity, Severity::Info);
}

#[test]
fn an_unknown_root_member_is_reported_and_kept() {
    let text = dimension("1.21.60", "minecraft:nether", VOID).replacen('{', r#"{"extra": 1, "#, 1);
    let document = loads(&text);
    let found = with_code(document.diagnostics(), "core/unrecognized_field");
    assert_eq!(found.len(), 1, "{:#?}", document.diagnostics());
    assert_eq!(found[0].location.json_path.to_string(), "extra");
    assert!(
        document
            .unknown()
            .get(&bedrock_addon_json::JsonPath::new(), "extra")
            .is_some()
    );
}

#[test]
fn a_member_named_like_a_skipped_field_is_an_unknown_member() {
    // A typed reader matches a skipped field by its name: `extra`, the one skipped field
    // of the dimension structs, is an unknown member wherever it is written, and so is a
    // member of no struct.
    let text = dimension(
        "1.26.50",
        "minecraft:nether",
        &format!(r#"{VOID}, "extra": 1"#),
    )
    .replace(
        r#""identifier": "minecraft:nether""#,
        r#""identifier": "minecraft:nether", "extra": {"min": 0}"#,
    );
    let document = loads(&text);
    let found: Vec<String> = with_code(document.diagnostics(), "core/unrecognized_field")
        .iter()
        .map(|f| f.location.json_path.to_string())
        .collect();
    assert_eq!(
        found,
        [
            "minecraft:dimension/description/extra",
            "minecraft:dimension/components/extra"
        ]
    );
}

#[test]
fn bounds_beside_a_1_26_50_height_are_an_unknown_member() {
    let height = r#""minecraft:dimension_height": {"min_y": -64, "height_range": 384}, "minecraft:default_biome": {"biome": "minecraft:plains"}, "minecraft:generation": {"generator_type": "void"}"#;
    let leftover = format!(r#"{height}, "minecraft:dimension_bounds": {{"min": -64, "max": 320}}"#);
    let document = loads(&dimension("1.26.50", "demo:sky", &leftover));
    let found = with_code(document.diagnostics(), "core/unrecognized_field");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].severity, Severity::Warning);
}

#[test]
fn a_null_member_of_a_cereal_slice_is_a_type_error_that_rejects() {
    // The game's strict schema reader finds the member and its type
    // fails on `null`; an `std::optional` component is no exception.
    for (version, member) in [
        ("1.26.50", r#""minecraft:default_biome": null"#),
        ("1.26.50", r#""minecraft:dimension_height": null"#),
        ("1.21.60", r#""minecraft:dimension_bounds": null"#),
    ] {
        let d = rejects(&dimension(
            version,
            "minecraft:nether",
            &format!("{member}, {VOID}"),
        ));
        let found = with_code(&d, "core/invalid_type");
        assert_eq!(found.len(), 1, "{version} {member}: {d:#?}");
        assert_eq!(found[0].severity, Severity::Error);
        let name = member.split('"').nth(1).unwrap();
        assert_eq!(
            found[0].location.json_path.to_string(),
            format!("minecraft:dimension/components/{name}")
        );
    }
}

#[test]
fn below_1_21_60_the_legacy_parser_keeps_its_own_reading_of_null() {
    // The legacy slice is a hand-written parser: the first
    // run's reading stands, a `null` component is absent.
    let document = loads(&dimension(
        "1.20.0",
        "minecraft:nether",
        &format!(r#""minecraft:dimension_bounds": null, {VOID}"#),
    ));
    assert!(above_info(document.diagnostics()).is_empty());
}

// An object given to an identifier is a wrong type at the member and must not panic.
#[test]
fn an_identifier_that_is_an_object_is_a_type_error_and_no_panic() {
    let json =
        dimension("1.26.50", "minecraft:overworld", "").replace(r#""minecraft:overworld""#, "{}");
    assert!(json.contains(r#""identifier": {}"#));
    let d = rejects(&json);
    let found = with_code(&d, "core/invalid_type");
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!(
        found[0].location.json_path.to_string(),
        "minecraft:dimension/description/identifier"
    );
}

/// Below 1.21.60 the game folds its parse errors into one `DimensionLegacyParser expects
/// jsonString input format: …` text; we report each as its own finding (the reading stops at
/// the first).
#[test]
fn below_1_21_60_a_type_error_is_its_own_finding() {
    let text = dimension("1.20.0", "minecraft:overworld", &bounds(-64, 320))
        .replace(r#""min": -64"#, r#""min": "-64""#);
    let d = rejects(&text);
    assert_eq!(errors(&d).len(), 1);
    assert!(!errors(&d)[0].starts_with("DimensionLegacyParser"));
}

#[test]
fn a_document_with_only_a_format_version_is_refused_for_its_missing_members() {
    let d = rejects(r#"{"format_version": "1.26.50"}"#);
    assert!(
        !with_code(&d, "core/missing_required_field").is_empty(),
        "{d:#?}"
    );
}
