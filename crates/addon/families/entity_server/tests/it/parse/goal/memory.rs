//! Parse: the Brain memory goals and memory sensors.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_family_entity_server::goal;

use crate::common::goal::{
    MEMORY_GOALS, assert_finding, findings, fixture_member, goal,
    ram_and_jump_brain_goals_at_1_26_50, strict,
};

const MOVE_TO_POSITION: &str = "minecraft:memory_behavior.move_to_position";

/// `speed_modifier`, `goal_radius`, `maximum_range`, `interval`, `memory`, `on_reach` and
/// `chance_to_start` are read.
#[test]
fn move_to_position_reads_its_members() {
    let json = fixture_member(
        "move_to_position_names",
        "minecraft:memory_behavior.move_to_position.x",
    );
    let (g, d) = goal::<goal::MemoryMoveToPosition>(MOVE_TO_POSITION, &json, ConvertMode::Strict);
    let g = g.expect("kept");
    assert!(d.is_empty(), "{d:?}");
    assert_eq!(g.speed_modifier, Some(1.5));
    assert_eq!(g.goal_radius, Some(3.0));
    assert_eq!(g.maximum_range, Some(16.0));
    assert_eq!(g.interval.map(|r| (r.min, r.max)), Some((2.0, 4.0)));
    assert_eq!(g.memory.as_deref(), Some("demo:nearest_gold_block"));
    assert_eq!(g.on_reach.as_ref().map(Vec::len), Some(1));
    assert_eq!(g.chance_to_start, Some(0.5));
}

/// The earlier drafts' `speed_mod` / `interval_seconds` are `UnrecognizedField`.
#[test]
fn move_to_position_reports_the_draft_spellings_as_unknown_members() {
    let json = fixture_member("move_to_position_names", "draft_spellings");
    let (g, d) = goal::<goal::MemoryMoveToPosition>(MOVE_TO_POSITION, &json, ConvertMode::Strict);
    assert!(g.is_some(), "unknown members do not drop the goal");
    assert_finding(
        &d,
        "core/unrecognized_field",
        "speed_mod",
        Severity::Warning,
    );
    assert_finding(
        &d,
        "core/unrecognized_field",
        "interval_seconds",
        Severity::Warning,
    );
}

/// The wait goal inherits the memory-goal base, whose `duration` is a number or a range.
#[test]
fn memory_wait_reads_a_duration_range() {
    let (g, d) = goal::<goal::MemoryWait>(
        "minecraft:memory_behavior.wait",
        r#"{"duration": [1, 3]}"#,
        ConvertMode::Strict,
    );
    assert!(d.is_empty(), "{d:?}");
    assert_eq!(
        g.expect("kept").duration.map(|r| (r.min, r.max)),
        Some((1.0, 3.0))
    );
}

/// In 1.26.60 the wait goal binds `on_complete`, and the base's `duration` is optional ("If not
/// provided, will default to an infinite duration").
#[test]
fn memory_wait_reads_on_complete_without_a_duration() {
    let (g, d) = goal::<goal::MemoryWait>(
        "minecraft:memory_behavior.wait",
        r#"{"priority": 1, "on_complete": [{"event": "demo:done", "target": "self"}]}"#,
        ConvertMode::Strict,
    );
    assert!(d.is_empty(), "{d:?}");
    assert_eq!(g.expect("kept").on_complete.as_ref().map(Vec::len), Some(1));
}

/// The members of the memory-goal base: `conditional_filters`, `chance_to_start`,
/// `retry_attempt_cooldown`, `duration` (an optional number or range).
const MEMORY_GOAL_BASE: &str = r#""conditional_filters": {"test": "is_family", "subject": "self", "value": "demo"}, "chance_to_start": 0.5, "retry_attempt_cooldown": 2, "duration": [1, 2]"#;

/// Every typed memory goal inherits the memory-goal base.
#[test]
fn every_memory_goal_takes_the_memory_goal_base() {
    for (key, own) in MEMORY_GOALS {
        let json = format!("{{{MEMORY_GOAL_BASE}, {own}}}");
        let (g, d) = strict(key, &json);
        assert!(g.is_some(), "{key}: {d:?}");
        assert!(d.is_empty(), "{key}: {d:?}");
    }
}

/// `look_at_entity` binds no `look_time` (its members: `look_distance`, `look_angle`,
/// `target_entity`).
#[test]
fn memory_look_at_entity_has_no_look_time() {
    let (_, d) = goal::<goal::MemoryLookAtEntity>(
        "minecraft:memory_behavior.look_at_entity",
        r#"{"look_distance": 6, "target_entity": "demo:player", "look_time": 5}"#,
        ConvertMode::Strict,
    );
    assert_finding(
        &d,
        "core/unrecognized_field",
        "look_time",
        Severity::Warning,
    );
}

