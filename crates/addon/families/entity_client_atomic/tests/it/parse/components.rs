//! The components of an atomic client entity: the box, the two companion components, and a
//! component or member no reader takes.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_entity_client_atomic::{
    AabbDimensions, CompanionBlockAvoidance, CompanionBlockClipping, Components, VisibilityBoundary,
};

use crate::common::*;

/// The 1.26.45 key is no component of 1.26.60: no alias of it is bound, so under the strict
/// mask it is an unknown component that refuses the file.
#[test]
fn the_1_26_45_collision_box_is_an_unknown_component() {
    let rest = r#""components": {"minecraft:collision_box": {"width": 1, "height": 1}}"#;
    let d = rejected(atomic(&wisp("", rest), &cx()));
    expect_at(
        &d,
        "core/unrecognized_component",
        Severity::Error,
        "minecraft:atomic_client_entity/components/minecraft:collision_box",
    );
    // No unknown-member finding beside it, whichever reader would raise one (camera's preset
    // reader tells its own under `core/unrecognized_field_worded`).
    none_of_ids(
        &d,
        &[
            "block_culling/missing_object_unrecognized_field",
            "core/child_not_valid",
            "core/member_not_in_schema",
            "core/unrecognized_field",
            "core/unrecognized_field_worded",
            "deferred_settings/needs_format_version",
            "deferred_settings/no_longer_used",
            "entity_server/invalid_filter_member",
        ],
    );
}

/// An unknown member inside the known component is a member, not a component.
#[test]
fn an_unknown_member_of_a_known_component_is_an_unrecognized_member() {
    let rest =
        r#""components": {"minecraft:aabb_dimensions": {"width": 1, "height": 1, "depth": 1}}"#;
    let d = rejected(atomic(&wisp("", rest), &cx()));
    expect_at(
        &d,
        "core/unrecognized_field",
        Severity::Error,
        "minecraft:atomic_client_entity/components/minecraft:aabb_dimensions/depth",
    );
    none_of_ids(
        &d,
        &[
            "block_server/child_not_valid",
            "core/component_not_in_schema",
            "core/unrecognized_component",
            "core/unrecognized_component_worded",
            "loot/unknown_condition",
            "loot/unsupported_function",
            "particle/unrecognized_component",
        ],
    );
}

#[test]
fn the_1_26_60_aabb_dimensions_reads_the_box() {
    let document = loaded(atomic(&box_of_1_by_2(), &cx()));
    silent(document.diagnostics());
    assert_eq!(
        document.aabb_dimensions(),
        Some(&AabbDimensions::new(1.0, 2.0))
    );
}

#[test]
fn a_box_without_a_side_is_refused() {
    let at = "minecraft:atomic_client_entity/components/minecraft:aabb_dimensions";
    let rest = r#""components": {"minecraft:aabb_dimensions": {"width": 1}}"#;
    let d = rejected(atomic(&wisp("", rest), &cx()));
    expect_at(
        &d,
        "core/missing_required_field",
        Severity::Error,
        &format!("{at}/height"),
    );
    let rest = r#""components": {"minecraft:aabb_dimensions": {"height": 1}}"#;
    let d = rejected(atomic(&wisp("", rest), &cx()));
    expect_at(
        &d,
        "core/missing_required_field",
        Severity::Error,
        &format!("{at}/width"),
    );
}

#[test]
fn a_box_of_zero_loads() {
    let document = loaded(atomic(&boxed("0", "0"), &cx()));
    silent(document.diagnostics());
    assert_eq!(
        document.aabb_dimensions(),
        Some(&AabbDimensions::new(0.0, 0.0))
    );
}

