//! `jump.static`, `jump.dynamic`, `preferred_path`, `flocking`, `game_event_movement_tracking`,
//! `grows_crop`, `physics`, `collision_box`, `block_movement_slowdown_immunity`, the move
//! controls, `rail_movement`, `dash_action`, `buoyant`, `teleport`, `trail` and
//! `annotation.break_door`: their values, defaults and refused input.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Content;
use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_family_entity_server::component::{
    BlockMovementSlowdownImmunity, CollisionBox, Flocking, GameEventMovementTracking, GrowsCrop,
    JumpDynamic, JumpStatic, Physics, PreferredPath, SkipData,
};
use bedrock_addon_shared_shapes::BlockDescriptor;

use crate::common::component::*;
use crate::common::{cx, outcome};

#[test]
fn jump_static_reads_its_default_power() {
    let (jump, _) = strict::<JumpStatic>("{}");
    assert_eq!(jump.jump_power, 0.42);
}

#[test]
fn jump_dynamic_reads_its_default_skip_data() {
    let (dynamic, _) = strict::<JumpDynamic>("{}");
    assert_eq!(dynamic, JumpDynamic::default());
    assert_eq!(dynamic.regular_skip_data, SkipData::default());
    assert_eq!(dynamic.fast_skip_data.jump_delay, 30);
    assert_eq!(dynamic.fast_skip_data.height, 0.1);
}

#[test]
fn preferred_path_reads_block_sets() {
    let value = round_trip::<PreferredPath>(
        r#"{"max_fall_blocks": 1, "jump_cost": 5, "default_block_cost": 1.5,
            "preferred_path_blocks": [{"cost": 0, "blocks": ["minecraft:grass_path", {"name": "minecraft:stone_slab", "states": {"minecraft:vertical_half": "bottom"}}]},
                                      {"cost": 50, "blocks": [{"tags": "query.any_tag('fence')"}]}]}"#,
    );
    assert_eq!(value.preferred_path_blocks.len(), 2);
    assert_eq!(value.preferred_path_blocks[0].blocks.len(), 2);
    assert_eq!(value.preferred_path_blocks[1].cost, Some(50.0));
    assert!(matches!(
        value.preferred_path_blocks[1].blocks[0],
        BlockDescriptor::Tags { .. }
    ));
}

#[test]
fn preferred_path_falls_three_blocks_by_default() {
    assert_eq!(strict::<PreferredPath>("{}").0.max_fall_blocks, 3);
}

#[test]
fn flocking_reads_its_schema_defaults() {
    let (default, _) = strict::<Flocking>("{}");
    assert_eq!(default, Flocking::default());
    assert_eq!(default.separation_threshold, 2.0);
}

#[test]
fn game_event_movement_tracking_reads_its_defaults() {
    let (tracking, _) = strict::<GameEventMovementTracking>("{}");
    assert!(tracking.emit_move && tracking.emit_swim && !tracking.emit_flap);
}

#[test]
fn grows_crop_reads_its_defaults() {
    let (crop, _) = strict::<GrowsCrop>("{}");
    assert_eq!((crop.charges, crop.chance), (10, 0.0));
}

#[test]
fn physics_reads_its_defaults() {
    let (physics, _) = strict::<Physics>("{}");
    assert!(physics.has_collision && physics.has_gravity && !physics.push_towards_closest_space);
}

#[test]
fn collision_box_reads_its_defaults() {
    let (collision, _) = strict::<CollisionBox>("{}");
    assert_eq!((collision.width, collision.height), (0.6, 1.8));
}

