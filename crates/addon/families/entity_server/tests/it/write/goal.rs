//! Write: the AI goals. What a goal writes back: the form it read, its unknown members, and
//! the mob descriptor beside its twin in `wither_target_highest_damage`.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Content;
use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_family_entity_server::component;
use bedrock_addon_family_entity_server::goal::{self, AvoidMobType};
use bedrock_addon_json::JsonPath;

use crate::common::goal::{
    ENTITY_TYPES_WITH_EVERY_MEMBER, VANILLA_1_26_60_WITH_TYPED_GOALS, assert_finding, errors,
    findings, goal, json, round_trip, wither, written_json, written_json_with,
};
use crate::common::{cx, stable, vanilla};

/// Every vanilla 1.26.60 file with a goal typed at 1.26.60 writes back what it read.
#[test]
fn the_vanilla_1_26_60_entities_read_back_equal_after_writing() {
    for name in VANILLA_1_26_60_WITH_TYPED_GOALS {
        let (entity, _) = stable(&vanilla(&format!("{name}.json")), &cx());
        let (again, _) = stable(&entity.to_json().unwrap(), &cx());
        assert_eq!(again, entity, "{name}: the written entity reads back");
    }
}

/// `move_to_liquid.material_type` writes back the spelling read.
#[test]
fn move_to_liquid_material_writes_back_the_spelling_read() {
    const KEY: &str = "minecraft:behavior.move_to_liquid";
    for text in ["any", "Water", "LAVA"] {
        let json = format!(r#"{{"material_type": "{text}"}}"#);
        let d = round_trip::<goal::MoveToLiquid>(KEY, &json, ConvertMode::Strict);
        assert!(d.is_some_and(|d| d.is_empty()));
        let (g, _) = goal::<goal::MoveToLiquid>(KEY, &json, ConvertMode::Strict);
        let written = bedrock_addon_json::to_text(g.as_ref().expect("kept")).expect("writes");
        assert!(written.contains(&format!("\"{text}\"")), "{written}");
    }
}

/// `swim_up_for_breath.material_type` writes back the spelling read.
#[test]
fn swim_up_for_breath_material_writes_back_the_spelling_read() {
    const KEY: &str = "minecraft:behavior.swim_up_for_breath";
    for text in ["water", "Water", "LAVA", "any"] {
        let json = format!(r#"{{"material_type": "{text}"}}"#);
        let d = round_trip::<goal::SwimUpForBreath>(KEY, &json, ConvertMode::Strict);
        assert!(d.is_some_and(|d| d.is_empty()), "{text}");
        let (g, _) = goal::<goal::SwimUpForBreath>(KEY, &json, ConvertMode::Strict);
        let written = bedrock_addon_json::to_text(g.as_ref().expect("kept")).expect("writes");
        assert!(written.contains(&format!("\"{text}\"")), "{written}");
    }
}

/// Unknown members are kept and written back.
#[test]
fn unknown_goal_members_are_kept_and_written_back() {
    let text = r#"{"priority": 1, "speed_multiplier": 1.25, "demo_member": [1, 2]}"#;
    let (g, d) = goal::<goal::Breed>("minecraft:behavior.breed", text, ConvertMode::Strict);
    assert_finding(
        &d,
        "core/unrecognized_field",
        "demo_member",
        Severity::Warning,
    );
    assert_eq!(
        written_json_with(&g.expect("kept"), d.unknown()),
        json(text)
    );
}

/// Vectors take `[x, y, z]` and `{x, y, z}` and round trip in both forms.
#[test]
fn a_vector_round_trips_in_both_forms() {
    for json in [
        r#"{"search_area": [6, 2, 6]}"#,
        r#"{"search_area": {"x": 6, "y": 2}}"#,
    ] {
        let d = round_trip::<goal::OfferFlower>(
            "minecraft:behavior.offer_flower",
            json,
            ConvertMode::Strict,
        )
        .expect("kept");
        assert!(d.is_empty(), "{json}: {d:?}");
    }
}

/// A vector's object form keeps the members it does not define, reports them and writes them
/// back.
#[test]
fn a_vector_object_keeps_and_writes_back_an_unknown_member() {
    const KEY: &str = "minecraft:behavior.drop_item_for";
    let json = r#"{"target_range": {"x": 6, "y": 6, "z": 6, "w": 1}}"#;
    let d = round_trip::<goal::DropItemFor>(KEY, json, ConvertMode::Strict).expect("kept");
    assert_finding(
        &d,
        "core/unrecognized_field",
        "target_range/w",
        Severity::Warning,
    );
    let (g, _) = goal::<goal::DropItemFor>(KEY, json, ConvertMode::Strict);
    let range = g.expect("kept").target_range.expect("target_range");
    assert!(range.extra.get("w").is_some());
}

/// The goal `T` read strictly from `json` under `key`, written back on one line.
fn written<T>(key: &str, json: &str) -> String
where
    T: bedrock_addon_core::document::Component<Set = component::EntityComponent>
        + bedrock_addon_json::ToJson,
{
    let (g, d) = goal::<T>(key, json, ConvertMode::Strict);
    assert!(errors(&d).is_empty(), "{d:?}");
    let text = bedrock_addon_json::to_text(g.as_ref().expect("kept")).expect("writes");
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Both forms of a vector write back as read, a missing coordinate written as 0.
#[test]
fn a_vector_is_written_in_the_form_read() {
    const KEY: &str = "minecraft:behavior.drop_item_for";
    assert_eq!(
        written::<goal::DropItemFor>(KEY, r#"{"target_range": [1, 2.5, 3]}"#),
        r#"{ "target_range": [ 1.0, 2.5, 3.0 ] }"#
    );
    assert_eq!(
        written::<goal::DropItemFor>(KEY, r#"{"target_range": {"z": 0.1, "x": 2}}"#),
        r#"{ "target_range": { "x": 2.0, "y": 0.0, "z": 0.1 } }"#
    );
    assert_eq!(
        written::<goal::MemoryLookAtEntity>(
            "minecraft:memory_behavior.look_at_entity",
            r#"{"look_distance": 1, "look_angle": {"y": 30}, "target_entity": "t"}"#
        ),
        r#"{ "look_distance": 1.0, "look_angle": { "x": 0.0, "y": 30.0 }, "target_entity": "t" }"#
    );
}

const AVOID_MOB_TYPE: &str = "minecraft:behavior.avoid_mob_type";

/// A component descriptor read from `{"max_dist": 24}`, as written back.
const DEFAULTS_AT_24: &str = r#"{"check_if_outnumbered": false, "cooldown": 0, "max_dist": 24,
    "max_flee": 10, "max_height": -1, "must_see_forget_duration": 3, "priority": 0,
    "reevaluate_description": false, "sprint_speed_multiplier": 1, "walk_speed_multiplier": 1}"#;

/// A component descriptor read from `{"zzz": 1}`, written back with the member kept.
const DEFAULTS_AND_ZZZ: &str = r#"{"check_if_outnumbered": false, "cooldown": 0, "max_dist": 16,
    "max_flee": 10, "max_height": -1, "must_see_forget_duration": 3, "priority": 0,
    "reevaluate_description": false, "sprint_speed_multiplier": 1, "walk_speed_multiplier": 1,
    "zzz": 1}"#;

/// The component writes every member of the descriptor it read.
#[test]
fn the_component_descriptor_writes_every_member_back() {
    let (value, _) = wither(ENTITY_TYPES_WITH_EVERY_MEMBER, ConvertMode::Strict);
    assert_eq!(
        written_json(&value.expect("kept")),
        json(
            r#"{"priority": 0, "control_flags": [], "entity_types": [{"check_if_outnumbered": true,
                "cooldown": 2, "filters": {"test": "is_family", "subject": "other", "value": "monster"},
                "max_dist": 8, "max_flee": 4, "max_height": 2, "must_see": true,
                "must_see_forget_duration": 5, "priority": 1, "reevaluate_description": true,
                "sprint_speed_multiplier": 1.5, "walk_speed_multiplier": 0.5}]}"#
        )
    );
}

