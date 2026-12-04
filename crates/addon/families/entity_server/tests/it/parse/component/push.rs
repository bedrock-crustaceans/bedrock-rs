//! `apply_knockback_rules`, `pushable_by_entity` and `pushable_by_block`: their presets,
//! defaults and refused input.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_family_entity_server::component::{
    ApplyKnockbackRules, ExtraKnockbackApproach, KnockbackMode, KnockbackPreset, PushMode,
    PushableByEntity,
};

use crate::common::component::*;
use crate::common::{cx, outcome};

#[test]
fn a_knockback_preset_reads_its_1_26_30_defaults() {
    let (rules, _) = strict::<ApplyKnockbackRules>(r#"{"presets": [{}]}"#);
    let preset = &rules.presets[0];
    assert_eq!(*preset, KnockbackPreset::default());
    assert_eq!(preset.horizontal_power, 1.0);
    assert_eq!(preset.vertical_power, 0.4);
    assert_eq!(preset.vertical_velocity_cap, 0.4);
    assert!(!preset.check_if_target_is_immersed_in_water);
    assert_eq!(
        preset.extra_knockback_approach,
        ExtraKnockbackApproach::ReapplyDefault
    );
    assert_eq!(preset.knockback_mode, KnockbackMode::RelativeHorizontal);
    assert!(!preset.scale_with_damage);
    assert_eq!(preset.slowdown_scale, 0.5);
}

#[test]
fn a_knockback_slowdown_scale_above_one_is_refused() {
    let (value, d) = read_as::<ApplyKnockbackRules>(
        r#"{"presets": [{"slowdown_scale": 1.5}]}"#,
        ConvertMode::Strict,
    );
    assert!(value.is_none());
    assert!(has(
        &d,
        |c| c.id() == "core/invalid_value",
        Severity::Error,
        "presets/0/slowdown_scale"
    ));
}

/// The game accepts an empty `apply_knockback_rules.presets` (its schema has no minimum); the
/// crate's own check refuses it.
#[test]
fn an_empty_knockback_preset_list_is_refused() {
    let (value, d) = read_as::<ApplyKnockbackRules>(r#"{"presets": []}"#, ConvertMode::Strict);
    assert!(value.is_none());
    assert!(has(
        &d,
        |c| c.id() == "core/invalid_value",
        Severity::Error,
        "presets"
    ));
}

#[test]
fn a_pushable_preset_reads_its_1_26_40_defaults() {
    let (value, _) = strict::<PushableByEntity>(r#"{"presets": [{}]}"#);
    let preset = &value.presets[0];
    assert_eq!(preset.push_mode, PushMode::Default);
    assert_eq!(preset.strength_multiplier, 0.05);
    assert_eq!(preset.min_distance, 0.01);
    assert_eq!(preset.max_distance, f32::MAX);
    assert_eq!(preset.kick_speed_scale, 2.0);
    assert_eq!(preset.max_kick_speed, 0.5);
    assert_eq!(preset.vertical_kick_multiplier, 0.3);
    assert!(preset.require_collision_overlap);
    assert_eq!(value.use_default_with_overlap_check, None);
    assert!(value.uses_default_with_overlap_check());
}

#[test]
fn a_negative_pushable_distance_is_refused() {
    let (value, d) = read_as::<PushableByEntity>(
        r#"{"presets": [{"min_distance": -1}]}"#,
        ConvertMode::Strict,
    );
    assert!(value.is_none());
    assert!(
        has(
            &d,
            |c| c.id() == "core/invalid_value",
            Severity::Error,
            "presets/0/min_distance"
        ),
        "{d:?}"
    );
}

/// At the typed version a member of `pushable_by_block`, which has none, refuses the entity.
#[test]
fn a_member_of_pushable_by_block_refuses_the_entity_at_1_26_60() {
    let value = r#"{"unexpected_field": true}"#;
    let refused = outcome(
        &wrapped("1.26.60", "minecraft:pushable_by_block", value),
        &cx(),
    );
    assert!(refused.value.is_none());
    assert_error_at(
        "1.26.60",
        "minecraft:pushable_by_block",
        value,
        "minecraft:pushable_by_block/unexpected_field",
        "core/unrecognized_field",
    );
}

/// Below 1.26.60 the legacy reader's schema has no child (from 1.15.0): the entity loads, the
/// component at its defaults.
#[test]
fn a_member_of_pushable_by_block_leaves_it_empty_below_1_26_60() {
    let (components, found) = written_components(&wrapped(
        "1.26.50",
        "minecraft:pushable_by_block",
        r#"{"unexpected_field": true}"#,
    ));
    assert!(
        found
            .iter()
            .all(|f| f.severity != Severity::Error || f.kept),
        "{found:#?}"
    );
    assert_eq!(
        member(&components, "minecraft:pushable_by_block"),
        json("{}")
    );
}
