//! `single_block_feature`: the 1.21.40 schema, its `places_block` forms and the constructor's
//! defaults.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_feature::PlacesBlock;

use crate::common::{ENFORCE, cocoa_aged, cx, doc, error_at, loads, rejects, single_block};

#[test]
fn enforce_placement_rules_is_required() {
    let json = doc(
        "1.21.40",
        "single_block_feature",
        r#""enforce_survivability_rules": true, "places_block": "minecraft:stone""#,
    );
    let d = rejects(&json, &cx());
    error_at(&d, "core/required_child", "enforce_placement_rules");
}

#[test]
fn places_block_is_not_required() {
    let feature = single_block(&doc("1.21.40", "single_block_feature", ENFORCE));
    assert_eq!(feature.places_block, None);
    let feature = single_block(&doc("1.13.0", "single_block_feature", ENFORCE));
    assert_eq!(feature.places_block, None);
}

#[test]
fn min_sides_must_attach_above_4_is_out_of_range() {
    let json = doc(
        "1.21.40",
        "single_block_feature",
        &format!(r#"{ENFORCE}, "may_attach_to": {{"min_sides_must_attach": 5}}"#),
    );
    let d = rejects(&json, &cx());
    error_at(
        &d,
        "core/outside_range",
        "may_attach_to/min_sides_must_attach",
    );
}

#[test]
fn a_weighted_places_block_is_read_at_1_21_40() {
    let weighted = single_block(&doc(
        "1.21.40",
        "single_block_feature",
        &format!(
            r#"{ENFORCE}, "places_block": [{{"block": "minecraft:stone", "weight": 2.5}}, {{"block": {{"name": "minecraft:dirt"}}, "weight": 1}}]"#
        ),
    ));
    let Some(PlacesBlock::Weighted(entries)) = &weighted.places_block else {
        panic!("not weighted");
    };
    assert_eq!(entries.len(), 2);
    assert!((entries[0].weight - 2.5).abs() < f32::EPSILON);
    assert_eq!(entries[1].block.name.as_str(), "minecraft:dirt");
}

#[test]
fn a_specifier_places_block_is_read_at_1_21_40() {
    let specifier = single_block(&doc(
        "1.21.40",
        "single_block_feature",
        &format!(
            r#"{ENFORCE}, "places_block": {{"name": "minecraft:stone", "states": {{"stone_type": "granite"}}}}"#
        ),
    ));
    let Some(PlacesBlock::Specifier(block)) = &specifier.places_block else {
        panic!("not a specifier");
    };
    assert_eq!(block.name.as_str(), "minecraft:stone");
}

/// A specifier has no tag form: the option matches no shape.
#[test]
fn a_tags_places_block_is_refused_at_1_21_40() {
    let json = doc(
        "1.21.40",
        "single_block_feature",
        &format!(r#"{ENFORCE}, "places_block": {{"tags": "q.any_tag('stone')"}}"#),
    );
    let d = rejects(&json, &cx());
    error_at(&d, "core/invalid_type", "places_block");
}

#[test]
fn an_empty_may_attach_to_has_the_constructor_defaults() {
    let feature = single_block(&doc(
        "1.21.40",
        "single_block_feature",
        &format!(r#"{ENFORCE}, "may_attach_to": {{}}"#),
    ));
    let attach = feature.may_attach_to.as_ref().unwrap();
    assert_eq!(attach.min_sides(), 4);
    assert!(attach.rotates());
    assert!(!feature.randomizes_rotation());
}

/// A descriptor keeps a state's value as written; a number no double holds is the largest
/// finite double there, with an information at the number.
#[test]
fn a_state_value_no_double_holds_is_the_largest_finite_double_with_an_information() {
    for number in ["1e999", "-1e999"] {
        let document = loads(&cocoa_aged(number), &cx());
        let at = "minecraft:single_block_feature/places_block/states/age";
        let told: Vec<_> = document
            .diagnostics()
            .iter()
            .filter(|f| f.location.json_path.to_string() == at)
            .map(|f| (f.code.id(), f.severity))
            .collect();
        assert_eq!(told, [("core/invalid_value", Severity::Info)], "{number}");
    }
}

#[test]
fn the_largest_double_as_a_state_value_raises_nothing() {
    let document = loads(&cocoa_aged("1.7976931348623157e308"), &cx());
    assert!(
        document.diagnostics().iter().all(|f| !f
            .location
            .json_path
            .to_string()
            .ends_with("states/age")),
        "{:?}",
        document.diagnostics()
    );
}
