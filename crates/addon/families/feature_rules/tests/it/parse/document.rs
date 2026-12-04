//! The rule as a whole: its description and conditions, the members it requires, the members
//! it does not know, and members of the wrong type.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::molang::Molang;
use bedrock_addon_core::shared::Filter;
use bedrock_addon_family_feature_rules::{
    CoordinateRange, PlacementPass, RandomDistribution, ScatterChance,
};

use crate::common::*;

#[test]
#[expect(clippy::float_cmp, reason = "the reader gives exact values")]
fn a_1_13_0_rule_reads_its_description_conditions_and_distribution() {
    let text = fixture("overworld_surface_flowers.json");
    let document = load_at(
        "feature_rules/overworld_surface_flowers.json",
        &text,
        &LoadContext::detached(),
    )
    .unwrap_or_else(|rejected| panic!("{:#?}", rejected.diagnostics));
    assert!(
        above_info(document.diagnostics()).is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    assert_eq!(
        document.description.identifier.as_str(),
        "demo:overworld_surface_flowers"
    );
    assert_eq!(
        document.description.places_feature.as_str(),
        "demo:flower_patch_feature"
    );
    assert_eq!(document.conditions.pass(), Some(PlacementPass::Surface));
    assert!(matches!(
        document.conditions.biome_filter,
        Some(Filter::List(ref tests)) if tests.len() == 1
    ));
    let distribution = document.distribution.as_ref().expect("a distribution");
    assert_eq!(distribution.iterations, Molang::Const(4.0));
    assert!(matches!(
        distribution.scatter_chance,
        Some(ScatterChance::Percent(Molang::Const(c))) if c == 50.0
    ));
    let Some(CoordinateRange::Object(x)) = &distribution.x else {
        panic!("x is an object: {:?}", distribution.x)
    };
    assert_eq!(x.distribution, RandomDistribution::Uniform);
    assert_eq!(x.extent, [Molang::Const(0.0), Molang::Const(15.0)]);
    assert!(
        matches!(&distribution.y, Some(CoordinateRange::Single(Molang::Expr(source)))
        if source.as_str() == "query.heightmap(variable.worldx, variable.worldz)")
    );
    assert_eq!(
        document.version().written,
        Some(bedrock_addon_core::version::FormatVersion::new(1, 13, 0))
    );
}

#[test]
fn the_game_s_test_shape_without_distribution_loads_at_1_21_20() {
    let document = loads(&vanilla_input("without_distribution", "1.21.20"));
    assert!(document.distribution.is_none());
    assert!(
        above_info(document.diagnostics()).is_empty(),
        "{:#?}",
        document.diagnostics()
    );
}

#[test]
fn an_unknown_member_of_conditions_warns_and_is_kept() {
    let text = rule("1.13.0", "surface_pass", None).replace(
        r#""placement_pass": "surface_pass""#,
        r#""placement_pass": "surface_pass", "foo": 1"#,
    );
    let document = loads(&text);
    let found = with_code(document.diagnostics(), "core/unrecognized_field");
    assert_eq!(found.len(), 1, "{:#?}", document.diagnostics());
    assert_eq!(found[0].severity, Severity::Warning);
    assert_eq!(
        found[0].location.json_path.to_string(),
        "minecraft:feature_rules/conditions/foo"
    );
    let conditions =
        bedrock_addon_json::JsonPath::of_keys(["minecraft:feature_rules", "conditions"]);
    assert!(document.unknown().get(&conditions, "foo").is_some());
}

#[test]
fn an_unknown_member_warns_at_every_level() {
    let text = rule(
        "1.13.0",
        "surface_pass",
        Some(
            r#"{"iterations": 1, "bar": 2, "scatter_chance": {"numerator": 1, "denominator": 2, "baz": 3}, "x": {"distribution": "uniform", "extent": [0, 15], "qux": 4}, "y": 0, "z": 0}"#,
        ),
    )
    .replace(
        r#""places_feature": "demo:feature""#,
        r#""places_feature": "demo:feature", "foo": 1"#,
    );
    let document = loads(&text);
    let found = with_code(document.diagnostics(), "core/unrecognized_field");
    assert!(
        found.iter().all(|f| f.severity == Severity::Warning),
        "{found:#?}"
    );
    let mut paths: Vec<String> = found
        .iter()
        .map(|f| f.location.json_path.to_string())
        .collect();
    paths.sort();
    assert_eq!(
        paths,
        [
            "minecraft:feature_rules/description/foo",
            "minecraft:feature_rules/distribution/bar",
            "minecraft:feature_rules/distribution/scatter_chance/baz",
            "minecraft:feature_rules/distribution/x/qux",
        ]
    );
}

#[test]
fn a_member_named_like_a_kept_field_is_an_unknown_member() {
    // A typed reader matches a skipped field by its name.
    let text = rule(
        "1.13.0",
        "surface_pass",
        Some(&distribution("1", "0", "0", "0")),
    )
    .replace(
        r#""identifier": "demo:test""#,
        r#""identifier": "demo:test", "extra": 1"#,
    )
    .replace(r#""iterations": 1"#, r#""iterations": 1, "extra": 2"#);
    let document = loads(&text);
    assert_eq!(
        with_code(document.diagnostics(), "core/unrecognized_field").len(),
        2
    );
    let description =
        bedrock_addon_json::JsonPath::of_keys(["minecraft:feature_rules", "description"]);
    assert!(document.unknown().get(&description, "extra").is_some());
}

#[test]
fn every_required_member_is_required() {
    let full = rule(
        "1.13.0",
        "surface_pass",
        Some(&distribution("1", UNIFORM, "0", "0")),
    );
    for (what, from, to) in [
        (
            "description",
            r#""description": {"identifier": "demo:test", "places_feature": "demo:feature"}, "#,
            "",
        ),
        ("identifier", r#""identifier": "demo:test", "#, ""),
        (
            "places_feature",
            r#", "places_feature": "demo:feature""#,
            "",
        ),
        ("placement_pass", r#""placement_pass": "surface_pass""#, ""),
        ("iterations", r#""iterations": 1, "#, ""),
        (
            "x",
            r#""x": {"distribution": "uniform", "extent": [0, 15]}, "#,
            "",
        ),
        ("y", r#""y": 0, "#, ""),
        (
            "coordinate distribution",
            r#""distribution": "uniform", "#,
            "",
        ),
        ("extent", r#", "extent": [0, 15]"#, ""),
    ] {
        assert!(full.contains(from), "{what}: {full}");
        let d = rejects(&full.replacen(from, to, 1));
        assert!(
            !with_code(&d, "core/missing_required_field").is_empty(),
            "{what}: {d:#?}"
        );
    }
    let without_conditions =
        full.replace(r#", "conditions": {"placement_pass": "surface_pass"}"#, "");
    assert!(!with_code(&rejects(&without_conditions), "core/missing_required_field").is_empty());
    for (what, chance) in [
        ("numerator", r#"{"denominator": 2}"#),
        ("denominator", r#"{"numerator": 1}"#),
    ] {
        let text = rule(
            "1.13.0",
            "surface_pass",
            Some(&format!(
                r#"{{"iterations": 1, "scatter_chance": {chance}, "x": 0, "y": 0, "z": 0}}"#
            )),
        );
        let d = rejects(&text);
        assert!(
            !with_code(&d, "core/missing_required_field").is_empty(),
            "{what}: {d:#?}"
        );
    }
}

#[test]
fn a_member_of_the_wrong_json_type_skips_the_file() {
    for distribution in [
        r#"{"iterations": [1], "x": 0, "y": 0, "z": 0}"#,
        r#"{"iterations": 1, "x": [0], "y": 0, "z": 0}"#,
        r#"{"iterations": 1, "x": {"distribution": "uniform", "extent": [0, 15], "step_size": "4"}, "y": 0, "z": 0}"#,
        r#"{"iterations": 1, "scatter_chance": {"numerator": "1", "denominator": 2}, "x": 0, "y": 0, "z": 0}"#,
    ] {
        let d = rejects(&rule("1.13.0", "surface_pass", Some(distribution)));
        assert!(
            !with_code(&d, "core/invalid_type").is_empty(),
            "{distribution}: {d:#?}"
        );
    }
    let d = rejects(&rule("1.13.0", "surface_pass", None).replace(
        r#""placement_pass": "surface_pass""#,
        r#""placement_pass": 6"#,
    ));
    assert!(!with_code(&d, "core/invalid_type").is_empty(), "{d:#?}");
}

// An object given to an identifier is a wrong type at the member, and reading it does not panic.
#[test]
fn an_identifier_that_is_an_object_is_a_type_error_and_no_panic() {
    let json = rule("1.26.50", "first_pass", None).replace(r#""demo:test""#, "{}");
    assert!(json.contains(r#""identifier": {}"#));
    let d = rejects(&json);
    let found = with_code(&d, "core/invalid_type");
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!(
        found[0].location.json_path.to_string(),
        "minecraft:feature_rules/description/identifier"
    );
}

#[test]
fn a_third_root_member_skips_the_file() {
    let text = vanilla_input("without_distribution", "1.13.0").replacen('{', r#"{"extra": 1, "#, 1);
    let d = rejects(&text);
    assert!(
        d.iter().any(|f| f.code.to_string()
            == "A Minecraft Document must have exactly two members: \"format_version\" and a payload member"),
        "{d:#?}"
    );
}
