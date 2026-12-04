//! The findings the content log prints for a feature: the setters' and runtime checks' kept
//! errors after which the feature loads, and the setter texts that refuse it.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::molang::Molang;
use bedrock_addon_family_feature::Feature;
use bedrock_addon_shared_scatter::{ScatterChance, ScatterFraction};

use crate::common::{
    ERAS, SCATTER, above_info, base_game, cx, doc, engine, engine_body, error_at, findings,
    has_text, kept_at, loads, rejects, scatter_doc, warnings_and_errors, with,
};

/// A 1.21.10 scatter feature with four parameters out of their range: a negative
/// `iterations`, a percentage above 100, a `step_size` on a uniform distribution and an extent
/// whose maximum is below its minimum.
fn out_of_range_scatter() -> String {
    doc(
        "1.21.10",
        "scatter_feature",
        r#""places_feature": "demo:y", "distribution": {
            "iterations": -3,
            "scatter_chance": 150,
            "x": {"distribution": "uniform", "extent": [0, 15], "step_size": 2},
            "y": {"distribution": "uniform", "extent": [4, 2]},
            "z": 0
        }"#,
    )
}

/// The game logs its content-log errors and continues the load: kept errors, none of which
/// refuses the document.
#[test]
fn out_of_range_scatter_parameters_are_kept_errors_with_the_game_s_texts() {
    let document = loads(&out_of_range_scatter(), &cx());
    assert!(!document.diagnostics().has_errors());
    let warnings: Vec<_> = document
        .diagnostics()
        .iter()
        .filter(|f| {
            f.severity == Severity::Error
                && matches!(
                    f.code.id(),
                    "core/scatter_param_value"
                        | "core/scatter_param_value_worded"
                        | "feature/iterations_negative"
                        | "feature/scatter_chance_percent"
                        | "feature/scatter_chance_fraction"
                        | "feature/must_be_provided"
                        | "feature/step_size_not_grid"
                        | "feature/grid_offset_not_grid"
                        | "feature/extent_order"
                )
        })
        .collect();
    assert_eq!(warnings.len(), 4, "{:#?}", document.diagnostics());
    let d = document.diagnostics();
    kept_at(d, "feature/iterations_negative", "distribution/iterations");
    kept_at(
        d,
        "feature/scatter_chance_percent",
        "distribution/scatter_chance",
    );
    kept_at(d, "feature/step_size_not_grid", "distribution/x/step_size");
    kept_at(d, "feature/extent_order", "distribution/y/extent");
    for text in [
        "Bad value for iterations - should be >= 0",
        "Bad value for scatter_chance - should be between 0 and 100 (exclusive)",
        "step_size is only valid when distribution is fixed_grid or jittered_grid",
        "Bad value for extent - maximum must be greater than minimum",
    ] {
        assert!(has_text(d, text), "{text}: {d:#?}");
    }
}

/// The game continues the load with the setters' replacement values.
#[test]
fn out_of_range_iterations_and_scatter_chance_take_their_replacement_values() {
    let document = loads(&out_of_range_scatter(), &cx());
    let Feature::Scatter(feature) = document.value() else {
        panic!("not a scatter feature");
    };
    assert_eq!(feature.distribution.iterations, Molang::Const(1.0));
    assert_eq!(
        feature.distribution.scatter_chance,
        Some(ScatterChance::Percent(Molang::Const(100.0)))
    );
}

/// A 1.21.10 scatter feature whose `scatter_chance` is the ratio 5 / 5.
fn even_fraction_scatter() -> String {
    doc(
        "1.21.10",
        "scatter_feature",
        r#""places_feature": "demo:y", "distribution": {
            "iterations": 1, "scatter_chance": {"numerator": 5, "denominator": 5},
            "x": 0, "y": 0, "z": 0
        }"#,
    )
}

#[test]
fn a_scatter_fraction_whose_denominator_is_not_above_its_numerator_is_a_kept_error() {
    let document = loads(&even_fraction_scatter(), &cx());
    kept_at(
        document.diagnostics(),
        "feature/scatter_chance_fraction",
        "distribution/scatter_chance",
    );
    assert!(has_text(
        document.diagnostics(),
        "Bad value for scatter_chance - denominator should be greater than the numerator"
    ));
}

#[test]
fn a_scatter_fraction_whose_denominator_is_not_above_its_numerator_is_replaced() {
    let document = loads(&even_fraction_scatter(), &cx());
    let Feature::Scatter(feature) = document.value() else {
        panic!("not a scatter feature");
    };
    assert_eq!(
        feature.distribution.scatter_chance,
        Some(ScatterChance::Fraction(ScatterFraction {
            numerator: 5,
            denominator: 1
        }))
    );
}