/// A goal writes every member of the descriptor it read.
#[test]
fn the_goal_descriptor_writes_every_member_back() {
    let (value, _) = goal::<AvoidMobType>(
        AVOID_MOB_TYPE,
        ENTITY_TYPES_WITH_EVERY_MEMBER,
        ConvertMode::Strict,
    );
    assert_eq!(
        written_json(&value.expect("kept")),
        json(ENTITY_TYPES_WITH_EVERY_MEMBER)
    );
}

/// The component's descriptor members are plain with defaults: every default is written back,
/// `must_see` (an `Option`) and `filters` aside.
#[test]
fn the_component_descriptor_writes_its_defaults_back() {
    let (value, _) = wither(
        r#"{"entity_types": [{"max_dist": 24}]}"#,
        ConvertMode::Strict,
    );
    assert_eq!(
        written_json(&value.expect("kept")),
        json(&format!(
            r#"{{"priority": 0, "control_flags": [], "entity_types": [{DEFAULTS_AT_24}]}}"#
        ))
    );
}

/// The goal's descriptor members are `Option`s: only what was written is written back.
#[test]
fn the_goal_descriptor_writes_back_what_it_read() {
    let (value, _) = goal::<AvoidMobType>(
        AVOID_MOB_TYPE,
        r#"{"entity_types": [{"max_dist": 24}]}"#,
        ConvertMode::Strict,
    );
    assert_eq!(
        written_json(&value.expect("kept")),
        json(r#"{"entity_types": [{"max_dist": 24}]}"#)
    );
}

/// A member a descriptor does not define is reported and kept, and written back, in the
/// component as in a goal.
#[test]
fn the_component_descriptor_keeps_an_unknown_member() {
    let (value, d) = wither(r#"{"entity_types": [{"zzz": 1}]}"#, ConvertMode::Strict);
    assert_eq!(
        findings(&d),
        [(
            "core/unrecognized_field",
            Severity::Warning,
            "entity_types/0/zzz".to_owned()
        )]
    );
    let first = JsonPath::of_keys(["entity_types"]).index(0);
    assert!(d.unknown().get(&first, "zzz").is_some());
    assert_eq!(
        written_json_with(&value.expect("kept"), d.unknown()),
        json(&format!(
            r#"{{"priority": 0, "control_flags": [], "entity_types": [{DEFAULTS_AND_ZZZ}]}}"#
        ))
    );
}

/// One descriptor in a goal is written back as an object.
#[test]
fn one_goal_descriptor_is_written_as_an_object() {
    let (value, _) = goal::<AvoidMobType>(
        AVOID_MOB_TYPE,
        r#"{"entity_types": {"max_dist": 24}}"#,
        ConvertMode::Strict,
    );
    let value = value.expect("kept");
    assert!(matches!(
        value.entity_types,
        Some(goal::EntityTypes::One(_))
    ));
    assert_eq!(
        written_json(&value),
        json(r#"{"entity_types": {"max_dist": 24}}"#)
    );
}

/// One descriptor is written back as an object, a list as a list, in the component.
#[test]
fn one_component_descriptor_is_written_as_an_object_and_a_list_as_a_list() {
    let (value, _) = wither(r#"{"entity_types": {"max_dist": 24}}"#, ConvertMode::Strict);
    let value = value.expect("kept");
    assert!(matches!(value.entity_types, component::EntityTypes::One(_)));
    assert_eq!(
        written_json(&value),
        json(&format!(
            r#"{{"priority": 0, "control_flags": [], "entity_types": {DEFAULTS_AT_24}}}"#
        ))
    );
    let (value, _) = wither(
        r#"{"entity_types": [{"max_dist": 24}]}"#,
        ConvertMode::Strict,
    );
    assert_eq!(
        written_json(&value.expect("kept")),
        json(&format!(
            r#"{{"priority": 0, "control_flags": [], "entity_types": [{DEFAULTS_AT_24}]}}"#
        ))
    );
}