/// `look_angle` is a two-component vector: the brain prototype's `[45, 45]` reads.
#[test]
fn memory_look_at_entity_reads_a_two_number_look_angle() {
    let json = r#"{"look_distance": 6, "look_angle": [45, 45], "duration": [1, 2], "target_entity": "demo:player"}"#;
    let (g, d) = goal::<goal::MemoryLookAtEntity>(
        "minecraft:memory_behavior.look_at_entity",
        json,
        ConvertMode::Strict,
    );
    assert!(d.is_empty(), "{d:?}");
    let g = g.expect("kept");
    assert_eq!(
        g.look_angle.as_ref().map(|v| (v.x, v.y)),
        Some((45.0, 45.0))
    );
}

/// A lone number is no `look_angle` vector.
#[test]
fn a_lone_number_is_no_memory_look_at_entity_look_angle() {
    let (g, d) = strict(
        "minecraft:memory_behavior.look_at_entity",
        r#"{"look_distance": 6, "look_angle": 90, "target_entity": "demo:player"}"#,
    );
    assert!(g.is_none(), "a lone number is no Vec2");
    assert_eq!(
        findings(&d),
        [(
            "core/invalid_type",
            Severity::Error,
            "look_angle".to_owned()
        )]
    );
}

/// `look_distance` and `target_entity` are required.
#[test]
fn memory_look_at_entity_requires_its_distance_and_target() {
    let (g, d) = strict(
        "minecraft:memory_behavior.look_at_entity",
        r#"{"look_angle": [90, 90]}"#,
    );
    assert!(g.is_none());
    assert_finding(
        &d,
        "core/missing_required_field",
        "look_distance",
        Severity::Error,
    );
    assert_finding(
        &d,
        "core/missing_required_field",
        "target_entity",
        Severity::Error,
    );
}

/// `follow_target` reads its `target_memory`, and binds `min_range`.
#[test]
fn memory_follow_target_reads_its_members() {
    let key = "minecraft:memory_behavior.follow_target";
    let json = r#"{"priority": 1, "target_memory": "demo:parent", "speed_modifier": 1.1}"#;
    let (g, d) = goal::<goal::MemoryFollowTarget>(key, json, ConvertMode::Strict);
    assert!(d.is_empty(), "{d:?}");
    let g = g.expect("kept");
    assert_eq!(g.priority(), 1);
    assert_eq!(g.target_memory, Some("demo:parent".to_owned()));
    assert_eq!(g.speed_modifier, Some(1.1));
    let (g, d) = goal::<goal::MemoryFollowTarget>(
        key,
        r#"{"target_memory": "demo:parent", "min_range": 1.5}"#,
        ConvertMode::Strict,
    );
    assert!(d.is_empty(), "{d:?}");
    assert_eq!(g.expect("kept").min_range, Some(1.5));
}

/// The sensor entries in the typed form; the `find_nearest_entity` entry is the experimental
/// brain prototype pack's (`demo_cube.json`).
#[test]
fn every_memory_sensor_reads_its_entries() {
    let key = "minecraft:memory_sensor.find_nearest_entity";
    let json = r#"{"sensor_entries": [{
        "name": "find_parent",
        "found_entity_memory": "minecraft:parent",
        "cooldown": 2,
        "search_range": [8.0, 4.0, 8.0],
        "conditional_filters": {"all_of": [{"test": "is_avoiding_mobs", "subject": "self", "value": false}]},
        "target_filters": {"all_of": [{"test": "is_family", "subject": "other", "value": "demo"}]}
    }]}"#;
    let (g, d) = goal::<goal::MemorySensorFindNearestEntity>(key, json, ConvertMode::Strict);
    assert!(d.is_empty(), "{d:?}");
    let entries = g.expect("kept").sensor_entries.expect("entries");
    assert_eq!(
        entries[0].search_range.as_ref().map(|v| (v.x, v.y, v.z)),
        Some((8.0, 4.0, 8.0))
    );

    let key = "minecraft:memory_sensor.find_nearest_block";
    let json = r#"{"sensor_entries": [{"cooldown": 1, "found_blockpos_memory": "demo:gold",
        "blocks": ["minecraft:gold_block", {"tags": "query.any_tag('stone')"}],
        "search_range": 16, "search_height": 4}]}"#;
    let (g, d) = goal::<goal::MemorySensorFindNearestBlock>(key, json, ConvertMode::Strict);
    assert!(d.is_empty(), "{d:?}");
    assert!(g.is_some());

    let key = "minecraft:memory_sensor.find_nearest_poi";
    let json = r#"{"sensor_entries": [{"name": "bed", "found_poi_memory": "demo:bed", "poi_name": "minecraft:bed", "search_radius": 16}]}"#;
    let (g, d) = goal::<goal::MemorySensorFindNearestPoi>(key, json, ConvertMode::Strict);
    assert!(d.is_empty() && g.is_some(), "{d:?}");

    let key = "minecraft:memory_sensor.game_event";
    let json = r#"{"sensor_entries": [{"radius": 16, "event_type": "GoatHorn",
        "source_entity_filters": {"test": "is_family", "subject": "other", "value": "player"},
        "response": {"event": "demo:heard", "setters": [{"memory": "demo:heard", "value": true}]}}]}"#;
    let (g, d) = goal::<goal::MemorySensorGameEvent>(key, json, ConvertMode::Strict);
    assert!(d.is_empty() && g.is_some(), "{d:?}");

    let key = "minecraft:memory_sensor.in_range_of_entity";
    let json = r#"{"sensor_entries": [{"cooldown": 0.5, "target_entity_memory": "demo:threat", "search_range": 8,
        "entered_range_response": {"event": "demo:near", "setters": [{"memory": "demo:near", "value": true}]},
        "exited_range_response": {"event": "demo:far"}}]}"#;
    let (g, d) = goal::<goal::MemorySensorInRangeOfEntity>(key, json, ConvertMode::Strict);
    assert!(d.is_empty(), "{d:?}");
    let entry = &g.expect("kept").sensor_entries.expect("entries")[0];
    let setters = entry
        .entered_range_response
        .as_ref()
        .and_then(|r| r.setters.as_ref());
    assert_eq!(setters.map(Vec::len), Some(1));
}

