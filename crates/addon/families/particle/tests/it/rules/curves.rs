//! The curves: the node count of each kind, a chain node's members, a curve of a type the game
//! does not know, and the legacy curve reader's lines.

use bedrock_addon_family_particle::Curve;

use crate::common::{CEREAL, LEGACY, dropped, effect_with, findings, found, loaded, number};

/// The node counts a kind takes, at 1.10.0: four for a bezier, four to 100 for a Catmull-Rom,
/// one to 100 for a linear curve.
#[test]
fn a_legacy_curve_has_the_node_count_of_its_kind() {
    let nodes = |count: usize| vec!["0"; count].join(", ");
    let curve = |kind: &str, count: usize| {
        effect_with(
            LEGACY,
            &format!(
                r#""curves": {{"variable.c": {{"type": "{kind}", "input": 0, "nodes": [{}]}}}}"#,
                nodes(count)
            ),
        )
    };
    let line = "Error particle_effect/curves/variable.c/nodes particle/curve_node_count: Invalid number of control nodes in curve!  Defaulting curve to 0.0";
    for (kind, count) in [("bezier", 3), ("catmull_rom", 3), ("linear", 101)] {
        let effect = loaded(&curve(kind, count));
        assert_eq!(findings(effect.diagnostics()), [line], "{kind} {count}");
    }
    // Both ends of each range.
    for (kind, count) in [
        ("bezier", 4),
        ("catmull_rom", 4),
        ("catmull_rom", 100),
        ("linear", 1),
        ("linear", 100),
    ] {
        let effect = loaded(&curve(kind, count));
        assert_eq!(
            findings(effect.diagnostics()),
            [] as [&str; 0],
            "{kind} {count}"
        );
    }
    for (kind, count) in [("bezier", 5), ("catmull_rom", 101), ("linear", 0)] {
        let effect = loaded(&curve(kind, count));
        assert_eq!(findings(effect.diagnostics()), [line], "{kind} {count}");
    }
}

/// The 1.20.80 conversion keeps the nodes it was given and appends the least number of zero
/// nodes, with the node-count line.
#[test]
fn a_1_20_80_curve_of_too_few_nodes_keeps_them_and_pads_them_with_zeros() {
    let bezier = loaded(&effect_with(
        CEREAL,
        r#""curves": {"variable.c": {"type": "bezier", "input": 0, "nodes": [1, 2, 3]}}"#,
    ));
    assert_eq!(
        findings(bezier.diagnostics()),
        [
            "Error particle_effect/curves/variable.c/nodes particle/curve_node_count: Invalid number of control nodes in curve!  Defaulting curve to 0.0"
        ]
    );
    let Some(Curve::Simple(curve)) = bezier.curves.as_ref().unwrap().get("variable.c") else {
        panic!();
    };
    assert_eq!(curve.nodes, [number(1.0), number(2.0), number(3.0)]);
    assert_eq!(
        curve.effective_nodes(),
        [1.0, 2.0, 3.0, 0.0, 0.0, 0.0, 0.0].map(number)
    );
}