#[test]
fn a_collision_box_outside_its_schema_range_is_refused_by_a_strict_read() {
    let (value, d) = read_as::<CollisionBox>(r#"{"width": 2e8}"#, ConvertMode::Strict);
    assert!(value.is_none(), "{d:?}");
    assert!(
        has(
            &d,
            |c| c.id() == "core/invalid_value",
            Severity::Error,
            "width"
        ),
        "{d:?}"
    );
}

#[test]
fn a_collision_box_outside_its_schema_range_takes_the_default_in_the_lenient_conversion() {
    let (value, _) = lenient::<CollisionBox>(r#"{"width": 2e8, "height": 3}"#);
    assert_eq!((value.width, value.height), (0.6, 3.0));
}

#[test]
fn block_movement_slowdown_immunity_reads_blocks() {
    let value = round_trip::<BlockMovementSlowdownImmunity>(
        r#"{"blocks": ["minecraft:powder_snow", {"tags": "query.any_tag('cobweb')"}]}"#,
    );
    assert_eq!(value.blocks.len(), 2);
}

// ---- the move controls, rail_movement, dash_action, buoyant: read inside a document ----

/// The game's 1.26.60 template at 1.26.60: every move control and the movement components read with the template's values, the members it
/// leaves out at their typed defaults.
#[test]
fn the_1_26_60_template_reads_the_move_controls_and_movement_components() {
    let (components, found) = written_components(&engine("template_1_26_60.json"));
    assert!(quiet(&found), "{found:#?}");
    let expect =
        |key: &str, value: &str| assert_eq!(member(&components, key), json(value), "{key}");
    expect("minecraft:movement.basic", r#"{"max_turn": 45.0}"#);
    expect(
        "minecraft:movement.sway",
        r#"{"max_turn": 30.0, "sway_frequency": 0.1, "sway_amplitude": 0.2}"#,
    );
    for key in [
        "minecraft:movement.skip",
        "minecraft:movement.generic",
        "minecraft:movement.amphibious",
        "minecraft:movement.fly",
        "minecraft:movement.hover",
    ] {
        expect(key, r#"{"max_turn": 45.0}"#);
    }
    expect(
        "minecraft:movement.jump",
        r#"{"max_turn": 30.0, "jump_delay": {"min": 0.1, "max": 0.2}}"#,
    );
    expect(
        "minecraft:movement.glide",
        r#"{"max_turn": 30.0, "start_speed": 0.5, "speed_when_turning": 0.6}"#,
    );
    expect(
        "minecraft:dash_action",
        r#"{"cooldown_time": 2, "horizontal_momentum": 154.0, "vertical_momentum": 0.1,
            "can_dash_underwater": true, "direction": "passenger"}"#,
    );
    expect("minecraft:rail_movement", r#"{"max_speed": 0.5}"#);
}

/// The DEFAULT lines of the move controls, `rail_movement`, `dash_action` and `buoyant`
/// `{}` at 1.26.60 and at 1.26.50.
#[test]
fn an_empty_movement_component_takes_the_typed_defaults() {
    let defaults = [
        ("minecraft:movement.basic", r#"{"max_turn": 30.0}"#),
        ("minecraft:movement.amphibious", r#"{"max_turn": 30.0}"#),
        ("minecraft:movement.generic", r#"{"max_turn": 30.0}"#),
        ("minecraft:movement.fly", r#"{"max_turn": 30.0}"#),
        ("minecraft:movement.hover", r#"{"max_turn": 30.0}"#),
        ("minecraft:movement.skip", r#"{"max_turn": 30.0}"#),
        (
            "minecraft:movement.glide",
            r#"{"max_turn": 30.0, "start_speed": 0.1, "speed_when_turning": 0.2}"#,
        ),
        (
            "minecraft:movement.sway",
            r#"{"max_turn": 30.0, "sway_frequency": 0.5, "sway_amplitude": 0.05}"#,
        ),
        (
            "minecraft:movement.jump",
            r#"{"max_turn": 30.0, "jump_delay": {"min": 0.0, "max": 0.0}}"#,
        ),
        ("minecraft:rail_movement", r#"{"max_speed": 0.4}"#),
        (
            "minecraft:dash_action",
            r#"{"cooldown_time": 1.0, "horizontal_momentum": 1.0, "vertical_momentum": 1.0,
                "can_dash_underwater": false, "direction": "entity"}"#,
        ),
        (
            "minecraft:buoyant",
            r#"{"base_buoyancy": 1.0, "apply_gravity": true, "movement_type": "waves",
                "big_wave_probability": 0.03, "big_wave_speed": 10.0, "liquid_blocks": [],
                "drag_down_on_buoyancy_removed": 0.0, "can_auto_step_from_liquid": false}"#,
        ),
    ];
    for version in ["1.26.60", "1.26.50"] {
        for (key, expected) in defaults {
            assert_eq!(
                written(version, key, &engine("empty.json")),
                json(expected),
                "{version} {key}"
            );
        }
    }
}

/// At 1.26.60 and its legacy twin at 1.26.50 (`BuoyancyTargetVersionDefinition_…`,
/// `BuoyancyLegacyVersionDefinition_…`): the typed values, `bobbing` the enum's 2.
#[test]
fn buoyant_reads_its_values_at_1_26_60_and_below() {
    let expected = json(
        r#"{"base_buoyancy": 0.5, "apply_gravity": false, "movement_type": "bobbing",
            "big_wave_probability": 0.8, "big_wave_speed": 5.2, "liquid_blocks": ["minecraft:water"],
            "drag_down_on_buoyancy_removed": 0.7, "can_auto_step_from_liquid": true}"#,
    );
    for version in ["1.26.60", "1.26.50"] {
        assert_eq!(
            written(version, "minecraft:buoyant", &engine("buoyant.json")),
            expected,
            "{version}"
        );
    }
}

/// Below 1.26.60 the definition loads with `movement_type` at `waves`; the legacy reader's
/// string node takes the name and the game logs no text for it, so the crate's own finding is an
/// information.
#[test]
fn an_invalid_buoyant_movement_type_reads_as_waves_below_1_26_60() {
    let (components, found) = written_components(&wrapped(
        "1.26.50",
        "minecraft:buoyant",
        &engine("buoyant_invalid_movement_type.json"),
    ));
    assert_eq!(
        member(&components, "minecraft:buoyant")
            .as_object()
            .and_then(|o| o.get("movement_type"))
            .cloned(),
        Some(json(r#""waves""#))
    );
    assert!(
        told(
            &found,
            "core/invalid_value",
            Severity::Info,
            "movement_type"
        ),
        "{found:#?}"
    );
}

#[test]
fn an_invalid_buoyant_movement_type_is_refused_at_1_26_60() {
    let found = outcome(
        &wrapped(
            "1.26.60",
            "minecraft:buoyant",
            &engine("buoyant_invalid_movement_type.json"),
        ),
        &cx(),
    )
    .diagnostics;
    assert!(
        told(
            &found,
            "core/invalid_enum_value",
            Severity::Error,
            "minecraft:buoyant/movement_type"
        ),
        "{found:#?}"
    );
}

// ---- teleport, trail, annotation.break_door ----

/// The 1.26.60 template's `teleport` with `teleports_on_projectile_hit`.
#[test]
fn teleport_reads_its_values() {
    let (components, _) = written_components(&engine("template_1_26_60.json"));
    let teleport = member(&components, "minecraft:teleport");
    assert!(
        has_members(
            &teleport,
            &json(
                r#"{"random_teleports": false, "teleports_on_projectile_hit": true,
                    "min_random_teleport_time": 2.5, "max_random_teleport_time": 8.0,
                    "random_teleport_cube": [12, 8, 10], "target_distance": 20.0,
                    "target_teleport_chance": 0.75, "light_teleport_chance": 0.2,
                    "dark_teleport_chance": 0.4}"#
            )
        ),
        "{teleport:?}"
    );
}

/// The defaults, light and dark chances 0.01 among them.
#[test]
fn teleport_reads_its_defaults() {
    for version in ["1.26.60", "1.26.50"] {
        assert_members(
            version,
            "minecraft:teleport",
            &engine("empty.json"),
            r#"{"random_teleports": true, "teleports_on_projectile_hit": false,
                "min_random_teleport_time": 0, "max_random_teleport_time": 20,
                "random_teleport_cube": [32, 16, 32], "target_distance": 16,
                "target_teleport_chance": 1, "light_teleport_chance": 0.01,
                "dark_teleport_chance": 0.01}"#,
        );
    }
}

#[test]
fn teleport_has_no_projectile_filter_by_default() {
    assert_eq!(
        at(
            &written("1.26.60", "minecraft:teleport", "{}"),
            "projectile_filter"
        ),
        None
    );
}

/// 1.26.70 adds `on_teleport_sound`, `target_teleport_distance`, `target_teleport_offset` and
/// `can_teleport_into_liquid`, each read with its default when absent.
#[test]
fn teleport_reads_the_1_26_70_members() {
    assert_members(
        "1.26.70",
        "minecraft:teleport",
        r#"{"on_teleport_sound": "pop", "target_teleport_distance": {"min": 8, "max": 12},
            "target_teleport_offset": [2, 4, 2], "can_teleport_into_liquid": true}"#,
        r#"{"on_teleport_sound": "pop", "target_teleport_distance": {"min": 8, "max": 12},
            "target_teleport_offset": [2, 4, 2], "can_teleport_into_liquid": true}"#,
    );
    assert_members(
        "1.26.70",
        "minecraft:teleport",
        "{}",
        r#"{"on_teleport_sound": "teleport", "target_teleport_distance": {"min": 16, "max": 16},
            "target_teleport_offset": [4, 8, 4], "can_teleport_into_liquid": false}"#,
    );
}

/// `target_teleport_distance` is within -32 ..= 32 at each end, `target_teleport_offset` within
/// 0 ..= 32 on each axis.
#[test]
fn teleport_1_26_70_members_outside_their_bounds_are_refused() {
    assert_error_at(
        "1.26.70",
        "minecraft:teleport",
        r#"{"target_teleport_distance": {"min": -40, "max": 16}}"#,
        "target_teleport_distance/min",
        "core/invalid_value",
    );
    assert_error_at(
        "1.26.70",
        "minecraft:teleport",
        r#"{"target_teleport_offset": [4, 33, 4]}"#,
        "target_teleport_offset/1",
        "core/invalid_value",
    );
}

/// The 1.26.60 legacy reader of teleport binds the `snake_case` names only, and the game knows
/// none of `randomTeleports` … `darkTeleportChance` but `lightTeleportChance`, which only the 1.2
/// enderman fixer reads. Below 1.26.60 the component keeps its defaults.
#[test]
fn teleport_s_camel_case_spellings_leave_the_defaults_below_1_26_60() {
    let value = r#"{"randomTeleports": false, "minRandomTeleportTime": 1, "maxRandomTeleportTime": 2,
            "randomTeleportCube": [1, 2, 3], "targetDistance": 4, "lightTeleportChance": 0.5,
            "darkTeleportChance": 0.6}"#;
    let (components, _) = written_components(&wrapped("1.26.50", "minecraft:teleport", value));
    let (defaults, _) = written_components(&wrapped("1.26.50", "minecraft:teleport", "{}"));
    assert_eq!(
        member(&components, "minecraft:teleport"),
        member(&defaults, "minecraft:teleport")
    );
}

#[test]
fn a_camel_case_teleport_spelling_refuses_the_entity_at_1_26_60() {
    let value = r#"{"lightTeleportChance": 0.5}"#;
    let refused = outcome(&wrapped("1.26.60", "minecraft:teleport", value), &cx());
    assert!(refused.value.is_none());
    assert_error_at(
        "1.26.60",
        "minecraft:teleport",
        value,
        "minecraft:teleport/lightTeleportChance",
        "core/unrecognized_field",
    );
}

/// A 1.26.60 trail with `radius` 2 and two replaceable blocks is the 1.26.70 `square` of extent 2
/// whose placement condition names the two blocks.
#[test]
fn trail_1_26_60_radius_and_replaceable_blocks_read_as_the_1_26_70_shape() {
    assert_members(
        "1.26.60",
        "minecraft:trail",
        &engine("trail.json"),
        r#"{"shape": "square", "extent": 2,
            "placement_conditions": [{"y_offset": 0, "block_types": ["minecraft:water", "minecraft:air"]}]}"#,
    );
}

/// At 1.26.40 the legacy reader ignores `radius` and `replaceable_blocks`: the trail is the
/// default `corners` of extent 0 on air.
#[test]
fn trail_ignores_its_radius_and_replaceable_blocks_below_1_26_60() {
    let (components, found) = written_components(&wrapped(
        "1.26.40",
        "minecraft:trail",
        &engine("trail_one_replaceable_block.json"),
    ));
    let trail = member(&components, "minecraft:trail");
    assert_eq!(at(&trail, "shape"), Some(json(r#""corners""#)));
    assert_eq!(at(&trail, "extent"), Some(json("0")));
    assert_eq!(
        at(&trail, "placement_conditions"),
        Some(json(
            r#"[{"y_offset": 0, "block_types": ["minecraft:air"]}]"#
        ))
    );
    assert!(quiet(&found), "{found:#?}");
}

#[test]
fn trail_reads_its_defaults() {
    for version in ["1.26.70", "1.26.60", "1.26.50"] {
        assert_members(
            version,
            "minecraft:trail",
            &engine("empty.json"),
            r#"{"block_type": "air", "offset": [0, 0, 0], "shape": "corners", "extent": 0,
                "placement_checks": "block", "place_only_on_block_position_change": false,
                "placement_conditions": [{"y_offset": 0, "block_types": ["minecraft:air"]}]}"#,
        );
    }
}

#[test]
fn trail_has_no_placement_filter_by_default() {
    assert_eq!(
        at(
            &written("1.26.70", "minecraft:trail", "{}"),
            "placement_filter"
        ),
        None
    );
}

/// The `minecraft:sulfur_cube_cold` group of the vanilla 1.26.70 sulfur cube holds a trail with
/// every 1.26.70 member.
#[test]
fn trail_1_26_70_reads_every_member() {
    let text = crate::common::vanilla("sulfur_cube_1_26_70.json");
    let (entity, found) = crate::common::stable(&text, &cx());
    assert!(quiet(&found), "{found:#?}");
    let written = json(&entity.to_json().expect("the entity writes"));
    let trail = at(
        &written,
        "minecraft:entity/component_groups/minecraft:sulfur_cube_cold/minecraft:trail",
    )
    .expect("the trail is written");
    assert!(
        has_members(
            &trail,
            &json(
                r#"{"block_type": "minecraft:frosted_ice", "shape": "circle", "extent": 3,
                    "offset": [0, -1, 0], "place_only_on_block_position_change": true,
                    "placement_checks": "standard",
                    "placement_filter": {"all_of": [{"test": "on_ground"},
                                                    {"test": "is_riding", "value": false}]},
                    "placement_conditions": [
                        {"y_offset": 0, "block_types": [
                            {"name": "minecraft:water", "states": {"liquid_depth": 0}},
                            {"name": "minecraft:flowing_water", "states": {"liquid_depth": 0}}]},
                        {"y_offset": 1, "block_types": ["minecraft:air"]}]}"#
            )
        ),
        "{trail:?}"
    );
}

/// `trail.radius` is within −1 ..= 16 (`BasicNumericConstraint<int>::min(-1).max(16)`).
#[test]
fn a_trail_radius_outside_its_bounds_is_refused_at_1_26_60() {
    assert_error_at(
        "1.26.60",
        "minecraft:trail",
        r#"{"radius": 17}"#,
        "radius",
        "core/invalid_value",
    );
    assert_error_at(
        "1.26.60",
        "minecraft:trail",
        r#"{"radius": -2}"#,
        "radius",
        "core/invalid_value",
    );
}

/// `extent` is within 0 ..= 16 at 1.26.70 and `y_offset` within −16 ..= 16.
#[test]
fn trail_1_26_70_members_outside_their_bounds_are_refused() {
    for (value, tail) in [
        (r#"{"extent": 17}"#, "extent"),
        (r#"{"extent": -1}"#, "extent"),
        (
            r#"{"placement_conditions": [{"y_offset": 17, "block_types": ["minecraft:air"]}]}"#,
            "placement_conditions/0/y_offset",
        ),
        (
            r#"{"placement_conditions": [{"y_offset": 0, "block_types": []}]}"#,
            "placement_conditions/0/block_types",
        ),
        (r#"{"placement_conditions": []}"#, "placement_conditions"),
    ] {
        assert_error_at(
            "1.26.70",
            "minecraft:trail",
            value,
            tail,
            "core/invalid_value",
        );
    }
}

/// The game checks no range of `offset` when it loads a trail (it clamps each axis to 16 blocks
/// when the trail is placed), so an axis far outside is read and written back as written.
#[test]
fn a_trail_offset_beyond_16_blocks_is_read_and_written_as_written() {
    assert_members(
        "1.26.70",
        "minecraft:trail",
        r#"{"offset": [40, 0, -40]}"#,
        r#"{"offset": [40, 0, -40]}"#,
    );
}

/// At 1.26.60: 3.5 seconds from `normal`.
#[test]
fn annotation_break_door_reads_its_values() {
    assert_eq!(
        written(
            "1.26.60",
            "minecraft:annotation.break_door",
            &engine("break_door.json")
        ),
        json(r#"{"break_time": 3.5, "min_difficulty": "normal"}"#)
    );
}

/// At 1.26.50: 5.0 seconds from `easy`.
#[test]
fn annotation_break_door_reads_its_values_below_1_26_60() {
    assert_eq!(
        written(
            "1.26.50",
            "minecraft:annotation.break_door",
            &engine("break_door_easy.json")
        ),
        json(r#"{"break_time": 5.0, "min_difficulty": "easy"}"#)
    );
}

/// The defaults: 12 seconds from `hard` (the game's `DEFAULT_BREAK_TIME` and
/// `DEFAULT_MIN_DIFFICULTY`).
#[test]
fn annotation_break_door_reads_its_defaults() {
    for version in ["1.26.60", "1.26.50"] {
        assert_eq!(
            written(
                version,
                "minecraft:annotation.break_door",
                &engine("empty.json")
            ),
            json(r#"{"break_time": 12.0, "min_difficulty": "hard"}"#),
            "{version}"
        );
    }
}

#[test]
fn a_string_break_time_is_refused_at_1_26_60() {
    assert_error_at(
        "1.26.60",
        "minecraft:annotation.break_door",
        &engine("break_door_string_time.json"),
        "break_time",
        "core/invalid_type",
    );
}
