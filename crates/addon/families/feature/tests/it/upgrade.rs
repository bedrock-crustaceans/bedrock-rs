//! An older feature upgraded to its type's newest shape: the steps of the chains, what each
//! leaves absent, and the upgraded value against the newest document's.

use bedrock_addon_core::document::Content;
use bedrock_addon_core::molang::Molang;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::versioning::testing::{Checks, Run, step_output};
use bedrock_addon_family_feature::history::{self, v1_13_0};
use bedrock_addon_family_feature::{Feature, PlacesBlock};
use bedrock_addon_json::Value;
use bedrock_addon_shared_scatter::{
    CoordinateEvalOrder, CoordinateRange, RandomDistribution, ScatterChance, ScatterFraction,
};
use bedrock_addon_shared_shapes::BlockDescriptor;

use crate::common::{
    ENFORCE, NESTED_LAYOUT, ROOT_LAYOUT, cx, doc, fixture, loads, scatter, single_block,
};

/// The JSON at `path` (`/`-separated) of `value`.
fn at<'a>(value: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('/')
        .try_fold(value, |v, key| v.as_object().and_then(|o| o.get(key)))
}

fn input(json: &str) -> Value {
    bedrock_addon_json::from_str_jsonc(json).unwrap()
}

/// The text of a Molang expression value.
fn expression(value: &Molang) -> &str {
    match value {
        Molang::Expr(source) => source.as_str(),
        other => panic!("not an expression: {other:?}"),
    }
}

#[test]
fn the_scatter_step_inserts_no_parameter_the_file_does_not_have() {
    let out = step_output::<v1_13_0::ScatterFeature>(
        &input(
            r#"{"description": {"identifier": "demo:x"}, "places_feature": "demo:y", "iterations": 1, "x": 0, "y": 0, "z": 0}"#,
        ),
        Run::default(),
        &Checks::default(),
    )
    .expect("the step runs");
    for member in ["scatter_chance", "coordinate_eval_order"] {
        assert_eq!(
            at(&out.payload, &format!("distribution/{member}")),
            None,
            "{member}"
        );
    }
    assert!(
        at(&out.payload, "places_feature").is_some(),
        "places_feature left the root"
    );
}

#[test]
fn the_snap_to_surface_step_inserts_no_allow_non_air_placement() {
    let out = step_output::<v1_13_0::SnapToSurfaceFeature>(
        &input(
            r#"{"description": {"identifier": "demo:x"}, "feature_to_snap": "demo:y", "vertical_search_range": 4}"#,
        ),
        Run::default(),
        &Checks::default(),
    )
    .expect("the step runs");
    assert_eq!(at(&out.payload, "allow_non_air_placement"), None);
    assert!(
        at(&out.payload, "search_range").is_some(),
        "vertical_search_range was not renamed"
    );
}

#[test]
fn a_1_13_0_scatter_feature_s_root_parameters_move_into_distribution() {
    let document = loads(&fixture("scatter_1_13_0.json"), &cx());
    assert!(document.version().upgraded);
    let Feature::Scatter(feature) = document.value() else {
        panic!("not a scatter feature");
    };
    assert_eq!(feature.places_feature.as_str(), "demo:flower");
    assert_eq!(feature.project_input_to_floor, Some(true));
    let distribution = &feature.distribution;
    assert_eq!(expression(&distribution.iterations), "math.random(1, 3)");
    assert_eq!(
        distribution.scatter_chance,
        Some(ScatterChance::Fraction(ScatterFraction {
            numerator: 1,
            denominator: 4
        }))
    );
    assert_eq!(
        distribution.coordinate_eval_order,
        Some(CoordinateEvalOrder::Zyx)
    );
    let Some(CoordinateRange::Single(x)) = &distribution.x else {
        panic!("x is not an expression");
    };
    assert_eq!(expression(x), "v.originx + 2");
    let Some(CoordinateRange::Object(y)) = &distribution.y else {
        panic!("y is not a range");
    };
    assert_eq!(y.distribution, RandomDistribution::Uniform);
    assert_eq!(y.extent, [Molang::Const(0.0), Molang::Const(15.0)]);
    let Some(CoordinateRange::Object(z)) = &distribution.z else {
        panic!("z is not a range");
    };
    assert_eq!(z.distribution, RandomDistribution::Gaussian);
}

#[test]
fn a_scatter_chance_expression_moves_into_distribution() {
    let json = doc(
        "1.13.0",
        "scatter_feature",
        r#""places_feature": "demo:y", "iterations": 2, "scatter_chance": "50 * 0.5", "x": 0, "y": 0, "z": 0"#,
    );
    let feature = scatter(&json);
    let Some(ScatterChance::Percent(chance)) = &feature.distribution.scatter_chance else {
        panic!("not a percentage");
    };
    assert_eq!(expression(chance), "50 * 0.5");
    assert_eq!(feature.distribution.iterations, Molang::Const(2.0));
}

#[test]
fn a_1_21_0_scatter_feature_upgrades_to_the_value_of_its_1_21_10_form() {
    let old = loads(&doc("1.21.0", "scatter_feature", ROOT_LAYOUT), &cx());
    assert!(old.version().upgraded);
    let new = loads(&doc("1.21.10", "scatter_feature", NESTED_LAYOUT), &cx());
    assert!(!new.version().upgraded);
    assert_eq!(old.value(), new.value());
}

#[test]
fn vertical_search_range_is_read_as_search_range() {
    let old = doc(
        "1.26.20",
        "snap_to_surface_feature",
        r#""feature_to_snap": "demo:y", "vertical_search_range": 12"#,
    );
    let Feature::SnapToSurface(feature) = loads(&old, &cx()).into_value() else {
        panic!("not a snap feature");
    };
    assert_eq!(feature.search_range.0, 12);
}

/// The step keeps a 1.21.30 `{tags}` descriptor and adds no member: the document's empty
/// `diagonal` set is an absent member.
#[test]
fn the_single_block_step_keeps_a_tags_descriptor_and_adds_no_members() {
    let json = doc(
        "1.21.30",
        "single_block_feature",
        &format!(
            r#"{ENFORCE}, "places_block": {{"tags": "q.any_tag('stone')"}}, "may_attach_to": {{"top": "minecraft:stone"}}"#
        ),
    );
    let feature = single_block(&json);
    let Some(PlacesBlock::Descriptor(BlockDescriptor::Tags { tags, .. })) = &feature.places_block
    else {
        panic!("not a tags descriptor: {:?}", feature.places_block);
    };
    assert_eq!(tags.as_str(), "q.any_tag('stone')");
    let attach = feature.may_attach_to.as_ref().unwrap();
    assert_eq!(attach.diagonal, None);
    assert_eq!(feature.may_not_attach_to, None);
    assert_eq!(feature.randomize_rotation, None);
    assert!(!feature.randomizes_rotation());
}

#[test]
fn upgrading_the_history_path_gives_the_parsed_feature() {
    let json = fixture("scatter_1_13_0.json");
    let path = PackPath::from_static("features/scatter.json");
    let as_written = Feature::parse_as_written(&path, json.as_bytes(), &cx()).unwrap();
    let upgraded = history::upgrade(as_written, &cx()).unwrap();
    let parsed = Feature::parse(&path, json.as_bytes(), &cx()).unwrap();
    assert_eq!(upgraded.value(), parsed.value());
    assert_eq!(upgraded.version().parsed_as, parsed.version().parsed_as);
}
