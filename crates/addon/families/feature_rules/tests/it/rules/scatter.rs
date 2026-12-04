//! `ScatterParams::fillFromData`'s runtime checks: logged with the game's text and the rule kept
//! (kept errors), the value replaced or ignored where the game does.

use bedrock_addon_core::diagnostic::{Kind, Severity};
use bedrock_addon_core::document::Document;
use bedrock_addon_core::molang::Molang;
use bedrock_addon_family_feature_rules::{
    CoordinateRange, FeatureRule, ScatterChance, ScatterParams,
};

use crate::common::*;

/// A rule with `distribution` (a JSON object's text).
fn with_distribution(distribution: &str) -> String {
    rule("1.13.0", "surface_pass", Some(distribution))
}

/// A rule whose `distribution` has `scatter_chance` and constant coordinates.
fn with_chance(chance: &str) -> String {
    with_distribution(&format!(
        r#"{{"iterations": 1, "scatter_chance": {chance}, "x": 0, "y": 0, "z": 0}}"#
    ))
}

/// A rule whose `x` is `x` (a JSON text), the other coordinates 0.
fn with_x(x: &str) -> String {
    with_distribution(&distribution("1", x, "0", "0"))
}

/// The distribution of a loaded rule.
fn params(document: &Document<FeatureRule>) -> &ScatterParams {
    document.distribution.as_ref().expect("a distribution")
}

/// The messages of the `InvalidValue` kept errors of `document` (the game's content-log lines,
/// the rule kept), with their paths.
fn warnings(document: &Document<FeatureRule>) -> Vec<(String, String)> {
    document
        .diagnostics()
        .iter()
        .filter(|f| f.severity == Severity::Error && f.kept && f.code.kind() == Kind::InvalidValue)
        .map(|f| (f.location.json_path.to_string(), f.code.to_string()))
        .collect()
}

#[test]
fn a_denominator_not_above_the_numerator_is_logged_and_becomes_1() {
    let document = loads(&with_chance(r#"{"numerator": 1, "denominator": 1}"#));
    assert_eq!(
        warnings(&document),
        [(
            "minecraft:feature_rules/distribution/scatter_chance".to_owned(),
            "Bad value for scatter_chance - denominator should be greater than the numerator"
                .to_owned()
        )]
    );
    let Some(ScatterChance::Fraction(fraction)) = &params(&document).scatter_chance else {
        panic!("a fraction")
    };
    assert_eq!(
        fraction.denominator, 1,
        "the document keeps what was written"
    );
    let ScatterChance::Fraction(effective) = params(&document).effective_chance() else {
        panic!("a fraction")
    };
    assert_eq!((effective.numerator, effective.denominator), (1, 1));
    let document = loads(&with_chance(r#"{"numerator": 3, "denominator": 2}"#));
    let ScatterChance::Fraction(effective) = params(&document).effective_chance() else {
        panic!("a fraction")
    };
    assert_eq!((effective.numerator, effective.denominator), (3, 1));
}

#[test]
fn a_percentage_outside_0_to_100_is_logged_and_becomes_100() {
    for chance in ["0", "-5", "100.5"] {
        let document = loads(&with_chance(chance));
        assert_eq!(
            warnings(&document),
            [(
                "minecraft:feature_rules/distribution/scatter_chance".to_owned(),
                "Bad value for scatter_chance - should be between 0 and 100 (exclusive)".to_owned()
            )],
            "{chance}"
        );
        assert_eq!(
            params(&document).effective_chance(),
            ScatterChance::Percent(Molang::Const(100.0))
        );
    }
}

#[test]
fn a_grid_member_with_another_distribution_is_logged_and_ignored() {
    let document = loads(&with_x(
        r#"{"distribution": "uniform", "extent": [0, 15], "step_size": 4, "grid_offset": 2}"#,
    ));
    assert_eq!(
        warnings(&document),
        [
            (
                "minecraft:feature_rules/distribution/x/step_size".to_owned(),
                "step_size is only valid when distribution is fixed_grid or jittered_grid"
                    .to_owned()
            ),
            (
                "minecraft:feature_rules/distribution/x/grid_offset".to_owned(),
                "grid_offset is only valid when distribution is fixed_grid or jittered_grid"
                    .to_owned()
            ),
        ]
    );
    let Some(CoordinateRange::Object(x)) = &params(&document).x else {
        panic!("an object")
    };
    assert_eq!(x.step_size, Some(4), "kept as written");
    assert_eq!((x.effective_step_size(), x.effective_grid_offset()), (1, 0));
}

#[test]
fn an_empty_extent_is_logged_and_kept() {
    for extent in ["[5, 5]", "[5, 4]", "[4.6, 5.4]"] {
        let document = loads(&with_x(&format!(
            r#"{{"distribution": "uniform", "extent": {extent}}}"#
        )));
        assert_eq!(
            warnings(&document),
            [(
                "minecraft:feature_rules/distribution/x/extent".to_owned(),
                "Bad value for extent - maximum must be greater than minimum".to_owned()
            )],
            "{extent}"
        );
    }
    for extent in ["[4.4, 5.4]", r#"["v.a", 0]"#] {
        let document = loads(&with_x(&format!(
            r#"{{"distribution": "uniform", "extent": {extent}}}"#
        )));
        assert!(warnings(&document).is_empty(), "{extent}");
    }
}

#[test]
fn negative_iterations_are_logged_and_become_1() {
    let document = loads(&with_distribution(&distribution("-2", "0", "0", "0")));
    assert_eq!(
        warnings(&document),
        [(
            "minecraft:feature_rules/distribution/iterations".to_owned(),
            "Bad value for iterations - should be >= 0".to_owned()
        )]
    );
    assert_eq!(params(&document).iterations, Molang::Const(-2.0));
    assert_eq!(params(&document).effective_iterations(), Molang::Const(1.0));
    let document = loads(&with_distribution(&distribution("0", "0", "0", "0")));
    assert!(warnings(&document).is_empty());
    assert_eq!(params(&document).effective_iterations(), Molang::Const(0.0));
}
