//! `scatter_feature`: the strict schema of `distribution` and the numbers it reads beyond a
//! float.

use bedrock_addon_core::diagnostic::{Kind, Phase, Severity};
use bedrock_addon_core::molang::Molang;

use crate::common::{
    BEYOND_F32, ERAS, above_info, coordinate_at, cx, doc, error_at, has_text, loads, rejects,
    scatter_doc,
};

#[test]
fn a_distribution_without_y_is_refused() {
    let json = doc(
        "1.21.10",
        "scatter_feature",
        r#""places_feature": "demo:y", "distribution": {"iterations": 1, "x": 0, "z": 0}"#,
    );
    let d = rejects(&json, &cx());
    error_at(&d, "core/required_child", "distribution/y");
    assert!(has_text(&d, "Required child y not found"));
}

#[test]
fn an_unknown_member_of_distribution_is_refused() {
    let json = doc(
        "1.21.10",
        "scatter_feature",
        r#""places_feature": "demo:y", "distribution": {"iterations": 1, "x": 0, "y": 0, "z": 0, "foo": 1}"#,
    );
    let d = rejects(&json, &cx());
    error_at(&d, "core/child_not_valid", "distribution/foo");
}

/// The schema's minimum of a coordinate's `step_size` (cereal's, not a setter's) refuses the
/// feature.
#[test]
fn a_step_size_below_its_schema_minimum_refuses_the_feature() {
    let json = doc(
        "1.21.10",
        "scatter_feature",
        r#""places_feature": "demo:y", "distribution": {"iterations": 1, "x": {"distribution": "fixed_grid", "extent": [0, 4], "step_size": 0}, "y": 0, "z": 0}"#,
    );
    let d = rejects(&json, &cx());
    assert!(d.iter().any(|f| f.code.id() == "core/outside_range"
        && f.location.json_path.to_string().ends_with("x/step_size")));
}

/// A scatter number beyond `f32` in a member read through a conversion (a coordinate, a bound
/// of its `extent`) is read as the largest finite float of its sign, and core's information
/// says so at the number, on its token, in both eras. This deliberately differs from the game:
/// the number is held clamped so that the feature can be written back.
#[test]
fn a_scatter_coordinate_beyond_f32_is_the_largest_finite_float_with_an_information() {
    for (version, base) in ERAS {
        for (members, tail, token, expected) in BEYOND_F32 {
            let what = format!("{version} {members}");
            let text = scatter_doc(version, members);
            let document = loads(&text, &cx());
            let found: Vec<_> = document
                .diagnostics()
                .iter()
                .filter(|f| f.code.id() == "core/invalid_value")
                .collect();
            assert_eq!(found.len(), 1, "{what}: {:#?}", document.diagnostics());
            let finding = found[0];
            assert_eq!(finding.severity, Severity::Info, "{what}");
            assert_eq!(finding.phase, Phase::Parse, "{what}");
            assert_eq!(
                finding.location.json_path.to_string(),
                format!("{base}/{tail}"),
                "{what}"
            );
            let span = finding.location.span.expect("the number's token");
            assert_eq!(
                &text[span.offset as usize..(span.offset + span.len) as usize],
                token,
                "{what}"
            );
            assert_eq!(above_info(document.diagnostics()).len(), 0, "{what}");
            assert_eq!(
                coordinate_at(document.value(), tail),
                Molang::Const(expected),
                "{what}"
            );
        }
    }
}

/// `iterations` is a typed Molang member: a number beyond a float is refused there.
#[test]
fn iterations_beyond_f32_is_refused() {
    for (version, _) in ERAS {
        let text = scatter_doc(version, r#""x": 0, "y": 0, "z": 0"#)
            .replace(r#""iterations": 1"#, r#""iterations": 1e39"#);
        let refused = rejects(&text, &cx());
        error_at(&refused, "core/invalid_type", "/iterations");
    }
}

#[test]
fn a_scatter_number_a_float_holds_raises_no_invalid_value() {
    for (version, _) in ERAS {
        let fits = loads(
            &scatter_doc(
                version,
                r#""x": 3e38, "y": -3e38, "z": {"distribution": "uniform", "extent": [-3e38, 3e38]}"#,
            ),
            &cx(),
        );
        assert!(
            fits.diagnostics()
                .iter()
                .all(|f| f.kind() != Kind::InvalidValue),
            "{version}: {:#?}",
            fits.diagnostics()
        );
    }
}
