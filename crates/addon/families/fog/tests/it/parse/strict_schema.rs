//! The strict schema a document below 1.26.20 is read by: unknown and missing members, the
//! render distance type, the identifier, the members' types and the order they are read in.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_fog::DistanceType;

use crate::common::{
    AIR, air, air_of, count, density, doc, expect, expect_at, lines, loaded, named, pack, parse,
    refused, rejected,
};

/// A 1.21.90 document whose air `render_distance_type` is `kind`.
fn render_distance_type(kind: &str) -> String {
    doc(
        "1.21.90",
        &air(&AIR.replace("\"render\"", &format!("\"{kind}\""))),
    )
}

#[test]
fn an_unknown_member_is_refused_below_1_26_20() {
    let d = rejected(parse(
        &doc("1.21.90", &air(&format!(r#"{AIR}, "fog_density": 1"#))),
        &pack(),
    ));
    expect_at(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'fog_density' not valid here.",
        "minecraft:fog_settings/distance/air/fog_density",
    );
    refused(&d);
}

#[test]
fn an_unknown_member_is_refused_at_every_depth_below_1_26_20() {
    for members in [
        r#""nope": 1"#.to_owned(),
        r#""distance": {"sky": {}}"#.to_owned(),
        r#""volumetric": {"nope": {}}"#.to_owned(),
        density(r#""max_density": 0.1, "nope": 1"#),
        r#""volumetric": {"media_coefficients": {"lava": {}}}"#.to_owned(),
        r#""volumetric": {"henyey_greenstein_g": {"lava": {}}}"#.to_owned(),
    ] {
        let d = rejected(parse(&doc("1.21.90", &members), &pack()));
        assert_eq!(
            count(&d, "core/child_not_valid", Severity::Error),
            1,
            "{members}: {:?}",
            lines(&d)
        );
        refused(&d);
    }
}

#[test]
fn an_unknown_member_of_the_description_is_refused_below_1_26_20() {
    let d = rejected(parse(
        &doc("1.21.90", "").replace(
            r#""identifier": "demo:fog""#,
            r#""identifier": "demo:fog", "x": 1"#,
        ),
        &pack(),
    ));
    expect(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'x' not valid here.",
    );
}

#[test]
fn a_distance_setting_missing_a_member_is_refused_below_1_26_20() {
    for (member, name) in [
        (
            r#""render_distance_type": "render""#,
            "render_distance_type",
        ),
        (r#""fog_start": 0.9, "#, "fog_start"),
        (r#""fog_end": 1.0, "#, "fog_end"),
        (r##""fog_color": "#ABD2FF", "##, "fog_color"),
    ] {
        let without = AIR.replace(member, "");
        let without = without.trim_end_matches([',', ' ']);
        let d = rejected(parse(&doc("1.21.90", &air(without)), &pack()));
        expect_at(
            &d,
            "core/required_child",
            Severity::Error,
            &format!("Required child {name} not found"),
            "minecraft:fog_settings/distance/air",
        );
        refused(&d);
    }
}

#[test]
fn a_volumetric_or_transition_setting_missing_a_member_is_refused_below_1_26_20() {
    for (members, name) in [
        (density(r#""uniform": true"#), "max_density"),
        (
            r#""volumetric": {"media_coefficients": {"air": {"scattering": [0, 0, 0]}}}"#
                .to_owned(),
            "absorption",
        ),
        (
            r#""volumetric": {"media_coefficients": {"air": {"absorption": [0, 0, 0]}}}"#
                .to_owned(),
            "scattering",
        ),
        (
            r#""volumetric": {"henyey_greenstein_g": {"air": {}}}"#.to_owned(),
            "henyey_greenstein_g",
        ),
        (
            format!(
                r#""distance": {{"water": {{{AIR}, "transition_fog": {{"init_fog": {{{AIR}}}, "min_percent": 0.2, "mid_seconds": 2, "mid_percent": 0.5}}}}}}"#
            ),
            "max_seconds",
        ),
        (
            format!(
                r#""distance": {{"water": {{{AIR}, "transition_fog": {{"min_percent": 0.2, "mid_seconds": 2, "mid_percent": 0.5, "max_seconds": 4}}}}}}"#
            ),
            "init_fog",
        ),
    ] {
        let d = rejected(parse(&doc("1.21.90", &members), &pack()));
        expect(
            &d,
            "core/required_child",
            Severity::Error,
            &format!("Required child {name} not found"),
        );
    }
}

#[test]
fn a_render_distance_type_other_than_fixed_or_render_is_refused_below_1_26_20() {
    for kind in ["dynamic", "prerender", "render ", ""] {
        let d = rejected(parse(&render_distance_type(kind), &pack()));
        expect_at(
            &d,
            "core/not_allowed_regex",
            Severity::Error,
            &format!(
                "Value '{kind}' not allowed.  Must match at least one of the following regex patterns: fixed or render"
            ),
            "minecraft:fog_settings/distance/air/render_distance_type",
        );
        refused(&d);
    }
}

#[test]
fn a_render_distance_type_is_read_in_any_case_below_1_26_20() {
    for (kind, expected) in [
        ("Render", DistanceType::Render),
        ("FIXED", DistanceType::Fixed),
    ] {
        let document = loaded(parse(&render_distance_type(kind), &pack()));
        assert_eq!(air_of(&document).render_distance_type, Some(expected));
    }
}

#[test]
fn an_identifier_that_is_not_a_namespace_and_a_name_is_refused_below_1_26_20() {
    for identifier in [
        "myfog",
        ":fog",
        "demo:",
        "demo:fog:x",
        "demo fog:x",
        "de-mo:fog",
    ] {
        let d = rejected(parse(&named("1.21.90", identifier, ""), &pack()));
        assert!(
            d.iter().any(|f| f.code.id() == "core/invalid_value"
                && f.severity == Severity::Error
                && f.location.json_path.to_string()
                    == "minecraft:fog_settings/description/identifier"),
            "{identifier}: {:?}",
            lines(&d)
        );
        refused(&d);
    }
}

/// The match is on the lower-cased text; `.` and `_` are name characters.
#[test]
fn an_identifier_is_matched_lower_cased_with_dots_and_underscores_below_1_26_20() {
    for identifier in ["Demo:Fog", "de.mo:f_og9"] {
        let document = loaded(parse(&named("1.21.90", identifier, ""), &pack()));
        assert_eq!(document.description.identifier.as_str(), identifier);
    }
}

#[test]
fn a_member_of_the_wrong_type_is_refused_below_1_26_20() {
    for members in [
        r#""distance": []"#.to_owned(),
        r#""distance": {"air": 1}"#.to_owned(),
        air(&AIR.replace("0.9", "\"0.9\"")),
        air(&AIR.replace("\"render\"", "1")),
        r#""volumetric": 1"#.to_owned(),
        density(r#""max_density": 0.1, "uniform": 1"#),
        density(r#""max_density": true"#),
        r#""volumetric": {"density": {"air": []}}"#.to_owned(),
        r#""volumetric": {"media_coefficients": {"air": 1}}"#.to_owned(),
        r#""volumetric": {"henyey_greenstein_g": {"air": 1}}"#.to_owned(),
    ] {
        let d = rejected(parse(&doc("1.21.90", &members), &pack()));
        assert!(
            d.iter().any(|f| f.code.id() == "core/unknown_child_option"
                && f.code
                    .to_string()
                    .starts_with("unknown child schema option type.  Allowed types: ")),
            "{members}: {:?}",
            lines(&d)
        );
        refused(&d);
    }
}

/// Below 1.26.20 the members of an object are read in the sorted order of their keys
/// (jsoncpp's `std::map`), not in the file's: the findings follow that order.
#[test]
fn members_are_read_in_sorted_key_order_below_1_26_20() {
    let members = air(
        r##""render_distance_type": 7, "fog_start": "a", "fog_end": 1.0, "fog_color": "#ABD2FF""##,
    );
    let d = rejected(parse(&doc("1.21.90", &members), &pack()));
    let told: Vec<_> = d
        .iter()
        .filter(|f| f.code.id() == "core/unknown_child_option")
        .map(|f| f.location.json_path.to_string())
        .collect();
    assert_eq!(
        told,
        [
            "minecraft:fog_settings/distance/air/fog_start",
            "minecraft:fog_settings/distance/air/render_distance_type"
        ],
        "{:?}",
        lines(&d)
    );
}

/// Below 1.26.20 a number a float does not hold is read with a lossy-conversion information
/// at the number.
#[test]
fn a_float_that_narrows_is_noted_as_lossy_below_1_26_20() {
    let members = air(&AIR.replace("0.9", "0.123456789012"));
    let document = loaded(parse(&doc("1.21.90", &members), &pack()));
    let told: Vec<_> = document
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() == "core/lossy_conversion")
        .map(|f| (f.severity, f.location.json_path.to_string()))
        .collect();
    assert_eq!(
        told,
        [(
            Severity::Info,
            "minecraft:fog_settings/distance/air/fog_start".to_owned()
        )],
        "{:?}",
        lines(document.diagnostics())
    );
}
