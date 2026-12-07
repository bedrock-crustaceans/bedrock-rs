//! The constraints of an atomic client entity: every side and companion float is at least zero,
//! and every `animate` entry names an animation of `animations`.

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

/// An `animate` entry is an alias, not an expression: a name that is no key of `animations` fails
/// the file, whatever the text.
#[test]
fn an_animate_name_missing_from_animations_rejects_the_entity() {
    let members = r#""scripts": {"animate": ["v.foo = 1;"]}"#;
    let d = rejected(atomic(&wisp(members, ""), &cx()));
    expect_at(
        &d,
        "entity_client_atomic/animation_alias_missing",
        Severity::Error,
        &format!("{DESCRIPTION}/scripts/animate/0"),
    );
    expect_at(
        &d,
        "entity_client_atomic/contains_invalid_molang",
        Severity::Error,
        DESCRIPTION,
    );
}

/// The object form of an entry names its animation by its `name`.
#[test]
fn every_animate_name_in_animations_loads() {
    let members = r#""animations": {"default_controller": "controller.animation.test.default", "conditional_controller": "controller.animation.test.conditional"}, "scripts": {"animate": ["default_controller", {"name": "conditional_controller", "condition": "v.enabled"}]}"#;
    let document = loaded(atomic(&wisp(members, ""), &cx()));
    silent(document.diagnostics());
}

/// An object entry whose `name` is no key of `animations` fails the file, as a string entry does.
#[test]
fn an_object_animate_entry_naming_a_missing_animation_rejects_the_entity() {
    let members = r#""animations": {"default_controller": "controller.animation.test.default"}, "scripts": {"animate": ["default_controller", {"name": "conditional_controller", "condition": "v.enabled"}]}"#;
    let d = rejected(atomic(&wisp(members, ""), &cx()));
    expect_at(
        &d,
        "entity_client_atomic/animation_alias_missing",
        Severity::Error,
        &format!("{DESCRIPTION}/scripts/animate/1"),
    );
}
