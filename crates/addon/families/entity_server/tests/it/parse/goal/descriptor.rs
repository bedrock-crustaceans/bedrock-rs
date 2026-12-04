//! Parse: the mob descriptor and the control flags of the goals, beside their twins in
//! `wither_target_highest_damage`. The two copies read differently today; these tests hold each
//! copy's behaviour until a capture from the game settles the difference
//! (`must_see_forget_duration`: the goal's is a float, as the game's schema types the goal
//! member; the component's an integer).

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_family_entity_server::goal::{AvoidMobType, Breed};

use crate::common::goal::{
    ENTITY_TYPES_WITH_EVERY_MEMBER, findings, goal, json, wither, written_json,
};

const AVOID_MOB_TYPE: &str = "minecraft:behavior.avoid_mob_type";
const BREED: &str = "minecraft:behavior.breed";

#[test]
fn the_component_descriptor_reads_every_member() {
    let (value, d) = wither(ENTITY_TYPES_WITH_EVERY_MEMBER, ConvertMode::Strict);
    assert!(d.is_empty(), "{d:?}");
    let value = value.expect("kept");
    let [one] = value.entity_types.as_slice() else {
        panic!("one descriptor")
    };
    assert!(one.check_if_outnumbered && one.reevaluate_description);
    assert_eq!(
        (one.cooldown, one.priority, one.must_see_forget_duration),
        (2, 1, 5)
    );
    assert_eq!(
        (one.max_dist, one.max_flee, one.max_height),
        (8.0, 4.0, 2.0)
    );
    assert_eq!(
        (one.sprint_speed_multiplier, one.walk_speed_multiplier),
        (1.5, 0.5)
    );
    assert_eq!(one.must_see, Some(true));
    assert!(one.filters.is_some());
}

#[test]
fn the_goal_descriptor_reads_every_member() {
    let (value, d) = goal::<AvoidMobType>(
        AVOID_MOB_TYPE,
        ENTITY_TYPES_WITH_EVERY_MEMBER,
        ConvertMode::Strict,
    );
    assert!(d.is_empty(), "{d:?}");
    let value = value.expect("kept");
    let types = value.entity_types.as_ref().expect("entity_types");
    let [one] = types.as_slice() else {
        panic!("one descriptor")
    };
    assert_eq!(one.check_if_outnumbered, Some(true));
    assert_eq!(one.reevaluate_description, Some(true));
    assert_eq!((one.cooldown, one.priority), (Some(2), Some(1)));
    assert_eq!(one.must_see_forget_duration, Some(5.0));
    assert_eq!(
        (one.max_dist, one.max_flee, one.max_height),
        (Some(8.0), Some(4.0), Some(2.0))
    );
    assert_eq!(
        (one.sprint_speed_multiplier, one.walk_speed_multiplier),
        (Some(1.5), Some(0.5))
    );
    assert_eq!(one.must_see, Some(true));
}

/// `must_see_forget_duration` is an `f32` in the goal's descriptor: 2.5 reads, in both modes,
/// and is written back. (The only fixture with the member, `zombie_nautilus.json`, has it as a
/// `nearest_attackable_target` member, `17`, not inside a descriptor; the game's schema types
/// the goal member as a float.)
#[test]
fn a_fractional_forget_duration_reads_in_a_goal() {
    const TEXT: &str = r#"{"entity_types": [{"must_see_forget_duration": 2.5}]}"#;
    for mode in [ConvertMode::Strict, ConvertMode::Lenient] {
        let (value, d) = goal::<AvoidMobType>(AVOID_MOB_TYPE, TEXT, mode);
        assert!(d.is_empty(), "{mode:?}: {d:?}");
        let value = value.expect("kept");
        let types = value.entity_types.as_ref().expect("entity_types");
        assert_eq!(types.as_slice()[0].must_see_forget_duration, Some(2.5));
        assert_eq!(written_json(&value), json(TEXT));
    }
}

/// `must_see_forget_duration` is an `i32` in the component's descriptor: 2.5 fails the strict
/// read.
#[test]
fn a_fractional_forget_duration_fails_the_strict_read_of_the_component() {
    let (value, d) = wither(
        r#"{"entity_types": [{"must_see_forget_duration": 2.5}]}"#,
        ConvertMode::Strict,
    );
    assert!(value.is_none());
    assert_eq!(
        findings(&d),
        [(
            "core/invalid_type",
            Severity::Error,
            "entity_types/0/must_see_forget_duration".to_owned()
        )]
    );
}

/// `cooldown` is an integer in both: a fractional one fails the strict read of a goal.
#[test]
fn a_fractional_cooldown_fails_the_strict_read_of_a_goal() {
    let (value, d) = goal::<AvoidMobType>(
        AVOID_MOB_TYPE,
        r#"{"entity_types": [{"cooldown": 2.5}]}"#,
        ConvertMode::Strict,
    );
    assert!(value.is_none());
    assert_eq!(
        findings(&d),
        [(
            "core/invalid_type",
            Severity::Error,
            "entity_types/0/cooldown".to_owned()
        )]
    );
}

/// `cooldown` is an integer in both: a fractional one fails the strict read of the component.
#[test]
fn a_fractional_cooldown_fails_the_strict_read_of_the_component() {
    let (value, d) = wither(
        r#"{"entity_types": [{"cooldown": 2.5}]}"#,
        ConvertMode::Strict,
    );
    assert!(value.is_none());
    assert_eq!(
        findings(&d),
        [(
            "core/invalid_type",
            Severity::Error,
            "entity_types/0/cooldown".to_owned()
        )]
    );
}

/// The goal's control flag is a closed name set: an unknown one fails the strict read with
/// `InvalidType` at the element.
#[test]
fn an_unknown_control_flag_is_an_invalid_type_in_a_goal() {
    for (text, at) in [
        (r#"{"control_flags": ["fly"]}"#, "control_flags/0"),
        (r#"{"control_flags": ["move", "fly"]}"#, "control_flags/1"),
    ] {
        let (value, d) = goal::<Breed>(BREED, text, ConvertMode::Strict);
        assert!(value.is_none());
        assert_eq!(
            findings(&d),
            [("core/invalid_type", Severity::Error, at.to_owned())]
        );
    }
}

/// The component's control flag is a plain enum: an unknown one fails the strict read with
/// `InvalidEnumValue` at the element.
#[test]
fn an_unknown_control_flag_is_an_invalid_enum_value_in_the_component() {
    for (text, at) in [
        (r#"{"control_flags": ["fly"]}"#, "control_flags/0"),
        (r#"{"control_flags": ["move", "fly"]}"#, "control_flags/1"),
    ] {
        let (value, d) = wither(text, ConvertMode::Strict);
        assert!(value.is_none());
        assert_eq!(
            findings(&d),
            [("core/invalid_enum_value", Severity::Error, at.to_owned())]
        );
    }
}