/// The range rules run on the upgraded document; in a file below 1.21.10 the parameters are at
/// the root of the payload, and a rule names the member there. The value is the rule's
/// replacement, which the written (1.21.10) document holds.
#[test]
fn a_rule_of_a_1_13_0_scatter_feature_names_the_member_at_the_root() {
    let json = doc(
        "1.13.0",
        "scatter_feature",
        r#""places_feature": "demo:y", "iterations": -1, "scatter_chance": 400,
            "x": {"distribution": "uniform", "extent": [4, 2]}, "y": 0, "z": 0"#,
    );
    let document = loads(&json, &cx());
    let mut found: Vec<(&str, String)> = above_info(document.diagnostics())
        .iter()
        .map(|f| (f.code.id(), f.location.json_path.to_string()))
        .collect();
    found.sort();
    assert_eq!(
        found,
        [
            (
                "feature/extent_order",
                "minecraft:scatter_feature/x/extent".to_owned()
            ),
            (
                "feature/iterations_negative",
                "minecraft:scatter_feature/iterations".to_owned()
            ),
            (
                "feature/scatter_chance_percent",
                "minecraft:scatter_feature/scatter_chance".to_owned()
            ),
        ]
    );
    let Feature::Scatter(feature) = document.value() else {
        panic!("not a scatter feature");
    };
    assert_eq!(feature.distribution.iterations, Molang::Const(1.0));
}

/// A 1.13.0 scatter feature may lack a coordinate: it loads without it, and the rule names the
/// member where a 1.13.0 file has it, at the root.
#[test]
fn a_1_13_0_scatter_feature_without_x_is_a_kept_error_at_the_root() {
    let json = doc(
        "1.13.0",
        "scatter_feature",
        r#""places_feature": "demo:y", "iterations": 1, "y": 0, "z": 0"#,
    );
    let document = loads(&json, &cx());
    let Feature::Scatter(feature) = document.value() else {
        panic!("not a scatter feature");
    };
    assert_eq!(feature.distribution.x, None);
    kept_at(
        document.diagnostics(),
        "feature/must_be_provided",
        "minecraft:scatter_feature/x",
    );
    assert!(has_text(
        document.diagnostics(),
        "x must be provided, either as a Molang expression string or as a sub-object"
    ));
}

