//! The range of each number: at 1.26.20 a value outside it is an invalid value, below 1.26.20
//! the strict schema's "outside valid range"; either refuses the document.

use bedrock_addon_core::diagnostic::Severity;

use crate::common::{
    AIR, air, count, density, doc, expect, expect_at, latest, lines, loaded, pack, parse, refused,
    rejected, transition,
};

/// The strict schema's range of a distance or a number of seconds, `[0, f32::MAX]`.
const POSITIVE: &str =
    "outside valid range [0.000000, 340282346638528859811704183484516925440.000000]";

#[test]
fn a_value_outside_its_range_is_one_invalid_value_at_1_26_20() {
    for (members, at) in [
        (
            transition(r#""min_percent": 1.2"#),
            "distance/water/transition_fog/min_percent",
        ),
        (
            transition(r#""min_percent": -0.1"#),
            "distance/water/transition_fog/min_percent",
        ),
        (
            transition(r#""mid_percent": 1.2"#),
            "distance/water/transition_fog/mid_percent",
        ),
        (
            transition(r#""mid_seconds": -1"#),
            "distance/water/transition_fog/mid_seconds",
        ),
        (
            r#""volumetric": {"henyey_greenstein_g": {"air": {"henyey_greenstein_g": -1.5}}}"#
                .to_owned(),
            "volumetric/henyey_greenstein_g/air/henyey_greenstein_g",
        ),
        (
            r#""volumetric": {"henyey_greenstein_g": {"water": {"henyey_greenstein_g": 1.5}}}"#
                .to_owned(),
            "volumetric/henyey_greenstein_g/water/henyey_greenstein_g",
        ),
        (
            density(r#""zero_density_height": 320.5, "max_density_height": 0"#),
            "volumetric/density/air/zero_density_height",
        ),
        (
            density(r#""zero_density_height": 0, "max_density_height": -64.5"#),
            "volumetric/density/air/max_density_height",
        ),
        (
            density(r#""uniform": true, "max_density": 1.01"#),
            "volumetric/density/air/max_density",
        ),
        (air(r#""fog_end": -0.5"#), "distance/air/fog_end"),
    ] {
        let d = rejected(parse(&latest(&members), &pack()));
        let errors: Vec<_> = d
            .iter()
            .filter(|f| f.severity == Severity::Error && f.code.id() == "core/invalid_value")
            .collect();
        assert_eq!(errors.len(), 1, "{members}: {:?}", lines(&d));
        assert_eq!(
            errors[0].location.json_path.to_string(),
            format!("minecraft:fog_settings/{at}"),
            "{members}"
        );
        refused(&d);
    }
}

#[test]
fn the_ends_of_each_range_are_inside_at_1_26_20() {
    for members in [
        transition(r#""min_percent": 0, "mid_percent": 1"#),
        r#""volumetric": {"henyey_greenstein_g": {"air": {"henyey_greenstein_g": -1}, "water": {"henyey_greenstein_g": 1}}}"#.to_owned(),
        density(r#""zero_density_height": 320, "max_density_height": -64, "max_density": 1"#),
        density(r#""uniform": true, "max_density": 0"#),
        air(r#""fog_end": 0"#),
    ] {
        loaded(parse(&latest(&members), &pack()));
    }
}

/// A 1.26.20 document whose `init_fog` ends at `end`.
fn init_fog_ending_at(end: &str) -> String {
    latest(&format!(
        r#""distance": {{"water": {{"transition_fog": {{"init_fog": {{"fog_end": {end}}}}}}}}}"#
    ))
}

/// The `fog_end` of `init_fog` is at least 0 like that of every distance setting; the setting
/// itself is not named in the finding, the document is refused.
#[test]
fn a_negative_fog_end_of_init_fog_is_one_invalid_value() {
    let d = rejected(parse(&init_fog_ending_at("-5"), &pack()));
    let errors: Vec<(&str, String)> = d
        .iter()
        .filter(|f| f.severity >= Severity::Error && f.code.id() != "fog/failed_to_validate")
        .map(|f| (f.code.id(), f.location.json_path.to_string()))
        .collect();
    assert_eq!(
        errors,
        [(
            "core/invalid_value",
            "minecraft:fog_settings/distance/water/transition_fog/init_fog/fog_end".to_owned()
        )],
        "{:?}",
        lines(&d)
    );
    refused(&d);
}

#[test]
fn a_zero_fog_end_of_init_fog_loads() {
    let document = loaded(parse(&init_fog_ending_at("0"), &pack()));
    assert!(document.diagnostics().is_empty());
}

#[test]
fn a_keyframe_value_outside_the_member_s_range_is_one_invalid_value() {
    let members = density(r#""uniform": true, "max_density": {"0": 1.5}"#);
    let d = rejected(parse(&latest(&members), &pack()));
    assert_eq!(
        count(&d, "core/invalid_value", Severity::Error),
        1,
        "{members}: {:?}",
        lines(&d)
    );
}

#[test]
fn a_value_outside_its_range_is_refused_below_1_26_20() {
    let d = rejected(parse(
        &doc("1.21.90", &density(r#""max_density": 1.5"#)),
        &pack(),
    ));
    expect_at(
        &d,
        "core/outside_range",
        Severity::Error,
        "Value '1.500000' outside valid range [0.000000, 1.000000]",
        "minecraft:fog_settings/volumetric/density/air/max_density",
    );
    refused(&d);
}

/// Both ends of every [0, 1] and [-1, 1] range are inside, a step beyond is not (`uniform`
/// keeps the height rules out of the way).
#[test]
fn the_ends_of_each_unit_range_are_inside_below_1_26_20() {
    for (members, ok) in [
        (density(r#""max_density": 1, "uniform": true"#), true),
        (density(r#""max_density": 0, "uniform": true"#), true),
        (density(r#""max_density": -0.01, "uniform": true"#), false),
        (
            r#""volumetric": {"henyey_greenstein_g": {"air": {"henyey_greenstein_g": -1}}}"#
                .to_owned(),
            true,
        ),
        (
            r#""volumetric": {"henyey_greenstein_g": {"air": {"henyey_greenstein_g": 1}}}"#
                .to_owned(),
            true,
        ),
        (
            r#""volumetric": {"henyey_greenstein_g": {"air": {"henyey_greenstein_g": 1.01}}}"#
                .to_owned(),
            false,
        ),
        (
            r#""volumetric": {"henyey_greenstein_g": {"water": {"henyey_greenstein_g": -1.01}}}"#
                .to_owned(),
            false,
        ),
    ] {
        let result = parse(&doc("1.21.90", &members), &pack());
        assert_eq!(result.is_ok(), ok, "{members}");
    }
    let percent = |min: &str, mid: &str| {
        format!(
            r#""distance": {{"water": {{{AIR}, "transition_fog": {{"init_fog": {{{AIR}}}, "min_percent": {min}, "mid_seconds": 2, "mid_percent": {mid}, "max_seconds": 4}}}}}}"#
        )
    };
    for (min, mid, ok) in [
        ("0", "1", true),
        ("1", "0", true),
        ("1.1", "0.5", false),
        ("0.5", "-0.1", false),
    ] {
        let result = parse(&doc("1.21.90", &percent(min, mid)), &pack());
        assert_eq!(result.is_ok(), ok, "{min} {mid}");
    }
}

/// A water transition below 1.26.20 whose `init_fog` ends at `init_end`, with the seconds given.
fn seconds_and_init_end(init_end: &str, mid: &str, max: &str) -> String {
    // The init fog starts at 0, so that an end of 0 keeps `fog_end` at or above `fog_start`.
    let init = AIR
        .replace("\"fog_end\": 1.0", &format!("\"fog_end\": {init_end}"))
        .replace("\"fog_start\": 0.9", "\"fog_start\": 0");
    format!(
        r#""distance": {{"water": {{{AIR}, "transition_fog": {{"init_fog": {{{init}}}, "min_percent": 0.2, "mid_seconds": {mid}, "mid_percent": 0.5, "max_seconds": {max}}}}}}}"#
    )
}

/// `mid_seconds` and `max_seconds` have a minimum of 0, and so has the `fog_end` of
/// `init_fog`, like that of every distance setting.
#[test]
fn negative_seconds_and_a_negative_init_fog_end_are_out_of_range_below_1_26_20() {
    for version in ["1.16.100", "1.21.0", "1.21.90"] {
        for (init_end, mid, max, member, value) in [
            ("1.0", "2", "-1", "max_seconds", "-1.000000"),
            ("1.0", "-0.5", "4", "mid_seconds", "-0.500000"),
            ("-5", "2", "4", "init_fog/fog_end", "-5.000000"),
        ] {
            let d = rejected(parse(
                &doc(version, &seconds_and_init_end(init_end, mid, max)),
                &pack(),
            ));
            expect_at(
                &d,
                "core/outside_range",
                Severity::Error,
                &format!("Value '{value}' {POSITIVE}"),
                &format!("minecraft:fog_settings/distance/water/transition_fog/{member}"),
            );
            assert_eq!(
                count(&d, "core/outside_range", Severity::Error),
                1,
                "{version} {member}: {:?}",
                lines(&d)
            );
            refused(&d);
        }
    }
}

#[test]
fn zero_seconds_and_a_zero_init_fog_end_are_in_range_below_1_26_20() {
    for version in ["1.16.100", "1.21.0", "1.21.90"] {
        let document = loaded(parse(
            &doc(version, &seconds_and_init_end("0", "0", "0")),
            &pack(),
        ));
        assert_eq!(
            count(
                document.diagnostics(),
                "core/outside_range",
                Severity::Error
            ),
            0,
            "{version}"
        );
    }
}

#[test]
fn a_height_outside_minus_64_to_320_is_refused_below_1_26_20() {
    let d = rejected(parse(
        &doc(
            "1.21.90",
            &density(r#""max_density": 0.1, "max_density_height": 400"#),
        ),
        &pack(),
    ));
    expect(
        &d,
        "core/outside_range",
        Severity::Error,
        "Value '400.000000' outside valid range [-64.000000, 320.000000]",
    );
    refused(&d);
    for heights in [
        r#""zero_density_height": 320.5"#,
        r#""zero_density_height": -64.5"#,
        r#""max_density_height": -65"#,
    ] {
        let members = density(&format!(r#""max_density": 0.1, {heights}"#));
        assert!(
            parse(&doc("1.21.90", &members), &pack()).is_err(),
            "{heights}"
        );
    }
}

#[test]
fn heights_within_minus_64_to_320_load_below_1_26_20() {
    for heights in [
        r#""max_density_height": -10, "zero_density_height": 300"#,
        r#""max_density_height": -64, "zero_density_height": 320"#,
        // The top of the range for `max_density_height` too: the zero height is to be at or
        // above it.
        r#""max_density_height": 320, "zero_density_height": 320"#,
    ] {
        let members = density(&format!(r#""max_density": 0.1, {heights}"#));
        loaded(parse(&doc("1.21.90", &members), &pack()));
    }
}

/// `distance.air` with the members an older schema requires and `fog_end` -5.
fn negative_fog_end() -> String {
    air(&AIR.replace("\"fog_end\": 1.0", "\"fog_end\": -5"))
}

#[test]
fn a_negative_fog_end_is_out_of_range_below_1_26_20() {
    let d = rejected(parse(&doc("1.21.90", &negative_fog_end()), &pack()));
    expect(
        &d,
        "core/outside_range",
        Severity::Error,
        &format!("Value '-5.000000' {POSITIVE}"),
    );
    refused(&d);
}

#[test]
fn a_negative_fog_end_is_one_invalid_value_at_1_26_20() {
    let d = rejected(parse(&doc("1.26.20", &negative_fog_end()), &pack()));
    assert_eq!(
        count(&d, "core/invalid_value", Severity::Error),
        1,
        "{:?}",
        lines(&d)
    );
    refused(&d);
}

/// A water transition with the members an older schema requires and `mid_seconds` `mid`.
fn mid_seconds(mid: &str) -> String {
    format!(
        r#""distance": {{"water": {{{AIR}, "transition_fog": {{"init_fog": {{{AIR}}}, "min_percent": 0.2, "mid_seconds": {mid}, "mid_percent": 0.5, "max_seconds": 4}}}}}}"#
    )
}

#[test]
fn negative_mid_seconds_are_refused_in_both_eras() {
    for version in ["1.21.90", "1.26.20"] {
        let d = rejected(parse(&doc(version, &mid_seconds("-1")), &pack()));
        assert!(
            count(&d, "core/outside_range", Severity::Error)
                + count(&d, "core/invalid_value", Severity::Error)
                >= 1,
            "{version}: {:?}",
            lines(&d)
        );
        refused(&d);
    }
}

#[test]
fn zero_mid_seconds_load_in_both_eras() {
    for version in ["1.21.90", "1.26.20"] {
        loaded(parse(&doc(version, &mid_seconds("0")), &pack()));
    }
}
