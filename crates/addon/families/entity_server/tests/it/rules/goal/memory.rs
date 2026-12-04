//! Rules: the Brain memory goals and memory sensors: the bounds and constraints of their
//! members, and the generic goal's suffix.

use bedrock_addon_core::diagnostic::Severity;

use crate::common::goal::{
    MEMORY_GOALS, assert_finding, brain_context, entity_with_components, strict,
};

const MOVE_TO_POSITION: &str = "minecraft:memory_behavior.move_to_position";

/// The memory-goal base's `chance_to_start` is 0 to 1 in every memory goal.
#[test]
fn a_memory_goal_chance_to_start_above_1_is_refused() {
    for (key, own) in MEMORY_GOALS {
        let (g, d) = strict(key, &format!("{{\"chance_to_start\": 2, {own}}}"));
        assert!(g.is_none(), "{key}");
        assert_finding(&d, "core/invalid_value", "chance_to_start", Severity::Error);
    }
}

/// `look_angle` is a two-component vector, each coordinate 0 to 360.
#[test]
fn a_memory_look_at_entity_angle_above_360_is_refused() {
    let (g, d) = strict(
        "minecraft:memory_behavior.look_at_entity",
        r#"{"look_distance": 6, "look_angle": [400, 10], "target_entity": "demo:player"}"#,
    );
    assert!(g.is_none());
    assert_finding(&d, "core/invalid_value", "look_angle", Severity::Error);
}

/// A sensor entry's `cooldown` is at least 0.
#[test]
fn a_negative_memory_sensor_cooldown_is_refused() {
    let (g, d) = strict(
        "minecraft:memory_sensor.in_range_of_entity",
        r#"{"sensor_entries": [{"cooldown": -1}]}"#,
    );
    assert!(g.is_none());
    assert_finding(
        &d,
        "core/invalid_value",
        "sensor_entries/0/cooldown",
        Severity::Error,
    );
}

