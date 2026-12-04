//! The input the game reads a rule from (`MinecraftDocumentInput`; the slice's mask 0xfbf8): a
//! member written as `null` where a value is read rejects the document.

use bedrock_addon_core::diagnostic::Severity;

use crate::common::*;

/// The rule with `distribution` (a JSON object's text).
fn with_distribution(distribution: &str) -> String {
    rule("1.21.20", "surface_pass", Some(distribution))
}

/// `null` at the member ending in `tail` is an `InvalidType` error and the rule is rejected.
#[track_caller]
fn null_rejects(json: &str, tail: &str) {
    let d = rejects(json);
    assert!(
        with_code(&d, "core/invalid_type")
            .iter()
            .any(|f| f.severity == Severity::Error
                && f.location.json_path.to_string().ends_with(tail)),
        "no core/invalid_type at …{tail}: {d:#?}"
    );
}

#[test]
fn a_null_coordinate_eval_order_rejects_the_rule() {
    let json = with_distribution(&format!(
        r#"{{"iterations": 1, "coordinate_eval_order": null, "x": {UNIFORM}, "y": 0, "z": {UNIFORM}}}"#
    ));
    null_rejects(&json, "coordinate_eval_order");
}

#[test]
fn a_null_scatter_chance_rejects_the_rule() {
    let json = with_distribution(&format!(
        r#"{{"iterations": 1, "scatter_chance": null, "x": {UNIFORM}, "y": 0, "z": {UNIFORM}}}"#
    ));
    null_rejects(&json, "scatter_chance");
}

#[test]
fn a_null_member_of_a_coordinate_object_rejects_the_rule() {
    let json = with_distribution(&distribution(
        "1",
        r#"{"distribution": "fixed_grid", "extent": [0, 15], "step_size": null}"#,
        "0",
        UNIFORM,
    ));
    null_rejects(&json, "x/step_size");
}

#[test]
fn a_null_member_of_a_fraction_rejects_the_rule() {
    let json = with_distribution(&format!(
        r#"{{"iterations": 1, "scatter_chance": {{"numerator": null, "denominator": 2}}, "x": {UNIFORM}, "y": 0, "z": {UNIFORM}}}"#
    ));
    null_rejects(&json, "scatter_chance/numerator");
}

#[test]
fn a_null_biome_filter_rejects_the_rule() {
    let json = r#"{"format_version": "1.21.20", "minecraft:feature_rules": {"description": {"identifier": "demo:test", "places_feature": "demo:feature"}, "conditions": {"placement_pass": "surface_pass", "minecraft:biome_filter": null}}}"#;
    null_rejects(json, "minecraft:biome_filter");
}

/// A coordinate written as a bare `null` (read from its own slice, `parse::typed`).
#[test]
fn a_null_coordinate_rejects_the_rule() {
    let json = with_distribution(&distribution("1", "null", "0", UNIFORM));
    null_rejects(&json, "minecraft:feature_rules/distribution/x");
}

/// `iterations` written as `null` (a Molang member of the payload shell).
#[test]
fn a_null_iterations_rejects_the_rule() {
    let json = with_distribution(&distribution("null", UNIFORM, "0", UNIFORM));
    null_rejects(&json, "minecraft:feature_rules/distribution/iterations");
}

/// `distribution` written as `null` (an optional object of the payload shell).
#[test]
fn a_null_distribution_rejects_the_rule() {
    let json = rule("1.21.20", "surface_pass", Some("null"));
    null_rejects(&json, "minecraft:feature_rules/distribution");
}