/// An empty `components` is allowed and kept.
#[test]
fn an_empty_components_object_is_kept() {
    let document = loaded(atomic(&wisp("", r#""components": {}"#), &cx()));
    assert_eq!(document.components, Some(Components::default()));
}

/// `minecraft:companion_block_avoidance`: `backup_anchor_offsets` required,
/// `require_hidden_before_fallback` false and `anchor_switch_cooldown` 200 when left out.
#[test]
fn companion_block_avoidance_reads_its_offsets_and_defaults() {
    let document = loaded(atomic(&avoidance_with_defaults(), &cx()));
    silent(document.diagnostics());
    let avoidance = document.companion_block_avoidance().unwrap();
    assert_eq!(
        avoidance.to_offsets(),
        vec![[0.0, 0.6, -0.8], [1.0, 2.0, 3.0]]
    );
    assert_eq!(avoidance.require_hidden_before_fallback, None);
    assert!(!avoidance.require_hidden_before_fallback());
    assert_eq!(avoidance.anchor_switch_cooldown, None);
    assert_eq!(avoidance.anchor_switch_cooldown(), 200);
    assert_eq!(CompanionBlockAvoidance::DEFAULT_ANCHOR_SWITCH_COOLDOWN, 200);
}

/// Written values win; the cooldown is a `u16`.
#[test]
fn the_written_avoidance_members_win_over_the_defaults() {
    let document = loaded(atomic(&avoidance_with_every_member(), &cx()));
    let avoidance = document.companion_block_avoidance().unwrap();
    assert!(avoidance.require_hidden_before_fallback());
    assert_eq!(avoidance.anchor_switch_cooldown(), 65535);
}

#[test]
fn an_anchor_switch_cooldown_that_is_no_u16_is_a_wrong_type() {
    let at = format!("{COMPONENTS}/minecraft:companion_block_avoidance");
    for bad in ["65536", "-1", "1.5", "\"200\""] {
        let text = with_components(&format!(
            r#""minecraft:companion_block_avoidance": {{"backup_anchor_offsets": [], "anchor_switch_cooldown": {bad}}}"#
        ));
        let d = rejected(atomic(&text, &cx()));
        expect_at(
            &d,
            "core/invalid_type",
            Severity::Error,
            &format!("{at}/anchor_switch_cooldown"),
        );
    }
}

#[test]
fn companion_block_avoidance_needs_its_offsets() {
    let text = with_components(r#""minecraft:companion_block_avoidance": {}"#);
    let d = rejected(atomic(&text, &cx()));
    expect_at(
        &d,
        "core/missing_required_field",
        Severity::Error,
        &format!("{COMPONENTS}/minecraft:companion_block_avoidance/backup_anchor_offsets"),
    );
}

/// An offset is three numbers: an array of two is a wrong type at the offset itself.
#[test]
fn a_backup_anchor_offset_of_two_numbers_is_a_wrong_type() {
    let text = with_components(
        r#""minecraft:companion_block_avoidance": {"backup_anchor_offsets": [[0, 1]]}"#,
    );
    let d = rejected(atomic(&text, &cx()));
    expect_at(
        &d,
        "core/invalid_type",
        Severity::Error,
        &format!("{COMPONENTS}/minecraft:companion_block_avoidance/backup_anchor_offsets/0"),
    );
}

/// `minecraft:companion_block_clipping` and its visibility boundaries: every member may be
/// left out, with the constructor's defaults.
#[test]
fn an_empty_companion_block_clipping_reads_the_defaults() {
    let document = loaded(atomic(&empty_clipping(), &cx()));
    silent(document.diagnostics());
    let clipping = document.companion_block_clipping().unwrap();
    assert_eq!(clipping, &CompanionBlockClipping::default());
    let boundary = VisibilityBoundary::default();
    assert_eq!(
        (
            boundary.margin(),
            boundary.lookahead_per_speed(),
            boundary.lookahead_max()
        ),
        (0.5, 0.1, 1.0)
    );
    assert_eq!(clipping.reveal_boundary(), boundary);
    assert_eq!(clipping.hide_boundary(), boundary);
    assert_eq!(clipping.min_hidden_seconds(), 2.0);
    assert_eq!(clipping.min_visible_seconds(), 0.0);
    assert_eq!(clipping.hide_delay_seconds(), 0.0);
    assert_eq!(clipping.hide_transition_seconds(), 0.25);
}

#[test]
fn a_boundary_that_writes_one_member_keeps_the_defaults_of_the_others() {
    let document = loaded(atomic(&clipping_with_one_boundary_member(), &cx()));
    let clipping = document.companion_block_clipping().unwrap();
    let hide = clipping.hide_boundary();
    assert_eq!(
        (
            hide.margin(),
            hide.lookahead_per_speed(),
            hide.lookahead_max()
        ),
        (2.0, 0.1, 1.0)
    );
    assert_eq!(clipping.min_hidden_seconds(), 0.0);
}

/// A hand-written document with all three components is the value built by hand.
#[test]
fn a_document_with_the_three_components_is_the_value_built_by_hand() {
    let text = fixture("wisp_with_the_three_components.json");
    let document = loaded(atomic(&text, &cx()));
    silent(document.diagnostics());
    let components = document.components.as_ref().unwrap();
    let mut expected = Components {
        aabb_dimensions: Some(AabbDimensions::new(0.6, 0.8)),
        companion_block_avoidance: Some(CompanionBlockAvoidance::new(vec![
            [0.0, 0.6, -0.8],
            [0.5, 0.6, 0.0],
        ])),
        companion_block_clipping: Some(CompanionBlockClipping {
            reveal_boundary: Some(VisibilityBoundary {
                margin: Some(0.25),
                ..VisibilityBoundary::default()
            }),
            hide_transition_seconds: Some(0.5),
            ..CompanionBlockClipping::default()
        }),
    };
    if let Some(avoidance) = &mut expected.companion_block_avoidance {
        avoidance.anchor_switch_cooldown = Some(100);
    }
    assert_eq!(components, &expected);
}
