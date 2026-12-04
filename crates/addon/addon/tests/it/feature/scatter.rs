//! The scatter parameters a scatter feature and a feature rule share: one type read from one
//! text in both families.

#![cfg(feature = "feature_rules")]

use bedrock_addon::document::Content;
use bedrock_addon::families::feature::{Feature, ScatterFeature};
use bedrock_addon::families::feature_rules::{CoordinateRange, FeatureRule};
use bedrock_addon::load::LoadContext;
use bedrock_addon::storage::PackPath;

use super::common::{cx, doc, loads};

/// The scatter feature of a loaded document.
#[track_caller]
fn scatter(json: &str) -> ScatterFeature {
    match loads(json, &cx()).into_value() {
        Feature::Scatter(scatter) => scatter,
        other => panic!("not a scatter feature: {other:?}"),
    }
}

/// The scatter parameters every test here puts in both families.
const DISTRIBUTION: &str = r#"{"iterations": 3, "scatter_chance": {"numerator": 1, "denominator": 4}, "coordinate_eval_order": "zyx", "x": 2, "y": {"distribution": "fixed_grid", "extent": [0, 15], "step_size": 2, "grid_offset": 1}, "z": {"distribution": "triangle", "extent": [1, 8]}}"#;

/// A 1.21.10 feature rule with the scatter parameters `distribution`.
fn rule(distribution: &str) -> FeatureRule {
    let rule = format!(
        r#"{{"format_version": "1.21.10", "minecraft:feature_rules": {{"description": {{"identifier": "demo:test", "places_feature": "demo:feature"}}, "conditions": {{"placement_pass": "surface_pass"}}, "distribution": {distribution}}}}}"#
    );
    FeatureRule::parse(
        &PackPath::from_static("feature_rules/test.json"),
        rule.as_bytes(),
        &LoadContext::detached(),
    )
    .unwrap_or_else(|rejected| panic!("the rule loads: {:#?}", rejected.diagnostics))
    .into_value()
}

/// `distribution` of a scatter feature and of a feature rule is one type, so the same text
/// gives equal values.
#[test]
fn a_scatter_feature_and_a_feature_rule_read_one_distribution_text_alike() {
    let feature = scatter(&doc(
        "1.21.10",
        "scatter_feature",
        &format!(r#""places_feature": "demo:y", "distribution": {DISTRIBUTION}"#),
    ));
    assert_eq!(
        rule(DISTRIBUTION).distribution.as_ref(),
        Some(&feature.distribution)
    );
    assert_eq!(
        feature.distribution.z.as_ref().map(|z| match z {
            CoordinateRange::Object(z) => z.distribution.name(),
            CoordinateRange::Single(_) => "an expression",
        }),
        Some("triangle")
    );
}

/// A feature's parameters are a rule's. Those of a 1.13.0 feature may lack a coordinate: the
/// rule is written without it, nothing is invented in its place.
#[test]
fn a_1_13_0_scatter_feature_s_parameters_without_x_are_written_into_a_rule_without_x() {
    let old = scatter(&doc(
        "1.13.0",
        "scatter_feature",
        r#""places_feature": "demo:y", "iterations": 1, "y": 0, "z": 4"#,
    ));
    assert_eq!(old.distribution.x, None);
    let mut rule = rule(DISTRIBUTION);
    rule.distribution = Some(old.distribution);
    let written = rule.to_json().unwrap();
    let value: bedrock_addon::json::Value = bedrock_addon::json::from_str_jsonc(&written).unwrap();
    let keys: Vec<&str> = value.as_object().unwrap()["minecraft:feature_rules"]
        .as_object()
        .unwrap()["distribution"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, ["iterations", "y", "z"], "{written}");
}
