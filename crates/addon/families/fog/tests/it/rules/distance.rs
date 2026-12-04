//! The rules of a distance setting: `fog_end` at or above `fog_start`, the range of a `render`
//! distance, and a transition's `mid_seconds` below its `max_seconds`.

use bedrock_addon_core::diagnostic::Severity;

use crate::common::{
    AIR, END_BELOW_START, MID_BELOW_MAX, RENDER_END_ABOVE, RENDER_START_ABOVE, RENDER_START_BELOW,
    air, count, doc, expect, expect_at, latest, lines, loaded, pack, parse, refused, rejected,
    render_range_warned_at, transition,
};

/// A document of `version` whose air setting starts at 10 and ends at 5, with the other members
/// an older schema requires.
fn backwards_at(version: &str) -> String {
    doc(version, &air(&AIR.replace("0.9", "10").replace("1.0", "5")))
}

#[test]
fn a_fog_end_below_fog_start_is_refused_at_the_setting() {
    let d = rejected(parse(
        &latest(&air(r#""fog_start": 10, "fog_end": 5"#)),
        &pack(),
    ));
    expect_at(
        &d,
        "fog/end_below_start",
        Severity::Error,
        END_BELOW_START,
        "minecraft:fog_settings/distance/air",
    );
    refused(&d);
}

/// Equal values are in order; one distance alone is not checked.
#[test]
fn an_equal_or_a_lone_fog_start_and_fog_end_pass() {
    for members in [
        r#""fog_start": 5, "fog_end": 5"#,
        r#""fog_start": 10"#,
        r#""fog_end": 0"#,
    ] {
        let document = loaded(parse(&latest(&air(members)), &pack()));
        assert!(document.diagnostics().is_empty(), "{members}");
    }
}

#[test]
fn every_distance_setting_needs_its_fog_end_at_or_above_its_fog_start() {
    for entry in ["weather", "water", "lava", "lava_resistance", "powder_snow"] {
        let members = format!(r#""distance": {{"{entry}": {{"fog_start": 10, "fog_end": 5}}}}"#);
        let d = rejected(parse(&latest(&members), &pack()));
        expect_at(
            &d,
            "fog/end_below_start",
            Severity::Error,
            END_BELOW_START,
            &format!("minecraft:fog_settings/distance/{entry}"),
        );
    }
    let init = r#""distance": {"water": {"transition_fog": {"init_fog": {"fog_start": 10, "fog_end": 5}}}}"#;
    let d = rejected(parse(&latest(init), &pack()));
    expect_at(
        &d,
        "fog/end_below_start",
        Severity::Error,
        END_BELOW_START,
        "minecraft:fog_settings/distance/water/transition_fog/init_fog",
    );
}

/// The rule is the typed node's own in every era: the older schemas log it at level 3 and fail
/// the validation, and the game refuses the file with "Failed to validate fog schema".
#[test]
fn a_fog_end_below_fog_start_is_refused_in_every_era() {
    for version in ["1.16.100", "1.21.90", "1.26.20"] {
        let d = rejected(parse(&backwards_at(version), &pack()));
        expect_at(
            &d,
            "fog/end_below_start",
            Severity::Error,
            END_BELOW_START,
            "minecraft:fog_settings/distance/air",
        );
        refused(&d);
    }
}

/// `distance.air`, `distance.water` or `distance.water.transition_fog.init_fog` with `members`.
fn render_setting(place: &str, members: &str) -> String {
    match place {
        "air" => air(members),
        "water" => format!(r#""distance": {{"water": {{{members}}}}}"#),
        _ => format!(
            r#""distance": {{"water": {{"transition_fog": {{"init_fog": {{{members}}}}}}}}}"#
        ),
    }
}

#[test]
fn a_render_distance_beyond_1_is_warned_in_every_distance_setting() {
    let both = r#""render_distance_type": "render", "fog_start": 1.5, "fog_end": 2"#;
    for place in ["air", "water", "init_fog"] {
        let document = loaded(parse(&latest(&render_setting(place, both)), &pack()));
        let d = document.diagnostics();
        expect(
            d,
            "fog/render_start_above",
            Severity::Warning,
            RENDER_START_ABOVE,
        );
        expect(
            d,
            "fog/render_end_above",
            Severity::Warning,
            RENDER_END_ABOVE,
        );
        assert_eq!(d.len(), 2, "{place}: {:?}", lines(d));
    }
}

#[test]
fn a_render_distance_without_fog_end_is_not_checked() {
    let alone = r#""render_distance_type": "render", "fog_start": 1.5"#;
    for place in ["air", "water", "init_fog"] {
        let document = loaded(parse(&latest(&render_setting(place, alone)), &pack()));
        assert!(document.diagnostics().is_empty(), "{place}");
    }
}

/// Each bound on its own: 1 and -1 are inside.
#[test]
fn each_bound_of_a_render_distance_is_checked_on_its_own() {
    for (members, texts) in [
        (r#""fog_start": 1, "fog_end": 1"#, vec![]),
        (r#""fog_start": -1, "fog_end": 1"#, vec![]),
        (
            r#""fog_start": -1.5, "fog_end": 1"#,
            vec![RENDER_START_BELOW],
        ),
        (r#""fog_start": 0, "fog_end": 1.5"#, vec![RENDER_END_ABOVE]),
        (
            r#""fog_start": 1.25, "fog_end": 1.5"#,
            vec![RENDER_START_ABOVE, RENDER_END_ABOVE],
        ),
    ] {
        let document = loaded(parse(
            &latest(&air(&format!(
                r#""render_distance_type": "render", {members}"#
            ))),
            &pack(),
        ));
        let found: Vec<String> = document
            .diagnostics()
            .iter()
            .map(|f| f.code.to_string())
            .collect();
        assert_eq!(found, texts, "{members}");
    }
}

/// `fixed`, or no type at all, has no such range.
#[test]
fn a_fixed_or_untyped_distance_has_no_render_range() {
    for kind in [r#""render_distance_type": "fixed", "#, ""] {
        let document = loaded(parse(
            &latest(&air(&format!(r#"{kind}"fog_start": 5, "fog_end": 50"#))),
            &pack(),
        ));
        assert!(document.diagnostics().is_empty(), "{kind}");
    }
}

/// A render-range line is level 2 in every era (the typed node's validation and the 1.26.20
/// loader alike): a warning, and the file loads.
#[test]
fn a_render_range_finding_is_a_warning_in_both_eras() {
    for version in ["1.21.90", "1.26.20"] {
        let document = loaded(parse(&render_range_warned_at(version), &pack()));
        let told: Vec<_> = document
            .diagnostics()
            .iter()
            .map(|f| (f.severity, f.code.to_string()))
            .collect();
        assert_eq!(
            told,
            [
                (Severity::Warning, RENDER_START_ABOVE.to_owned()),
                (Severity::Warning, RENDER_END_ABOVE.to_owned()),
            ],
            "{version}"
        );
    }
}

#[test]
fn a_mid_seconds_not_below_max_seconds_is_refused() {
    for members in [
        r#""mid_seconds": 5, "max_seconds": 5"#,
        r#""mid_seconds": 6, "max_seconds": 5"#,
    ] {
        let d = rejected(parse(&latest(&transition(members)), &pack()));
        expect_at(
            &d,
            "fog/mid_below_max",
            Severity::Error,
            MID_BELOW_MAX,
            "minecraft:fog_settings/distance/water/transition_fog",
        );
        refused(&d);
    }
}

#[test]
fn mid_and_max_seconds_in_order_both_zero_or_alone_pass() {
    for members in [
        r#""mid_seconds": 0, "max_seconds": 0"#,
        r#""mid_seconds": 4.5, "max_seconds": 5"#,
        r#""mid_seconds": 5"#,
        r#""max_seconds": 0"#,
    ] {
        let document = loaded(parse(&latest(&transition(members)), &pack()));
        assert!(document.diagnostics().is_empty(), "{members}");
    }
}

/// A negative value breaks the member's range, not the rule between the two.
#[test]
fn a_negative_max_seconds_is_an_invalid_value_and_not_the_mid_rule() {
    let d = rejected(parse(
        &latest(&transition(r#""mid_seconds": 0, "max_seconds": -1"#)),
        &pack(),
    ));
    assert_eq!(
        count(&d, "core/invalid_value", Severity::Error),
        1,
        "{:?}",
        lines(&d)
    );
    assert!(d.iter().all(|f| f.code.to_string() != MID_BELOW_MAX));
    refused(&d);
}