/// The memory-goal base's `duration` carries a constraint: its number form at least 0, its
/// range form a range whose ends are each at least 0 and whose max is not below its min ("max
/// value cannot be lower than min value"). A value outside is an error of the strict read with
/// the constraint's text.
#[test]
fn a_memory_goal_duration_outside_its_constraint_is_refused() {
    let key = "minecraft:memory_behavior.wait";
    let rows: [(&str, &str, &str, &str); 4] = [
        (
            r#"{"duration": -1}"#,
            "duration",
            "the input must be a number >= 0",
            "core/number_bound",
        ),
        (
            r#"{"duration": [-1, 2]}"#,
            "duration/0",
            "the input must be a number >= 0",
            "core/number_bound",
        ),
        (
            r#"{"duration": {"min": 1, "max": -2}}"#,
            "duration/max",
            "the input must be a number >= 0",
            "core/number_bound",
        ),
        (
            r#"{"duration": {"min": 3, "max": 2}}"#,
            "duration",
            "max value cannot be lower than min value",
            "core/invalid_value_worded",
        ),
    ];
    for (json, at, text, id) in rows {
        let (g, d) = strict(key, json);
        assert!(g.is_none(), "{json}: {d:?}");
        assert!(
            d.iter().any(|f| f.code.id() == id
                && f.severity == Severity::Error
                && f.location.json_path.to_string() == at
                && f.code.to_string() == text),
            "{json}: {d:?}"
        );
    }
    let (g, d) = strict(key, r#"{"duration": [0, 2]}"#);
    assert!(g.is_some() && d.is_empty(), "{d:?}");
}

/// `move_to_position.interval` carries the same constraint (float min 0, range ends min 0),
/// and `speed_modifier`, `goal_radius`, `maximum_range` are each at least 0.
#[test]
fn move_to_position_values_outside_their_constraints_are_refused() {
    let rows: [(&str, &str, &str, &str); 5] = [
        (
            r#""interval": -1"#,
            "interval",
            "the input must be a number >= 0",
            "core/number_bound",
        ),
        (
            r#""interval": {"min": 4, "max": 2}"#,
            "interval",
            "max value cannot be lower than min value",
            "core/invalid_value_worded",
        ),
        (
            r#""speed_modifier": -1"#,
            "speed_modifier",
            "the input must be a number >= 0",
            "core/number_bound",
        ),
        (
            r#""goal_radius": -1"#,
            "goal_radius",
            "the input must be a number >= 0",
            "core/number_bound",
        ),
        (
            r#""maximum_range": -1"#,
            "maximum_range",
            "the input must be a number >= 0",
            "core/number_bound",
        ),
    ];
    for (member, at, text, id) in rows {
        let json = format!(r#"{{"memory": "demo:spot", {member}}}"#);
        let (g, d) = strict(MOVE_TO_POSITION, &json);
        assert!(g.is_none(), "{json}: {d:?}");
        assert!(
            d.iter().any(|f| f.code.id() == id
                && f.severity == Severity::Error
                && f.location.json_path.to_string() == at
                && f.code.to_string() == text),
            "{json}: {d:?}"
        );
    }
}

/// The game validates the stored range, where an end the object leaves out holds the type's
/// default 0: `{"min": 1}` is max 0 below min 1 and fails; `{"max": 2}` passes.
#[test]
fn a_memory_goal_range_with_one_end_is_checked_against_the_default_end() {
    let key = "minecraft:memory_behavior.wait";
    let (g, d) = strict(key, r#"{"duration": {"min": 1}}"#);
    assert!(g.is_none(), "{d:?}");
    assert!(
        d.iter().any(|f| f.code.id() == "core/invalid_value_worded"
            && f.severity == Severity::Error
            && f.location.json_path.to_string() == "duration"
            && f.code.to_string() == "max value cannot be lower than min value"),
        "{d:?}"
    );
    let (g, d) = strict(key, r#"{"duration": {"max": 2}}"#);
    assert!(g.is_some() && d.is_empty(), "{d:?}");
}

/// A value on the bound (0) is accepted for `interval` and the three `move_to_position`
/// members.
#[test]
fn a_move_to_position_value_on_its_bound_is_accepted() {
    for member in [
        r#""interval": 0"#,
        r#""interval": [0, 0]"#,
        r#""speed_modifier": 0"#,
        r#""goal_radius": 0"#,
        r#""maximum_range": 0"#,
    ] {
        let json = format!(r#"{{"memory": "demo:spot", {member}}}"#);
        let (g, d) = strict(MOVE_TO_POSITION, &json);
        assert!(g.is_some() && d.is_empty(), "{json}: {d:?}");
    }
}

/// `follow_target`'s `speed_modifier` and `min_range` carry the "must be a number >= 0" text.
#[test]
fn a_negative_memory_follow_target_speed_or_min_range_is_refused() {
    for member in ["speed_modifier", "min_range"] {
        let json = format!(r#"{{"target_memory": "demo:parent", "{member}": -0.5}}"#);
        let (g, d) = strict("minecraft:memory_behavior.follow_target", &json);
        assert!(g.is_none(), "{json}");
        assert!(
            d.iter().any(|f| f.code.id() == "core/number_bound"
                && f.severity == Severity::Error
                && f.location.json_path.to_string() == member
                && f.code.to_string() == "the input must be a number >= 0"),
            "{json}: {d:?}"
        );
    }
}

/// An end of a range below 0 is told at `/min`, `/max` and `/1` as the file writes it (the
/// typed range has no `range_*` spelling).
#[test]
fn a_negative_range_end_is_told_at_its_own_path() {
    for (json, at) in [
        (r#"{"duration": {"min": -1, "max": 2}}"#, "duration/min"),
        (r#"{"duration": [1, -2]}"#, "duration/1"),
    ] {
        let (g, d) = strict("minecraft:memory_behavior.wait", json);
        assert!(g.is_none(), "{json}");
        assert!(
            d.iter().any(|f| f.code.id() == "core/number_bound"
                && f.severity == Severity::Error
                && f.location.json_path.to_string() == at
                && f.code.to_string() == "the input must be a number >= 0"),
            "{json}: {d:?}"
        );
    }
}

/// A bare family key of the 1.26.50 brain goals is `GenericGoalSuffixMissing`, an information
/// of the generic goal rule; the entity loads without the goal.
#[test]
fn a_bare_ram_attack_brain_key_is_a_missing_suffix() {
    let bare = entity_with_components(
        "1.26.50",
        r#""minecraft:memory_behavior.ram_attack": {"priority": 1}"#,
        &brain_context(),
    );
    assert!(bare.value.is_some(), "{:#?}", bare.diagnostics);
    let said: Vec<String> = bare
        .diagnostics
        .iter()
        .filter(|f| f.code.id() == "core/generic_goal_suffix_missing")
        .map(|f| format!("{:?} {} {}", f.severity, f.kept, f.location.json_path))
        .collect();
    assert_eq!(
        said,
        ["Info false minecraft:entity/components/minecraft:memory_behavior.ram_attack"],
        "{:#?}",
        bare.diagnostics
    );
}