/// A percentage beyond a float is clamped with the information of the clamp, and is then a
/// chance above 100 like any other: the range rule, at the member where the file has it.
#[test]
fn a_scatter_chance_beyond_f32_is_clamped_and_then_out_of_range() {
    for (version, base) in ERAS {
        let document = loads(
            &scatter_doc(version, r#""scatter_chance": 1e39, "x": 0, "y": 0, "z": 0"#),
            &cx(),
        );
        let found: Vec<(&str, String)> = above_info(document.diagnostics())
            .iter()
            .map(|f| (f.code.id(), f.location.json_path.to_string()))
            .collect();
        assert_eq!(
            found,
            [(
                "feature/scatter_chance_percent",
                format!("{base}/scatter_chance")
            )],
            "{version}"
        );
    }
}

/// `scatter_chance` `{1, 1}` loads with the scatter setter's error "Bad value for
/// `scatter_chance` - denominator should be greater than the numerator", in the 1.13.0 shape
/// (the engine's case-47) as in the 1.21.40 `distribution` object (case-25).
#[test]
fn the_engine_s_even_scatter_chance_is_a_kept_error_with_the_setter_s_text() {
    for (name, version, at) in [
        (
            "case-47.json",
            "1.13.0",
            "minecraft:scatter_feature/scatter_chance",
        ),
        (
            "case-25.json",
            "1.21.40",
            "minecraft:scatter_feature/distribution/scatter_chance",
        ),
    ] {
        let document = loads(&engine_body(name, SCATTER, version), &cx());
        assert_eq!(
            warnings_and_errors(document.diagnostics()),
            [(
                "feature/scatter_chance_fraction".to_owned(),
                Severity::Error,
                at.to_owned()
            )],
            "{name}"
        );
        assert_eq!(
            document
                .diagnostics()
                .iter()
                .next()
                .unwrap()
                .code
                .to_string(),
            "Bad value for scatter_chance - denominator should be greater than the numerator"
        );
    }
}

/// The game prints a content-log error at level 3 and registers the feature: one kept error.
#[test]
fn no_height_difference_is_a_kept_error_with_the_game_s_text() {
    let json = doc(
        "1.26.30",
        "height_difference_filter_feature",
        r#""places_feature": "demo:y", "search_radius": 2"#,
    );
    let document = loads(&json, &engine(1, 26, 30));
    assert_eq!(
        with(
            document.diagnostics(),
            "feature/no_height_differences",
            Severity::Error
        )
        .len(),
        1
    );
    assert!(!document.diagnostics().has_errors());
    kept_at(
        document.diagnostics(),
        "feature/no_height_differences",
        "minecraft:height_difference_filter_feature",
    );
    assert!(has_text(
        document.diagnostics(),
        "height_difference_filter_feature: No height differences specified"
    ));
}

/// The game logs "`height_difference_filter_feature` could not find feature
/// `places_feature`." when it places the feature; loading reports nothing about it.
#[test]
fn a_missing_places_feature_of_a_height_difference_filter_is_not_reported_at_load() {
    let json = doc(
        "1.26.30",
        "height_difference_filter_feature",
        r#""places_feature": "test:missing", "search_radius": 2, "max_allowed_upward_height_diff": 3"#,
    );
    let document = loads(&json, &engine(1, 26, 30));
    assert!(
        !document
            .diagnostics()
            .iter()
            .any(|f| f.code.id().starts_with("core/unresolved_reference")),
        "{:#?}",
        document.diagnostics()
    );
}

#[test]
fn a_rect_layout_with_no_empty_space_left_is_a_kept_error() {
    let layout = |ratio: &str| {
        doc(
            "1.13.0",
            "rect_layout",
            &format!(
                r#""ratio_of_empty_space": {ratio}, "feature_areas": [{{"feature": "demo:a", "area_dimensions": [4, 4]}}]"#
            ),
        )
    };
    let document = loads(&layout("1.0"), &base_game());
    kept_at(
        document.diagnostics(),
        "feature/empty_space",
        "ratio_of_empty_space",
    );
    assert!(has_text(
        document.diagnostics(),
        "100% or above empty space is nonsensical for this feature."
    ));
    let Feature::RectLayout(placed) = document.value() else {
        panic!("not a rect layout");
    };
    assert_eq!(placed.ratio_of_empty_space, Some(1.0));
    assert!(
        !loads(&layout("0.5"), &base_game())
            .diagnostics()
            .iter()
            .any(|f| f.code.id() == "feature/empty_space")
    );
}

/// The bounding-box setter logs its message at level 3 (`_contentLog(1,3,17)`) and keeps the
/// value: a kept error.
#[test]
fn a_bounding_box_setter_message_is_a_kept_error() {
    let document = loads(
        &doc(
            "1.13.0",
            "beards_and_shavers",
            r#""places_feature": "demo:a", "bounding_box_min": [0, 0, 0], "bounding_box_max": [0, 4, 8], "y_delta": 0, "surface_block_type": "minecraft:dirt", "subsurface_block_type": "minecraft:dirt""#,
        ),
        &base_game(),
    );
    kept_at(
        document.diagnostics(),
        "feature/bounding_box",
        "bounding_box_max",
    );
}

/// A name the setter does not know has no value to keep. This deliberately differs from the
/// game: we refuse the file, with the setter's text.
#[test]
fn an_unknown_growth_direction_refuses_the_feature_with_the_setter_s_text() {
    let d = rejects(
        &doc(
            "1.13.0",
            "growing_plant_feature",
            r#""height_distribution": [[1, 1]], "growth_direction": "SIDEWAYS", "body_blocks": [["minecraft:vine", 1]], "head_blocks": [["minecraft:vine", 1]]"#,
        ),
        &cx(),
    );
    assert!(has_text(
        &d,
        "Bad value for growth_direction - should be 'UP' or 'DOWN'"
    ));
}

/// An unknown `surface` is refused with the setter's text, which names `wall`, at either
/// format.
#[test]
fn an_unknown_snap_surface_is_refused_with_the_text_that_names_wall() {
    let text =
        "Bad value for surface - should be 'ceiling', 'floor', 'random_horizontal', or `wall`";
    for (version, range) in [
        ("1.26.20", "vertical_search_range"),
        ("1.26.50", "search_range"),
    ] {
        let json = doc(
            version,
            "snap_to_surface_feature",
            &format!(r#""feature_to_snap": "demo:y", "{range}": 12, "surface": "side""#),
        );
        let d = rejects(&json, &cx());
        error_at(&d, "feature/snap_surface", "surface");
        assert!(has_text(&d, text), "{version}: {d:#?}");
    }
}

/// The game's sentence names the child by its key as written, whatever the key holds; the
/// finding's path writes `/` and `~` in the key escaped.
#[test]
fn an_unknown_child_is_named_by_its_key_as_written() {
    for (key, written) in [("plain", "plain"), ("a~b", "a~0b"), ("a/b", "a~1b")] {
        let json = doc(
            "1.26.50",
            "single_block_feature",
            &format!(
                r#""places_block": "minecraft:stone", "enforce_placement_rules": true, "enforce_survivability_rules": true, "{key}": 1"#
            ),
        );
        let told: Vec<(String, String)> = findings(&json, &cx())
            .iter()
            .filter(|f| matches!(f.code.id(), "core/child_not_valid"))
            .map(|f| (f.location.json_path.to_string(), f.code.to_string()))
            .collect();
        assert_eq!(
            told,
            [(
                format!("minecraft:single_block_feature/{written}"),
                format!("child '{key}' not valid here.")
            )],
            "{key:?}"
        );
    }
}