/// A chain node needs a value and a slope on both sides: `value` and `slope` say both, a
/// `left_` and a `right_` member say one each.
#[test]
fn a_chain_node_needs_a_value_and_a_slope_on_both_sides() {
    let node = |members: &str| {
        effect_with(
            CEREAL,
            &format!(
                r#""curves": {{"variable.c": {{"type": "bezier_chain", "input": 0, "nodes": {{"0.5": {{{members}}}}}}}}}"#
            ),
        )
    };
    let at = "particle_effect/curves/variable.c/nodes/0.5";
    let value = format!(
        "Error {at} particle/chain_value: Particle curve bezier chain node is missing required value field"
    );
    let slope = format!(
        "Error {at} particle/chain_slope: Particle curve bezier chain node is missing required slope field"
    );
    for (members, expected) in [
        (r#""value": 1, "slope": 0"#, vec![]),
        (
            r#""left_value": 1, "right_value": 2, "left_slope": 0, "right_slope": 1"#,
            vec![],
        ),
        (r#""value": 1, "left_slope": 0, "right_slope": 1"#, vec![]),
        (r#""left_value": 1, "slope": 0"#, vec![&value]),
        (r#""right_value": 1, "slope": 0"#, vec![&value]),
        (r#""value": 1, "left_slope": 0"#, vec![&slope]),
        (r#""value": 1, "right_slope": 0"#, vec![&slope]),
        ("", vec![&value, &slope]),
    ] {
        assert_eq!(
            found(&node(members)).iter().collect::<Vec<_>>(),
            expected,
            "{members}"
        );
    }
}

/// A curve of a type the game does not know is left out with the game's line, in both eras;
/// the curve goes with its `input` and `nodes`, noted where it is.
#[test]
fn a_curve_of_an_unknown_type_is_left_out_in_both_eras() {
    for version in [LEGACY, CEREAL] {
        let effect = loaded(&effect_with(
            version,
            r#""curves": {"variable.a": {"type": "spiral", "input": 0, "nodes": [0]}, "variable.b": {"type": "linear", "input": 0, "nodes": [0]}}"#,
        ));
        assert_eq!(
            findings(effect.diagnostics()),
            [
                "Error particle_effect/curves/variable.a/type particle/curve_type: Particle effect curve has invalid type",
                "Info particle_effect/curves/variable.a core/dropped_field: field dropped",
            ],
            "{version}"
        );
        let names: Vec<_> = effect.curves.as_ref().unwrap().keys().collect();
        assert_eq!(names, ["variable.b"], "{version}");
    }
}

/// The type is matched case-sensitively: `Linear` is no type the game knows.
#[test]
fn the_curve_type_is_matched_case_sensitively() {
    let upper = effect_with(
        CEREAL,
        r#""curves": {"variable.a": {"type": "Linear", "input": 0, "nodes": [0]}}"#,
    );
    // The line at `type` and the note at the curve.
    assert_eq!(
        found(&upper),
        [
            "Error particle_effect/curves/variable.a/type particle/curve_type: Particle effect curve has invalid type",
            "Info particle_effect/curves/variable.a core/dropped_field: field dropped",
        ]
    );
}

/// A legacy document of `curves`.
fn legacy_curves(entries: &str) -> String {
    effect_with(LEGACY, &format!(r#""curves": {entries}"#))
}

#[test]
fn a_legacy_curves_member_that_is_no_object_is_told() {
    let at = "particle_effect/curves";
    assert_eq!(
        found(&legacy_curves("1")),
        [format!(
            "Error {at} particle/no_curves: No curves found in curves section!"
        )]
    );
    assert_eq!(loaded(&legacy_curves("1")).curves, None);
}

/// The legacy curve reader's line for each curve it leaves out; a curve that is an object goes
/// whole, noted where it is.
#[test]
fn the_legacy_curve_reader_tells_each_curve_it_leaves_out() {
    let at = "particle_effect/curves";
    for (entries, expected) in [
        (
            r#"{"": {"type": "linear", "input": 0, "nodes": [0]}}"#,
            format!(
                "Error {at}/ particle/curve_without_name: Attempting to extract a curve with an empty name!"
            ),
        ),
        (
            r#"{"variable.c": 1}"#,
            format!(
                "Error {at}/variable.c particle/curve_no_data: Particle effect curve has no valid data!"
            ),
        ),
        (
            r#"{"variable.c": {"input": 0, "nodes": [0]}}"#,
            format!(
                "Error {at}/variable.c/type particle/curve_type: Particle effect curve has invalid type"
            ),
        ),
        (
            r#"{"variable.c": {"type": 7, "input": 0, "nodes": [0]}}"#,
            format!(
                "Error {at}/variable.c/type particle/curve_type: Particle effect curve has invalid type"
            ),
        ),
        (
            r#"{"variable.c": {"type": "linear", "input": 0, "nodes": 1}}"#,
            format!(
                "Error {at}/variable.c/nodes particle/curve_nodes: Particle curve declared with invalid nodes array"
            ),
        ),
        (
            r#"{"variable.c": {"type": "linear", "input": 0}}"#,
            format!(
                "Error {at}/variable.c/nodes particle/curve_nodes: Particle curve declared with invalid nodes array"
            ),
        ),
        (
            r#"{"variable.c": {"type": "bezier_chain", "input": 0, "nodes": []}}"#,
            format!(
                "Error {at}/variable.c/nodes particle/curve_node_data: Particle curve declared with invalid node data"
            ),
        ),
    ] {
        let effect = loaded(&legacy_curves(entries));
        let mut lines = vec![expected];
        if entries.contains(r#""variable.c": {"#) {
            lines.push(format!(
                "Info {at}/variable.c core/dropped_field: field dropped"
            ));
        }
        assert_eq!(findings(effect.diagnostics()), lines, "{entries}");
        assert_eq!(
            effect.curves.as_ref().map(indexmap::IndexMap::len),
            Some(0),
            "{entries}"
        );
    }
}

/// A chain node that is no object is left out of its curve.
#[test]
fn a_legacy_chain_node_that_is_no_object_is_left_out_of_its_curve() {
    let effect = loaded(&legacy_curves(
        r#"{"variable.c": {"type": "bezier_chain", "input": 0, "nodes": {"0": 1, "1": {"value": 0, "slope": 0}}}}"#,
    ));
    assert_eq!(
        findings(effect.diagnostics()),
        [
            "Error particle_effect/curves/variable.c/nodes/0 particle/curve_node_data: Particle curve declared with invalid node data"
        ]
    );
}

/// A curve that is not made for its `type` or its `nodes` goes with every member it has. The
/// line is at the one member (which the file may not have); the curve is noted where it is.
/// One that is read says nothing.
#[test]
fn a_curve_that_goes_whole_for_one_member_is_noted_where_it_is() {
    let curves = r#""curves": {"variable.no_type": {"input": "v.particle_age", "horizontal_range": 2, "nodes": [0, 1]}, "variable.kind": {"type": "zigzag", "input": "v.particle_age", "nodes": [0, 1]}, "variable.typed": {"type": 7, "input": "v.particle_age", "nodes": [0, 1]}, "variable.nodes": {"type": "linear", "input": "v.particle_age", "nodes": {"a": 1}}, "variable.chain": {"type": "bezier_chain", "input": "v.particle_age", "nodes": [0, 1]}, "variable.good": {"type": "linear", "input": "v.particle_age", "horizontal_range": 2, "nodes": [0, 1]}}"#;
    assert_eq!(
        dropped(&effect_with(LEGACY, curves)),
        [
            "Info particle_effect/curves/variable.no_type",
            "Info particle_effect/curves/variable.kind",
            "Info particle_effect/curves/variable.typed",
            "Info particle_effect/curves/variable.nodes",
            "Info particle_effect/curves/variable.chain",
        ],
        "a curve that is not made is not told at the curve"
    );
    // The 1.20.80 conversion leaves a curve of an unknown type out with the same note.
    assert_eq!(
        dropped(&effect_with(
            CEREAL,
            r#""curves": {"variable.kind": {"type": "zigzag", "input": "v.particle_age", "nodes": [0, 1]}}"#
        )),
        ["Info particle_effect/curves/variable.kind"]
    );
}
