//! The constraints of an atomic client entity's numbers: every side and companion float is
//! at least zero.

use bedrock_addon_core::diagnostic::Severity;

use crate::common::*;

#[test]
fn a_negative_box_side_is_refused_at_its_member() {
    let at = "minecraft:atomic_client_entity/components/minecraft:aabb_dimensions";
    let d = rejected(atomic(&boxed("-1", "1"), &cx()));
    expect(
        &d,
        "entity_client_atomic/not_negative_text",
        Severity::Error,
        NOT_NEGATIVE,
    );
    expect_at(
        &d,
        "entity_client_atomic/not_negative_text",
        Severity::Error,
        &format!("{at}/width"),
    );
    assert_eq!(d.len(), 1);
    // The height has the same bound, and both are reported.
    let d = rejected(atomic(&boxed("1", "-0.5"), &cx()));
    expect_at(
        &d,
        "entity_client_atomic/not_negative_text",
        Severity::Error,
        &format!("{at}/height"),
    );
    assert_eq!(rejected(atomic(&boxed("-1", "-1"), &cx())).len(), 2);
}

/// Every companion float has an inclusive minimum of 0.0: 0 loads, below 0 is an error with
/// the constraint's text.
#[test]
fn the_companion_floats_are_at_least_zero() {
    let clipping = format!("{COMPONENTS}/minecraft:companion_block_clipping");
    for (members, at) in [
        (r#""min_hidden_seconds": VALUE"#, "min_hidden_seconds"),
        (r#""min_visible_seconds": VALUE"#, "min_visible_seconds"),
        (r#""hide_delay_seconds": VALUE"#, "hide_delay_seconds"),
        (
            r#""hide_transition_seconds": VALUE"#,
            "hide_transition_seconds",
        ),
        (
            r#""reveal_boundary": {"margin": VALUE}"#,
            "reveal_boundary/margin",
        ),
        (
            r#""reveal_boundary": {"lookahead_per_speed": VALUE}"#,
            "reveal_boundary/lookahead_per_speed",
        ),
        (
            r#""reveal_boundary": {"lookahead_max": VALUE}"#,
            "reveal_boundary/lookahead_max",
        ),
        (
            r#""hide_boundary": {"margin": VALUE}"#,
            "hide_boundary/margin",
        ),
        (
            r#""hide_boundary": {"lookahead_per_speed": VALUE}"#,
            "hide_boundary/lookahead_per_speed",
        ),
        (
            r#""hide_boundary": {"lookahead_max": VALUE}"#,
            "hide_boundary/lookahead_max",
        ),
    ] {
        let text = |value: &str| {
            with_components(&format!(
                r#""minecraft:companion_block_clipping": {{{}}}"#,
                members.replace("VALUE", value)
            ))
        };
        loaded(atomic(&text("0"), &cx()));
        let d = rejected(atomic(&text("-0.001"), &cx()));
        expect(
            &d,
            "entity_client_atomic/not_negative_text",
            Severity::Error,
            NOT_NEGATIVE,
        );
        expect_at(
            &d,
            "entity_client_atomic/not_negative_text",
            Severity::Error,
            &format!("{clipping}/{at}"),
        );
    }
}

/// The box keeps its two constraints under the 1.26.60 key: just below 0 is refused.
#[test]
fn a_box_side_just_below_zero_is_refused() {
    for (members, at) in [
        (r#""width": -0.001, "height": 0"#, "width"),
        (r#""width": 0, "height": -0.001"#, "height"),
    ] {
        let text = with_components(&format!(r#""minecraft:aabb_dimensions": {{{members}}}"#));
        let d = rejected(atomic(&text, &cx()));
        expect(
            &d,
            "entity_client_atomic/not_negative_text",
            Severity::Error,
            NOT_NEGATIVE,
        );
        expect_at(
            &d,
            "entity_client_atomic/not_negative_text",
            Severity::Error,
            &format!("{COMPONENTS}/minecraft:aabb_dimensions/{at}"),
        );
    }
}
