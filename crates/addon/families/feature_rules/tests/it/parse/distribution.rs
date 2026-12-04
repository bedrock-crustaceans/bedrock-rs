//! The `distribution` (the game's `ScatterParams`): `iterations`, `scatter_chance`, the
//! coordinates and their evaluation order, the forms each takes, the defaults of absent ones,
//! the bind constraints and the names of the enums.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Document;
use bedrock_addon_core::molang::Molang;
use bedrock_addon_family_feature_rules::{
    CoordinateEvalOrder, CoordinateRange, FeatureRule, RandomDistribution, ScatterChance,
    ScatterParams,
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

/// The code and path of each error of `found`.
fn errors_at(found: &bedrock_addon_core::diagnostic::Diagnostics) -> Vec<(&str, String)> {
    found
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .map(|f| (f.code.id(), f.location.json_path.to_string()))
        .collect()
}

#[test]
fn a_scatter_chance_reads_as_a_percentage_an_expression_or_a_fraction() {
    for (chance, expected) in [
        ("50", ScatterChance::Percent(Molang::Const(50.0))),
        ("100", ScatterChance::Percent(Molang::Const(100.0))),
    ] {
        let document = loads(&with_chance(chance));
        assert!(above_info(document.diagnostics()).is_empty(), "{chance}");
        assert_eq!(params(&document).scatter_chance, Some(expected));
    }
    let document = loads(&with_chance(r#""v.x""#));
    assert!(above_info(document.diagnostics()).is_empty());
    assert!(matches!(
        &params(&document).scatter_chance,
        Some(ScatterChance::Percent(Molang::Expr(s))) if s.as_str() == "v.x"
    ));
    let document = loads(&with_chance(r#"{"numerator": 1, "denominator": 3}"#));
    assert!(above_info(document.diagnostics()).is_empty());
    let Some(ScatterChance::Fraction(fraction)) = &params(&document).scatter_chance else {
        panic!("a fraction")
    };
    assert_eq!((fraction.numerator, fraction.denominator), (1, 3));
}

#[test]
fn a_numerator_or_denominator_below_1_is_a_constraint_error() {
    for chance in [
        r#"{"numerator": 0, "denominator": 3}"#,
        r#"{"numerator": 1, "denominator": 0}"#,
    ] {
        let d = rejects(&with_chance(chance));
        let found = with_code(&d, "core/invalid_value");
        assert_eq!(found.len(), 1, "{chance}: {d:#?}");
        assert_eq!(found[0].severity, Severity::Error);
    }
}

#[test]
fn a_coordinate_reads_as_a_number_an_expression_or_an_object() {
    let document = loads(&with_x("3"));
    assert_eq!(
        params(&document).x,
        Some(CoordinateRange::Single(Molang::Const(3.0)))
    );
    let document = loads(&with_x(r#""math.random(0, 15)""#));
    assert!(
        matches!(&params(&document).x, Some(CoordinateRange::Single(Molang::Expr(s))) if s.as_str() == "math.random(0, 15)")
    );
    let document = loads(&with_x(
        r#"{"distribution": "fixed_grid", "extent": [0, 15], "step_size": 4, "grid_offset": 1}"#,
    ));
    assert!(
        above_info(document.diagnostics()).is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    let Some(CoordinateRange::Object(x)) = &params(&document).x else {
        panic!("an object")
    };
    assert_eq!(x.distribution, RandomDistribution::FixedGrid);
    assert_eq!((x.effective_step_size(), x.effective_grid_offset()), (4, 1));
}

#[test]
fn a_grid_s_step_size_and_offset_default_to_1_and_0() {
    let document = loads(&with_x(
        r#"{"distribution": "jittered_grid", "extent": [0, 15]}"#,
    ));
    let Some(CoordinateRange::Object(x)) = &params(&document).x else {
        panic!("an object")
    };
    assert_eq!((x.effective_step_size(), x.effective_grid_offset()), (1, 0));
}

#[test]
fn a_grid_member_below_its_minimum_is_a_constraint_error() {
    for x in [
        r#"{"distribution": "fixed_grid", "extent": [0, 15], "step_size": 0}"#,
        r#"{"distribution": "fixed_grid", "extent": [0, 15], "grid_offset": -1}"#,
    ] {
        let d = rejects(&with_x(x));
        let found = with_code(&d, "core/invalid_value");
        assert_eq!(found.len(), 1, "{x}: {d:#?}");
        assert_eq!(found[0].severity, Severity::Error);
    }
}

#[test]
fn an_absent_scatter_chance_and_order_are_100_percent_and_xzy() {
    let document = loads(&with_distribution(&distribution("1", "0", "0", "0")));
    let params = params(&document);
    assert_eq!(params.scatter_chance, None);
    assert_eq!(params.coordinate_eval_order, None);
    assert_eq!(
        params.effective_chance(),
        ScatterChance::Percent(Molang::Const(100.0))
    );
    assert_eq!(params.eval_order(), CoordinateEvalOrder::Xzy);
}

#[test]
fn every_coordinate_eval_order_name_reads_as_its_order() {
    for (name, order) in [
        ("xyz", CoordinateEvalOrder::Xyz),
        ("xzy", CoordinateEvalOrder::Xzy),
        ("yxz", CoordinateEvalOrder::Yxz),
        ("yzx", CoordinateEvalOrder::Yzx),
        ("zxy", CoordinateEvalOrder::Zxy),
        ("zyx", CoordinateEvalOrder::Zyx),
    ] {
        let text = rule(
            "1.13.0",
            "surface_pass",
            Some(&format!(
                r#"{{"iterations": 1, "coordinate_eval_order": "{name}", "x": 0, "y": 0, "z": 0}}"#
            )),
        );
        assert_eq!(
            loads(&text).distribution.as_ref().unwrap().eval_order(),
            order
        );
    }
}

#[test]
fn an_unknown_coordinate_eval_order_name_skips_the_file() {
    let d = rejects(&rule(
        "1.13.0",
        "surface_pass",
        Some(r#"{"iterations": 1, "coordinate_eval_order": "abc", "x": 0, "y": 0, "z": 0}"#),
    ));
    let found = with_code(&d, "core/invalid_enum_value");
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(found[0].severity, Severity::Error);
}

#[test]
fn an_unknown_distribution_name_skips_the_file() {
    let x = r#"{"distribution": "normal", "extent": [0, 15]}"#;
    let d = rejects(&rule(
        "1.13.0",
        "surface_pass",
        Some(&distribution("1", x, "0", "0")),
    ));
    let found = with_code(&d, "core/invalid_enum_value");
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(
        found[0].location.json_path.to_string(),
        "minecraft:feature_rules/distribution/x/distribution"
    );
}

#[test]
fn the_network_binder_s_pascal_case_names_are_invalid_enum_values() {
    for (x, order) in [
        (r#"{"distribution": "Uniform", "extent": [0, 15]}"#, "xzy"),
        (
            r#"{"distribution": "SingleValued", "extent": [0, 15]}"#,
            "xzy",
        ),
        (UNIFORM, "XYZ"),
    ] {
        let text = rule(
            "1.13.0",
            "surface_pass",
            Some(&format!(
                r#"{{"iterations": 1, "coordinate_eval_order": "{order}", "x": {x}, "y": 0, "z": 0}}"#
            )),
        );
        let d = rejects(&text);
        assert_eq!(
            with_code(&d, "core/invalid_enum_value").len(),
            1,
            "{x} {order}: {d:#?}"
        );
    }
}

#[test]
fn a_non_string_enum_member_is_an_invalid_enum_value() {
    // A typed reader reads a non-string where a unit enum's name goes as an unknown name: the
    // file is skipped either way.
    for (x, order) in [
        (r#"{"distribution": 5, "extent": [0, 15]}"#, r#""xzy""#),
        (r#"{"distribution": true, "extent": [0, 15]}"#, r#""xzy""#),
        (UNIFORM, "1"),
    ] {
        let text = rule(
            "1.13.0",
            "surface_pass",
            Some(&format!(
                r#"{{"iterations": 1, "coordinate_eval_order": {order}, "x": {x}, "y": 0, "z": 0}}"#
            )),
        );
        let d = rejects(&text);
        let found = with_code(&d, "core/invalid_enum_value");
        assert_eq!(found.len(), 1, "{x} {order}: {d:#?}");
        assert_eq!(found[0].severity, Severity::Error);
    }
}

#[test]
fn a_numerator_of_another_type_is_refused_at_its_member() {
    let text = rule(
        "1.13.0",
        "surface_pass",
        Some(
            r#"{"iterations": 1, "scatter_chance": {"numerator": "1", "denominator": 2}, "x": 0, "y": 0, "z": 0}"#,
        ),
    );
    let d = rejects(&text);
    let found = with_code(&d, "core/invalid_type");
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!(
        found[0].location.json_path.to_string(),
        "minecraft:feature_rules/distribution/scatter_chance/numerator"
    );
    // The span is the member's value, as the reader has it.
    let value = text.find(r#""1""#).expect("the value");
    let span = found[0].location.span.expect("a span");
    assert_eq!(
        (span.offset as usize, span.len as usize),
        (value, r#""1""#.len())
    );
}

#[test]
fn a_distribution_without_z_is_a_missing_member_and_the_file_is_skipped() {
    let text = rule(
        "1.13.0",
        "surface_pass",
        Some(r#"{"iterations": 1, "x": 0, "y": 0}"#),
    );
    let d = rejects(&text);
    let found = with_code(&d, "core/missing_required_field");
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(found[0].severity, Severity::Error);
}

#[test]
fn an_extent_needs_exactly_two_bounds() {
    for extent in ["[0]", "[0, 1, 2]"] {
        let x = format!(r#"{{"distribution": "uniform", "extent": {extent}}}"#);
        let d = rejects(&rule(
            "1.13.0",
            "surface_pass",
            Some(&distribution("1", &x, "0", "0")),
        ));
        assert_eq!(
            errors_at(&d),
            [(
                "core/invalid_type",
                "minecraft:feature_rules/distribution/x/extent".to_owned()
            )],
            "{extent}"
        );
    }
}

/// Every Molang member of a rule's `distribution` is
/// read as a typed member from its own slice, so a number beyond `f32` is refused where it
/// stands (`InvalidType`, the file not loaded) and never clamped: there is nothing to warn
/// about and nothing written that the author did not write.
#[test]
fn a_distribution_number_beyond_f32_is_refused_where_it_stands() {
    for (text, at) in [
        (
            with_distribution(&distribution("1e39", "0", "0", "0")),
            "minecraft:feature_rules/distribution/iterations",
        ),
        (
            with_chance("1e39"),
            "minecraft:feature_rules/distribution/scatter_chance",
        ),
        (with_x("1e39"), "minecraft:feature_rules/distribution/x"),
        (
            with_x(r#"{"distribution": "uniform", "extent": [0, 1e39]}"#),
            "minecraft:feature_rules/distribution/x/extent/1",
        ),
    ] {
        assert_eq!(
            errors_at(&rejects(&text)),
            [("core/invalid_type", at.to_owned())],
            "{text}"
        );
    }
}

/// A number no double holds refuses the document, as the game's JSON reader does.
#[test]
fn a_number_no_double_holds_refuses_the_document() {
    let found = rejects(&with_x(
        r#"{"distribution": "uniform", "extent": [-1e999, 4]}"#,
    ));
    assert_eq!(errors_at(&found), [("core/document_json", String::new())]);
}

/// The largest float itself is a number like any other.
#[test]
fn the_largest_f32_is_read_as_a_number() {
    let document = loads(&with_x(
        r#"{"distribution": "uniform", "extent": [0, 3.4028235e38]}"#,
    ));
    assert!(above_info(document.diagnostics()).is_empty());
}
