//! Upgrade: the lenient read of the goals' mob descriptor and control flags, beside their twins
//! in `wither_target_highest_damage`. A lenient read that refuses a descriptor member drops
//! the member in a goal and the whole descriptor in the component.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_family_entity_server::component;
use bedrock_addon_family_entity_server::goal::{self, AvoidMobType, Breed};

use crate::common::goal::{findings, goal, json, wither, written_json};

/// `must_see_forget_duration` is an `i32` in the component's descriptor: in the lenient read
/// a fractional one drops the whole descriptor.
#[test]
fn a_fractional_forget_duration_drops_the_component_descriptor_leniently() {
    let (value, d) = wither(
        r#"{"entity_types": [{"must_see_forget_duration": 2.5}]}"#,
        ConvertMode::Lenient,
    );
    assert!(value.expect("kept").entity_types.as_slice().is_empty());
    assert_eq!(
        findings(&d),
        [
            (
                "core/invalid_value",
                Severity::Info,
                "entity_types/0/must_see_forget_duration".to_owned()
            ),
            (
                "core/dropped_field",
                Severity::Info,
                "entity_types/0".to_owned()
            ),
        ]
    );
}

/// A fractional `cooldown` in the lenient read drops the member of a goal's descriptor.
#[test]
fn a_fractional_cooldown_drops_the_goal_descriptor_member_leniently() {
    let (value, d) = goal::<AvoidMobType>(
        "minecraft:behavior.avoid_mob_type",
        r#"{"entity_types": [{"cooldown": 2.5}]}"#,
        ConvertMode::Lenient,
    );
    assert_eq!(
        findings(&d),
        [(
            "core/invalid_value",
            Severity::Info,
            "entity_types/0/cooldown".to_owned()
        )]
    );
    assert_eq!(
        written_json(&value.expect("kept")),
        json(r#"{"entity_types": [{}]}"#)
    );
}

/// A fractional `cooldown` in the lenient read drops the whole component descriptor.
#[test]
fn a_fractional_cooldown_drops_the_component_descriptor_leniently() {
    let (value, d) = wither(
        r#"{"entity_types": [{"cooldown": 2.5}]}"#,
        ConvertMode::Lenient,
    );
    assert_eq!(
        findings(&d),
        [
            (
                "core/invalid_value",
                Severity::Info,
                "entity_types/0/cooldown".to_owned()
            ),
            (
                "core/dropped_field",
                Severity::Info,
                "entity_types/0".to_owned()
            ),
        ]
    );
    assert!(value.expect("kept").entity_types.as_slice().is_empty());
}

/// The lenient read of a goal drops an unknown control flag and keeps the rest.
#[test]
fn the_lenient_read_of_a_goal_drops_an_unknown_control_flag() {
    let (value, d) = goal::<Breed>(
        "minecraft:behavior.breed",
        r#"{"control_flags": ["move", "fly"]}"#,
        ConvertMode::Lenient,
    );
    assert_eq!(
        findings(&d),
        [(
            "core/invalid_value",
            Severity::Info,
            "control_flags/1".to_owned()
        )]
    );
    assert_eq!(
        value.expect("kept").control_flags,
        Some(vec![goal::ControlFlag::Move])
    );
}

/// The lenient read of the component drops an unknown control flag and keeps the rest, with
/// the goal's finding.
#[test]
fn the_lenient_read_of_the_component_drops_an_unknown_control_flag() {
    let (value, d) = wither(
        r#"{"control_flags": ["move", "fly"]}"#,
        ConvertMode::Lenient,
    );
    assert_eq!(
        findings(&d),
        [(
            "core/invalid_value",
            Severity::Info,
            "control_flags/1".to_owned()
        )]
    );
    assert_eq!(
        value.expect("kept").control_flags,
        vec![component::ControlFlag::Move]
    );
}
