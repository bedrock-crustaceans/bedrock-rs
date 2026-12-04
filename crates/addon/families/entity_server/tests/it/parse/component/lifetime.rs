//! `tick_world`, `spawn_on_death`, `addrider`, `home`, `transformation`, `timer` and
//! `scale_by_age`: their values, defaults and refused input.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_family_entity_server::component::{
    Addrider, Home, RestrictionType, SpawnOnDeath, TickWorld,
};

use crate::common::component::*;

#[test]
fn tick_world_reads_its_schema_defaults() {
    let (value, _) = strict::<TickWorld>("{}");
    assert_eq!(value, TickWorld::default());
    assert_eq!(value.radius, 2);
    assert_eq!(value.distance_to_players, 128.0);
    assert!(value.never_despawn);
}

#[test]
fn tick_world_values_outside_their_bounds_are_refused_by_a_strict_read() {
    // the schema minimum / maximum of every typed field.
    for (text, member) in [
        (r#"{"radius": 7}"#, "radius"),
        (r#"{"radius": 1}"#, "radius"),
        (r#"{"distance_to_players": 64}"#, "distance_to_players"),
    ] {
        let (value, d) = read_as::<TickWorld>(text, ConvertMode::Strict);
        assert!(value.is_none(), "{text} is dropped");
        assert!(
            has(
                &d,
                |c| c.id() == "core/invalid_value",
                Severity::Error,
                member
            ),
            "{text}: {d:?}"
        );
    }
}

#[test]
fn tick_world_radius_outside_its_range_takes_the_default_in_the_lenient_conversion() {
    let (value, d) = lenient::<TickWorld>(r#"{"radius": 9, "never_despawn": false}"#);
    assert_eq!(value.radius, 2);
    assert!(!value.never_despawn);
    assert!(has(
        &d,
        |c| matches!(c.id(), "core/invalid_value"),
        // The typed bound is the crate's own in the lenient conversion.
        Severity::Info,
        "radius"
    ));
}

#[test]
fn spawn_on_death_reads_its_schema_defaults() {
    let (default, _) = strict::<SpawnOnDeath>("{}");
    assert_eq!(default, SpawnOnDeath::default());
    assert_eq!(default.entity_to_spawn, "self");
    assert_eq!(default.spawn_method, "spawned");
    assert!(default.inherit_parent_name);
}

#[test]
fn addrider_reads_its_riders() {
    let value = round_trip::<Addrider>(
        r#"{"riders": [{"entity_type": "minecraft:skeleton", "spawn_event": "minecraft:spawn_as_jockey"},
                       {"entity_type": "minecraft:chicken"}]}"#,
    );
    assert_eq!(value.riders.len(), 2);
    assert_eq!(value.riders[1].spawn_event, "");
}

#[test]
fn a_rider_without_an_entity_type_is_missing_a_required_member() {
    let (value, d) =
        read_as::<Addrider>(r#"{"riders": [{"spawn_event": "e"}]}"#, ConvertMode::Strict);
    assert!(value.is_none());
    assert!(
        has(
            &d,
            |c| c.id() == "core/missing_required_field",
            Severity::Error,
            "riders/0/entity_type"
        ),
        "{d:?}"
    );
}

/// Vanilla's 1.13.0 `spider.json` writes `{"entity_type": "minecraft:skeleton"}` at the component
/// root; its 1.26.50 copy writes `riders: [{entity_type}]`.
#[test]
fn the_lenient_conversion_reads_the_legacy_single_rider() {
    let (value, d) = lenient::<Addrider>(
        r#"{"entity_type": "minecraft:skeleton", "spawn_event": "minecraft:spawn_as_jockey"}"#,
    );
    assert!(d.is_empty(), "{d:?}");
    assert_eq!(value.riders.len(), 1);
    assert_eq!(value.riders[0].entity_type, "minecraft:skeleton");
    assert_eq!(value.riders[0].spawn_event, "minecraft:spawn_as_jockey");
}

#[test]
fn a_strict_read_does_not_know_the_legacy_single_rider() {
    let (strict, d) = strict::<Addrider>(r#"{"entity_type": "minecraft:skeleton"}"#);
    assert!(strict.riders.is_empty());
    assert!(has(
        &d,
        |c| matches!(c.id(), "core/unrecognized_field"),
        Severity::Warning,
        "entity_type"
    ));
}

#[test]
fn home_reads_each_restriction_type() {
    let value = round_trip::<Home>(
        r#"{"restriction_radius": 16, "restriction_type": "random_movement", "home_block_list": ["minecraft:bee_nest"]}"#,
    );
    assert_eq!(value.restriction_type, RestrictionType::RandomMovement);
    assert_eq!(value.home_block_list.len(), 1);
    let (all, _) = strict::<Home>(r#"{"restriction_type": "all_movement"}"#);
    assert_eq!(all.restriction_type, RestrictionType::AllMovement);
}

#[test]
fn home_refuses_an_unknown_restriction_type() {
    let (bad, d) = read_as::<Home>(r#"{"restriction_type": "some"}"#, ConvertMode::Strict);
    assert!(bad.is_none());
    assert!(
        has(
            &d,
            |c| c.id() == "core/invalid_enum_value",
            Severity::Error,
            "restriction_type"
        ),
        "{d:?}"
    );
}

// ---- transformation, timer, scale_by_age: read inside a document ----

/// The 1.26.50 template's `transformation` at 1.26.50 and at 1.26.40 (delay 15.0): the legacy
/// reader takes a number `delay` as its `value`.
#[test]
fn transformation_reads_a_number_delay_below_1_26_60() {
    for name in ["template_1_26_50.json", "template_1_26_50_at_1_26_40.json"] {
        let (components, found) = written_components(&engine(name));
        assert!(quiet(&found), "{name}: {found:#?}");
        let transformation = member(&components, "minecraft:transformation");
        assert_eq!(
            at(&transformation, "delay/value"),
            Some(json("15.0")),
            "{name}"
        );
    }
}

/// At 1.26.60 the structured `delay` and `add`.
#[test]
fn transformation_reads_its_structured_delay_at_1_26_60() {
    assert_members(
        "1.26.60",
        "minecraft:transformation",
        r#"{"into": "minecraft:villager<minecraft:spawn>", "begin_transform_sound": ["remedy"],
            "transformation_sound": ["unfect"], "keep_level": true,
            "add": {"component_groups": ["demo:a"]},
            "delay": {"value": 100, "block_assist_chance": 0.01, "block_radius": 4,
                      "block_chance": 0.3, "block_types": ["minecraft:bed"]}}"#,
        r#"{"into": "minecraft:villager<minecraft:spawn>", "keep_level": true,
            "add": {"component_groups": ["demo:a"]}, "delay": {"value": 100, "block_radius": 4}}"#,
    );
}

#[test]
fn transformation_reads_its_defaults() {
    for version in ["1.26.60", "1.26.50"] {
        assert_members(
            version,
            "minecraft:transformation",
            &engine("empty.json"),
            r#"{"drop_equipment": false, "drop_inventory": false, "preserve_equipment": false,
                "keep_owner": false, "keep_level": false,
                "delay": {"value": 0, "range_min": 0, "range_max": 0, "block_assist_chance": 0,
                          "block_radius": 0, "block_max": 0, "block_chance": 0, "block_types": []}}"#,
        );
    }
}

/// `transformation.into` is empty by default, its sounds and `add.component_groups` empty lists.
#[test]
fn transformation_names_nothing_by_default() {
    let transformation = written("1.26.60", "minecraft:transformation", "{}");
    for (key, expected) in [
        ("into", r#""""#),
        ("begin_transform_sound", "[]"),
        ("transformation_sound", "[]"),
        ("add/component_groups", "[]"),
    ] {
        assert_eq!(at(&transformation, key), Some(json(expected)), "{key}");
    }
}

/// `transformation.delay`'s constraints: `value`, `block_radius`, `block_max` at least 0, the two
/// chances within 0 ..= 1.
#[test]
fn a_transformation_delay_outside_its_bounds_is_refused_at_1_26_60() {
    assert_error_at(
        "1.26.60",
        "minecraft:transformation",
        r#"{"delay": {"block_chance": 2}}"#,
        "block_chance",
        "core/invalid_value",
    );
    assert_error_at(
        "1.26.60",
        "minecraft:transformation",
        r#"{"delay": {"value": -1}}"#,
        "value",
        "core/invalid_value",
    );
}

/// A transformation sound written as one name is its list below 1.26.60.
#[test]
fn a_lone_transformation_sound_is_a_list_below_1_26_60() {
    assert_members(
        "1.26.50",
        "minecraft:transformation",
        r#"{"transformation_sound": "unfect"}"#,
        r#"{"transformation_sound": ["unfect"]}"#,
    );
}

/// The typed reader expects an array.
#[test]
fn a_lone_transformation_sound_is_refused_at_1_26_60() {
    assert_error_at(
        "1.26.60",
        "minecraft:transformation",
        r#"{"transformation_sound": "unfect"}"#,
        "transformation_sound",
        "core/invalid_type",
    );
}

/// The 1.26.60 template's `timer`.
#[test]
fn timer_reads_its_values() {
    let (cereal, _) = written_components(&engine("template_1_26_60.json"));
    let timer = member(&cereal, "minecraft:timer");
    assert!(
        has_members(
            &timer,
            &json(
                r#"{"looping": false, "randomInterval": true, "time": {"min": 1, "max": 3},
                    "time_down_event": {"event": "minecraft:target_far_enough", "target": "self"},
                    "random_time_choices": []}"#
            )
        ),
        "{timer:?}"
    );
}

/// The defaults: `looping` and `randomInterval` true, no `time`, no choices.
#[test]
fn timer_reads_its_defaults() {
    for version in ["1.26.60", "1.26.50"] {
        let found = written(version, "minecraft:timer", &engine("empty.json"));
        assert!(
            has_members(
                &found,
                &json(r#"{"looping": true, "randomInterval": true, "random_time_choices": []}"#)
            ),
            "{version}: {found:?}"
        );
        assert_eq!(at(&found, "time"), None, "{version}");
    }
}

/// `timer.random_time_choices`: each a `value` and a `weight`.
#[test]
fn timer_reads_weighted_time_choices() {
    assert_members(
        "1.26.60",
        "minecraft:timer",
        r#"{"random_time_choices": [{"value": 1, "weight": 3}, {"value": 2.5, "weight": 1}]}"#,
        r#"{"random_time_choices": [{"value": 1, "weight": 3}, {"value": 2.5, "weight": 1}]}"#,
    );
}

/// A timer choice's `value` and `weight` are 0 by default, and a timer has no
/// `time_down_event`.
#[test]
fn a_timer_choice_and_its_event_read_their_defaults() {
    let timer = written(
        "1.26.60",
        "minecraft:timer",
        r#"{"random_time_choices": [{}]}"#,
    );
    assert_eq!(
        at(&timer, "random_time_choices/0"),
        Some(json(r#"{"value": 0, "weight": 0}"#))
    );
    assert_eq!(at(&timer, "time_down_event"), None);
}

/// The 1.26.60 template's `scale_by_age`: start 0.5, end 1.0.
#[test]
fn scale_by_age_reads_its_values() {
    let (components, _) = written_components(&engine("template_1_26_60.json"));
    assert_eq!(
        member(&components, "minecraft:scale_by_age"),
        json(r#"{"start_scale": 0.5, "end_scale": 1.0}"#)
    );
}

#[test]
fn scale_by_age_reads_its_defaults() {
    for version in ["1.26.60", "1.26.50"] {
        assert_eq!(
            written(version, "minecraft:scale_by_age", &engine("empty.json")),
            json(r#"{"start_scale": 1.0, "end_scale": 1.0}"#),
            "{version}"
        );
    }
}