/// `sensor_entries` is required.
#[test]
fn a_memory_sensor_without_entries_is_refused() {
    let (g, d) = strict("minecraft:memory_sensor.in_range_of_entity", "{}");
    assert!(g.is_none(), "a sensor without entries is dropped");
    assert_finding(
        &d,
        "core/missing_required_field",
        "sensor_entries",
        Severity::Error,
    );
}

/// The ram and jump memory goals and the ram charge sensor at 1.26.50 with the Brain
/// Prototype, with their defaults.
#[test]
fn the_ram_and_jump_brain_goals_take_their_defaults() {
    use bedrock_addon_core::document::ComponentRef;
    use bedrock_addon_family_entity_server::component::EntityComponent as C;
    let (entity, _) = ram_and_jump_brain_goals_at_1_26_50();
    let typed_value = |key: &str| {
        entity.components.iter().find_map(|entry| match entry {
            ComponentRef::Typed { name, value, .. } if name == key => Some(value.clone()),
            _ => None,
        })
    };
    let Some(C::MemoryBehaviorRamAttack(ram)) =
        typed_value("minecraft:memory_behavior.ram_attack.ram")
    else {
        panic!("a ram attack");
    };
    assert!((ram.knockback_force() - 2.5).abs() < f32::EPSILON);
    assert!((ram.knockback_height() - 0.1).abs() < f32::EPSILON);
    assert!((ram.baby_knockback_modifier() - 1.0 / 3.0).abs() < f32::EPSILON);
    assert_eq!(ram.pre_ram_sound(), "undefined");
    let Some(C::MemoryBehaviorJumpToBlock(jump)) =
        typed_value("minecraft:memory_behavior.jump_to_block.hop")
    else {
        panic!("a jump");
    };
    assert!((jump.scale_factor() - 0.7).abs() < f32::EPSILON);
    let sensor = entity
        .components
        .get::<goal::MemorySensorFindRamChargePosition>()
        .expect("a sensor");
    let entry = &sensor.sensor_entries.as_ref().unwrap()[0];
    assert_eq!((entry.min_ram_distance(), entry.max_ram_distance()), (3, 7));
}

/// The typed range binds only `min` and `max` and has no other spelling: at a goal's typed
/// version `{range_min, range_max}` are unknown members of the range, refused under the
/// Document mask; the legacy schema readers' spelling is no part of the typed read.
#[test]
fn a_typed_goal_range_refuses_the_legacy_range_spelling() {
    for (key, json, at) in [
        (
            "minecraft:memory_behavior.wait",
            r#"{"duration": {"range_min": 1, "range_max": 2}}"#,
            "duration",
        ),
        (
            MOVE_TO_POSITION,
            r#"{"memory": "demo:spot", "interval": {"range_min": 1, "range_max": 2}}"#,
            "interval",
        ),
        (
            "minecraft:behavior.beg",
            r#"{"look_time": {"range_min": 2, "range_max": 4}}"#,
            "look_time",
        ),
    ] {
        let (g, d) = strict(key, json);
        assert!(g.is_none(), "{key}: {d:?}");
        for end in ["range_min", "range_max"] {
            assert!(
                d.iter().any(|f| f.code.id() == "core/unrecognized_field"
                    && f.severity == Severity::Error
                    && f.location.json_path.to_string() == format!("{at}/{end}")),
                "{key} {end}: {d:?}"
            );
        }
    }
}
