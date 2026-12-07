//! The upgrade steps, one `Upgrade::upgrade` per fixture under `tests/fixtures/upgrade/`
//! (`<name>.before.json` at the step's source version, `<name>.after.json` at its target).

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::testing::same_line;
use bedrock_addon_core::diagnostic::{Code, Severity};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{Upgrade, VersionStruct};
use bedrock_addon_family_entity_server::codes as entity_codes;
#[allow(
    clippy::wildcard_imports,
    reason = "one module per struct of the chain"
)]
use bedrock_addon_family_entity_server::history::*;
use bedrock_addon_json::Value;

use bedrock_addon_core::document::Content;

use crate::common::step::{
    REMOVED_BY_UPGRADE, Run, payload_of, quiet, removed, run_text, step, texts, warned,
};
use crate::common::{cx, fixture, json, latest_components, vanilla};

#[test]
fn the_step_from_1_8_0_inserts_the_boss_component() {
    let found = step::<v1_8_0::Entity>("1_8_0_boss_wither", Run::default());
    assert!(found.is_empty(), "{found:#?}");
    step::<v1_8_0::Entity>("1_8_0_boss_ender_dragon", Run::default());
    step::<v1_8_0::Entity>("1_8_0_boss_custom", Run::default());
}

#[test]
fn the_step_from_1_10_0_inserts_is_hidden_when_invisible_for_the_player() {
    quiet::<v1_10_0::Entity>(&[
        "1_10_0_player_hidden",
        "1_10_0_player_hidden_kept",
        "1_10_0_player_hidden_custom",
    ]);
}

#[test]
fn the_step_from_1_11_0_inserts_water_movement_by_identifier() {
    quiet::<v1_11_0::Entity>(&[
        "1_11_0_water_movement_panda",
        "1_11_0_water_movement_polar_bear",
        "1_11_0_water_movement_turtle",
        "1_11_0_water_movement_turtle_absent",
        "1_11_0_water_movement_custom",
    ]);
}

#[test]
fn the_step_from_1_12_0_tells_what_it_drops_of_the_triggers_it_rewrites() {
    let found = step::<v1_12_0::Entity>("1_12_0_triggers_custom", Run::default());
    // `hurt_when_wet: false` and the scheduler entry without `scheduled_event` are dropped with
    // our text; the members `on_interact` hides are lost. Each is at the member as the file
    // has it, in the element of its list; the `deals_damage: false` of the `fall` trigger that
    // `fall_damage: 0.5` replaces by `true` is told as dropped.
    assert_eq!(
        removed(&found),
        [
            "entity_server/component_removed_by_upgrade",
            REMOVED_BY_UPGRADE,
            REMOVED_BY_UPGRADE
        ],
        "{found:#?}"
    );
    // The last is a note (INFO): the game's own fixer writes over the member.
    assert_eq!(
        texts(&found),
        [
            "components/minecraft:damage_sensor/deals_damage | field dropped",
            "component_groups/g1/minecraft:hurt_when_wet | `minecraft:hurt_when_wet` was removed by the 1.13.0 upgrade",
            "component_groups/g1/minecraft:interact/0/event | `event` was removed by the 1.13.0 upgrade",
            "component_groups/g1/minecraft:scheduler/scheduled_events/1 | `scheduled_events` was removed by the 1.13.0 upgrade",
        ]
    );
    assert_eq!(
        found.iter().next().map(|f| f.severity),
        Some(Severity::Info)
    );
}

#[test]
fn the_step_from_1_12_0_rewrites_vanilla_s_mobs_without_a_finding() {
    quiet::<v1_12_0::Entity>(&[
        "1_12_0_iron_golem",
        "1_12_0_zombie_experience",
        "1_12_0_sheep_experience",
        "1_12_0_salmon_flocking",
        "1_12_0_turtle_lightning_appended",
    ]);
}

#[test]
fn the_step_from_1_12_0_notes_the_turtle_s_own_lightning_multiplier_it_replaces() {
    // The turtle's own `damage_multiplier` of the lightning trigger is the fixer's to
    // replace by 2000: noted at the trigger as the file has it, an
    // element of the sensor's list.
    let found = step::<v1_12_0::Entity>("1_12_0_turtle_lightning", Run::default());
    let noted: Vec<String> = found
        .iter()
        .map(|f| format!("{} {:?} {}", f.code.id(), f.severity, f.location.json_path))
        .collect();
    assert_eq!(
        noted,
        [
            "core/dropped_field Info minecraft:entity/components/minecraft:damage_sensor/0/damage_multiplier"
        ]
    );
}

#[test]
fn the_step_from_1_12_0_gives_the_pufferfish_its_puff_state_machine_and_no_mob_family() {
    let before = r#"{"format_version": "1.12.0", "minecraft:entity": {
        "description": {"identifier": "minecraft:pufferfish"},
        "components": {"minecraft:type_family": {"family": ["fish"]}},
        "component_groups": {"minecraft:pufferfish_puffed": {}, "minecraft:pufferfish_deflated": {}, "keep": {}},
        "events": {"minecraft:on_puff": {}, "minecraft:on_deflate": {}, "minecraft:entity_spawned": {}, "keep": {}}
    }}"#;
    let (out, found) = run_text::<v1_12_0::Entity>(before, Run::default(), &cx());
    assert!(found.is_empty(), "{found:#?}");
    let payload = out.as_object().unwrap();
    let groups = payload
        .get("component_groups")
        .unwrap()
        .as_object()
        .unwrap();
    let names: Vec<&str> = groups.keys().map(String::as_str).collect();
    assert_eq!(
        names,
        [
            "keep",
            "minecraft:normal_puff",
            "minecraft:half_puff_inflate",
            "minecraft:half_puff_deflate",
            "minecraft:start_deflate",
            "minecraft:full_puff",
            "minecraft:deflate_sensor"
        ]
    );
    let events = payload.get("events").unwrap().as_object().unwrap();
    assert_eq!(events.len(), 7);
    let components = payload.get("components").unwrap();
    assert_eq!(
        components.as_object().unwrap().get("minecraft:type_family"),
        Some(&json(r#"{"family": ["fish"]}"#))
    );
}

/// A string `family` becomes `[s, "mob"]` at the component root. The game writes a nested
/// `minecraft:type_family` member and leaves `family` alone; the crate writes the family at the
/// root instead.
#[test]
fn the_step_from_1_12_0_appends_mob_to_a_string_family_at_the_component_root() {
    let before = r#"{"format_version": "1.12.0", "minecraft:entity": {
        "description": {"identifier": "x:a"},
        "components": {"minecraft:type_family": {"family": "monster"}}
    }}"#;
    let (out, found) = run_text::<v1_12_0::Entity>(before, Run::default(), &cx());
    assert!(found.is_empty(), "{found:#?}");
    let family = out
        .as_object()
        .and_then(|p| p.get("components"))
        .and_then(Value::as_object)
        .and_then(|c| c.get("minecraft:type_family"))
        .cloned()
        .unwrap();
    assert_eq!(family, json(r#"{"family": ["monster", "mob"]}"#));
}

/// section B (vanilla: "an element without `scheduled_event` becomes null"): a
/// `scheduled_events` element without `scheduled_event` is dropped with `DroppedField`; vanilla
/// leaves a `null` element.
#[test]
fn the_step_from_1_12_0_drops_a_scheduled_event_without_its_member() {
    let before = r#"{"format_version": "1.12.0", "minecraft:entity": {
        "description": {"identifier": "x:a"},
        "components": {"minecraft:scheduler": {"scheduled_events": [{"scheduled_event": {"event": "x:e"}}, {"weight": 1}]}}
    }}"#;
    let (out, found) = run_text::<v1_12_0::Entity>(before, Run::default(), &cx());
    assert_eq!(removed(&found), [REMOVED_BY_UPGRADE], "{found:#?}");
    let scheduler = out
        .as_object()
        .and_then(|p| p.get("components"))
        .and_then(Value::as_object)
        .and_then(|c| c.get("minecraft:scheduler"))
        .cloned()
        .unwrap();
    assert_eq!(
        scheduler,
        json(r#"{"scheduled_events": [{"event": "x:e"}]}"#)
    );
}

#[test]
fn the_step_from_1_13_0_tells_each_melee_member_it_removes() {
    let found = step::<v1_13_0::Entity>("1_13_0_bee_melee", Run::default());
    assert_eq!(removed(&found), [REMOVED_BY_UPGRADE; 4]);
    let melee = "components/minecraft:behavior.melee_attack";
    assert_eq!(
        texts(&found),
        [
            "look_distance",
            "untrackable_cooldown_delay",
            "target_tracking",
            "target_dist"
        ]
        .map(|m| format!("{melee}/{m} | `{m}` was removed by the 1.15.0 upgrade"))
    );
}

#[test]
fn the_step_from_1_13_0_tells_the_one_melee_member_it_removes_of_the_blaze_and_the_wolf() {
    for name in ["1_13_0_blaze_wolf_horse", "1_13_0_blaze", "1_13_0_wolf"] {
        let found = step::<v1_13_0::Entity>(name, Run::default());
        assert_eq!(removed(&found), [REMOVED_BY_UPGRADE], "{name}");
    }
}

#[test]
fn the_step_from_1_13_0_tells_the_circle_around_anchor_chance_it_replaces() {
    // Diagnostics: the old member a group loses without a replacement warns.
    for name in [
        "1_13_0_circle_around_anchor",
        "1_13_0_circle_only_in_a_group",
    ] {
        let found = step::<v1_13_0::Entity>(name, Run::default());
        let expected: &[&str] = if name.ends_with("anchor") {
            &[REMOVED_BY_UPGRADE]
        } else {
            &[]
        };
        assert_eq!(removed(&found), expected, "{name}");
        // The fixture's own `radius_adjustment_chance` in `components` is replaced by what
        // the fixer makes of `radius_change_chance`: told, as INFO.
        let notes: Vec<String> = found
            .iter()
            .filter(|finding| finding.severity == Severity::Info)
            .map(|finding| finding.location.json_path.to_string())
            .collect();
        // And the removal of `radius_change_chance`, an information.
        let expected_notes: &[&str] = if name.ends_with("anchor") {
            &[
                "minecraft:entity/component_groups/g/minecraft:behavior.circle_around_anchor/radius_change_chance",
                "minecraft:entity/components/minecraft:behavior.circle_around_anchor/radius_adjustment_chance",
            ]
        } else {
            &[]
        };
        assert_eq!(notes, expected_notes, "{name}");
        for finding in found
            .iter()
            .filter(|finding| finding.severity != Severity::Info)
        {
            assert_eq!(
                finding.location.json_path.to_string(),
                "minecraft:entity/component_groups/g/minecraft:behavior.circle_around_anchor/radius_change_chance"
            );
            assert_eq!(
                finding.to_string().rsplit(" | ").next(),
                Some("`radius_change_chance` was removed by the 1.15.0 upgrade")
            );
        }
    }
}

#[test]
fn the_step_from_1_13_0_rewrites_swim_wander_damage_sensor_and_spawn_entity_without_a_finding() {
    quiet::<v1_13_0::Entity>(&[
        "1_13_0_fish_swim_wander",
        "1_13_0_mob_keeps_damage_sensor",
        "1_13_0_spawn_entity",
    ]);
}

#[test]
fn the_step_from_1_13_0_tells_the_two_search_counts_it_removes() {
    let found = step::<v1_13_0::Entity>("1_13_0_search_count", Run::default());
    assert_eq!(removed(&found), [REMOVED_BY_UPGRADE, REMOVED_BY_UPGRADE]);
}

#[test]
fn the_step_from_1_13_0_tells_each_damage_sensor_it_does_not_add() {
    let found = step::<v1_13_0::Entity>("1_13_0_snowball_damage_sensor", Run::default());
    let sensor = Code::from(&entity_codes::DAMAGE_SENSOR_NOT_ADDED);
    assert_eq!(
        sensor.to_string(),
        "The component minecraft:damage_sensor will not be added to this entity as it won't work unless the format version is 1.15 or greater."
    );
    // One finding at every location.
    assert_eq!(
        found
            .iter()
            .map(|d| (d.code.clone(), d.location.json_path.to_string()))
            .collect::<Vec<_>>(),
        [
            (
                sensor.clone(),
                "minecraft:entity/components/minecraft:damage_sensor".to_owned()
            ),
            (
                sensor,
                "minecraft:entity/component_groups/g/minecraft:damage_sensor".to_owned()
            ),
        ]
    );
}

#[test]
fn the_step_from_1_15_0_rewrites_despawn_and_persistence_without_a_finding() {
    quiet::<v1_15_0::Entity>(&[
        "1_15_0_instant_despawn",
        "1_15_0_cow_despawn",
        "1_15_0_zombie_despawn",
        "1_15_0_drowned_despawn",
        "1_15_0_cod_despawn",
        "1_15_0_persistent_no_despawn",
    ]);
}

#[test]
fn the_panic_damage_sources_of_the_step_from_1_15_0_are_kept_through_the_chain() {
    // Through the whole chain, the 1.20.80 -> 1.21.0 op (`damage_sources: ["all"]` when
    // absent) leaves the list the 1.15.0 op wrote.
    let text = fixture("upgrade/1_15_0_instant_despawn.before.json");
    let (entity, _) = crate::common::stable(&text, &cx());
    let written = json(&bedrock_addon_core::document::Content::to_json(&entity).unwrap());
    let panic = payload_of(&written)
        .as_object()
        .and_then(|p| p.get("components"))
        .and_then(Value::as_object)
        .and_then(|c| c.get("minecraft:behavior.panic"))
        .and_then(Value::as_object)
        .and_then(|p| p.get("damage_sources"))
        .cloned();
    assert_eq!(panic, Some(json(r#"["fire", "fire_tick", "magma"]"#)));
}

/// The `minecraft:navigation.walk` of `text` loaded through the whole chain.
fn navigation(text: &str, cx: &LoadContext) -> (Option<Value>, Option<Value>) {
    let (entity, _) = crate::common::stable(text, cx);
    let written =
        crate::common::json(&bedrock_addon_core::document::Content::to_json(&entity).unwrap());
    let payload = payload_of(&written);
    let payload = payload.as_object().unwrap();
    let get = |section: Option<&Value>| {
        section
            .and_then(Value::as_object)
            .and_then(|s| s.get("minecraft:navigation.walk"))
            .cloned()
    };
    let group = payload
        .get("component_groups")
        .and_then(Value::as_object)
        .and_then(|g| g.get("g"));
    (get(payload.get("components")), get(group))
}

#[test]
fn the_door_annotation_op_sets_using_door_annotation_by_the_original_version() {
    let document = |version: &str, member: &str, rest: &str| {
        format!(
            r#"{{"format_version": "{version}", "minecraft:entity": {{"description": {{"identifier": "demo:x"}},
            "components": {{"minecraft:navigation.walk": {{{member}}}}},
            "component_groups": {{"g": {{"minecraft:navigation.walk": {{}}}}}}{rest}}}}}"#
        )
    };
    let walk =
        |version: &str, rest: &str| document(version, r#""using_door_annotation": false"#, rest);
    // Below 1.10.0 the op writes `false` into a component that had no member, so a missing op
    // would show.
    let (components, group) = navigation(&document("1.8.0", "", ""), &cx());
    assert_eq!(
        components,
        Some(json(r#"{"using_door_annotation": false}"#))
    );
    assert_eq!(group, Some(json("{}")), "groups are not visited");
    let (components, _) = navigation(&walk("1.21.0", ""), &cx());
    assert_eq!(components, Some(json(r#"{"using_door_annotation": true}"#)));
    let (components, _) = navigation(&walk("1.21.0", r#", "do_not_upgrade": true"#), &cx());
    assert_eq!(
        components,
        Some(json(r#"{"using_door_annotation": false}"#))
    );
    let (components, _) = navigation(&walk("1.26.50", ""), &cx());
    assert_eq!(
        components,
        Some(json(r#"{"using_door_annotation": false}"#))
    );
}

#[test]
fn the_step_from_1_13_0_drops_the_silverfish_s_attack_interval_and_tells_it() {
    let before = r#"{"format_version": "1.13.0", "minecraft:entity": {"description": {"identifier": "minecraft:silverfish"},
        "components": {"minecraft:behavior.nearest_attackable_target": {"entity_types": [{"attack_interval": 10}]}}}}"#;
    let (out, found) = run_text::<v1_13_0::Entity>(before, Run::default(), &cx());
    let components = out.as_object().unwrap().get("components").unwrap();
    assert_eq!(
        components,
        &json(r#"{"minecraft:behavior.nearest_attackable_target": {"entity_types": [{}]}}"#)
    );
    assert_eq!(removed(&found), [REMOVED_BY_UPGRADE]);
}

#[test]
fn the_step_from_1_16_0_splits_move_towards_restriction_and_tells_what_it_drops() {
    quiet::<v1_16_0::Entity>(&[
        "1_16_0_restriction_split_dweller",
        "1_16_0_restriction_split_guardian",
    ]);
    let found = step::<v1_16_0::Entity>("1_16_0_restriction_split_custom", Run::default());
    assert_eq!(
        removed(&found),
        [
            "entity_server/component_removed_by_upgrade",
            "entity_server/component_removed_by_upgrade"
        ]
    );
    let goal = "minecraft:behavior.move_towards_restriction";
    assert_eq!(
        texts(&found),
        ["components", "component_groups/g"]
            .map(|at| format!("{at}/{goal} | `{goal}` was removed by the 1.16.100 upgrade"))
    );
}

#[test]
fn the_step_from_1_16_0_leaves_a_custom_boat_alone() {
    quiet::<v1_16_0::Entity>(&["1_16_0_boat_bubble_columns_custom"]);
}

#[test]
fn the_step_from_1_16_0_gives_the_boat_its_floating_and_bubble_column_groups() {
    let before = r#"{"format_version": "1.16.0", "minecraft:entity": {"description": {"identifier": "minecraft:boat"},
        "components": {"minecraft:rideable": {"seat_count": 2}}}}"#;
    let (out, found) = run_text::<v1_16_0::Entity>(before, Run::default(), &cx());
    assert!(found.is_empty(), "{found:#?}");
    let payload = out.as_object().unwrap();
    let groups = payload
        .get("component_groups")
        .unwrap()
        .as_object()
        .unwrap();
    for name in [
        "minecraft:floating",
        "minecraft:can_ride",
        "minecraft:above_bubble_column_down",
        "minecraft:above_bubble_column_up",
    ] {
        assert!(groups.contains_key(name), "{name}");
    }
    assert_eq!(
        groups.get("minecraft:can_ride"),
        Some(&json(r#"{"minecraft:rideable": {"seat_count": 2}}"#))
    );
    let components = payload.get("components").unwrap().as_object().unwrap();
    for name in [
        "minecraft:buoyant",
        "minecraft:timer",
        "minecraft:out_of_control",
        "minecraft:inside_block_notifier",
    ] {
        assert!(components.contains_key(name), "{name}");
    }
    assert_eq!(payload.get("events").unwrap().as_object().unwrap().len(), 4);
}

#[test]
fn the_step_from_1_16_0_rewrites_components_and_tells_foot_size_removed() {
    let found = step::<v1_16_0::Entity>("1_16_0_component_rewrites", Run::default());
    assert_eq!(
        removed(&found),
        ["entity_server/component_removed_by_upgrade"]
    );
    assert_eq!(
        texts(&found),
        [
            "components/minecraft:foot_size | `minecraft:foot_size` was removed by the 1.16.100 upgrade"
        ]
    );
}

#[test]
fn the_step_from_1_16_100_splits_the_knockback_roar_strength() {
    quiet::<v1_16_100::Entity>(&["1_16_100_knockback_roar_v1"]);
}

#[test]
fn the_step_from_1_16_200_renames_scaffolding_climber_to_block_climber() {
    quiet::<v1_16_200::Entity>(&["1_16_200_block_climber"]);
}

#[test]
fn the_step_from_1_17_10_splits_the_knockback_roar_strength_with_the_new_vertical_default() {
    quiet::<v1_17_10::Entity>(&["1_17_10_knockback_roar_v2"]);
}

#[test]
fn the_step_from_1_17_20_removes_controlling_seat_and_tells_it() {
    let found = step::<v1_17_20::Entity>("1_17_20_controlling_seat", Run::default());
    assert_eq!(removed(&found), [REMOVED_BY_UPGRADE]);
    assert_eq!(
        texts(&found),
        [
            "components/minecraft:rideable/controlling_seat | `controlling_seat` was removed by the 1.18.0 upgrade"
        ]
    );
}

#[test]
fn the_step_from_1_18_0_rewrites_the_ocelot_s_events() {
    quiet::<v1_18_0::Entity>(&[
        "1_18_0_ocelot_events",
        "1_18_0_ocelot_no_event",
        "1_18_0_ocelot_events_custom",
    ]);
}

#[test]
fn the_step_from_1_18_10_wraps_the_go_home_events_in_arrays() {
    quiet::<v1_18_10::Entity>(&["1_18_10_go_home_arrays"]);
}

/// The game writes `""`; the crate writes `{}`, which reads as the same defaults.
#[test]
fn the_step_from_1_18_20_inserts_the_player_s_exhaustion_values() {
    quiet::<v1_18_20::Entity>(&[
        "1_18_20_player_exhaustion",
        "1_18_20_player_exhaustion_kept",
    ]);
}

#[test]
fn the_step_from_1_18_30_lets_the_sleeping_mobs_sleep_while_riding() {
    quiet::<v1_18_30::Entity>(&["1_18_30_sleep_riding"]);
}

#[test]
fn the_step_from_1_19_0_adds_the_daytime_filter_and_auto_step() {
    quiet::<v1_19_0::Entity>(&[
        "1_19_0_flowers_and_auto_step",
        "1_19_0_horse_untouched",
        "1_19_0_enderman_auto_step",
    ]);
}

#[test]
fn the_step_from_1_19_0_gives_the_slime_and_the_magma_cube_their_area_attack() {
    quiet::<v1_19_0::Entity>(&["1_19_0_magma_cube_area_attack", "1_19_0_slime_area_attack"]);
}

#[test]
fn the_step_from_1_19_0_creates_no_slime_size_group_the_document_lacks() {
    // A size group the document lacks is not created.
    let before = r#"{"format_version": "1.19.0", "minecraft:entity": {"description": {"identifier": "minecraft:slime"},
        "components": {}, "component_groups": {"minecraft:slime_small": {}}}}"#;
    let (out, found) = run_text::<v1_19_0::Entity>(before, Run::default(), &cx());
    assert!(found.is_empty(), "{found:#?}");
    let groups = out
        .as_object()
        .and_then(|p| p.get("component_groups"))
        .and_then(Value::as_object)
        .unwrap();
    let names: Vec<&str> = groups.keys().map(String::as_str).collect();
    assert_eq!(names, ["minecraft:slime_small"]);
}

#[test]
fn the_step_from_1_19_50_adds_the_trade_with_player_filters() {
    quiet::<v1_19_50::Entity>(&["1_19_50_trade_with_player"]);
}

#[test]
fn the_step_from_1_19_50_replaces_the_witch_s_shooter_and_potions() {
    let before = r#"{"format_version": "1.19.50", "minecraft:entity": {"description": {"identifier": "minecraft:witch"},
        "components": {"minecraft:shooter": {"def": "minecraft:splash_potion", "aux_val": 23}}}}"#;
    let (out, found) = run_text::<v1_19_50::Entity>(before, Run::default(), &cx());
    // The document's own shooter is replaced by the fixer's: told, as INFO.
    assert!(warned(&found).is_empty(), "{found:#?}");
    assert_eq!(
        found
            .iter()
            .map(|d| (d.severity, d.location.json_path.to_string()))
            .collect::<Vec<_>>(),
        [(
            Severity::Info,
            "minecraft:entity/components/minecraft:shooter".to_owned()
        )]
    );
    let components = out
        .as_object()
        .unwrap()
        .get("components")
        .unwrap()
        .as_object()
        .unwrap();
    let shooter = components
        .get("minecraft:shooter")
        .unwrap()
        .as_object()
        .unwrap();
    assert_eq!(shooter.get("power"), Some(&json("0.75")));
    assert_eq!(shooter.get("aux_val"), Some(&json("23")));
    let projectiles = shooter.get("projectiles").unwrap().as_array().unwrap();
    let aux: Vec<_> = projectiles
        .iter()
        .map(|p| p.as_object().unwrap().get("aux_val").cloned().unwrap())
        .collect();
    assert_eq!(aux, [json("17"), json("25"), json("34")]);
    let potions = components
        .get("minecraft:behavior.drink_potion")
        .unwrap()
        .as_object()
        .unwrap()
        .get("potions")
        .unwrap()
        .as_array()
        .unwrap();
    let ids: Vec<_> = potions
        .iter()
        .map(|p| p.as_object().unwrap().get("id").cloned().unwrap())
        .collect();
    assert_eq!(ids, [json("19"), json("12"), json("21"), json("14")]);
}

#[test]
fn the_step_from_1_19_50_leaves_a_custom_entity_s_shooter_alone() {
    let twin = r#"{"format_version": "1.19.50", "minecraft:entity": {"description": {"identifier": "demo:custom"},
        "components": {"minecraft:shooter": {"def": "minecraft:splash_potion", "aux_val": 23}}}}"#;
    let (out, found) = run_text::<v1_19_50::Entity>(twin, Run::default(), &cx());
    assert!(found.is_empty(), "{found:#?}");
    assert_eq!(
        out.as_object().unwrap().get("components"),
        Some(&json(
            r#"{"minecraft:shooter": {"def": "minecraft:splash_potion", "aux_val": 23}}"#
        ))
    );
}

#[test]
fn the_step_from_1_19_60_writes_the_boostable_speed_multiplier() {
    quiet::<v1_19_60::Entity>(&["1_19_60_boostable"]);
}

#[test]
fn the_step_from_1_20_0_moves_a_vanilla_entity_sensor_into_subsensors() {
    quiet::<v1_20_0::Entity>(&["1_20_0_entity_sensor_subsensors"]);
}

#[test]
fn the_step_from_1_20_60_turns_a_vanilla_subsensor_range_into_a_pair() {
    quiet::<v1_20_60::Entity>(&["1_20_60_subsensor_range"]);
}

#[test]
fn the_step_from_1_20_70_writes_interact_slots_and_spawn_category_without_a_finding() {
    quiet::<v1_20_70::Entity>(&[
        "1_20_70_interact_slots_spawn_category",
        "1_20_70_spawn_category_custom",
        "1_20_70_spawn_category_kept",
    ]);
}

#[test]
fn a_null_description_at_1_20_70_is_refused_for_its_missing_identifier() {
    // A null `description` gets nothing: the source struct refuses the payload (no
    // identifier), so the step never runs and the file is skipped, as vanilla
    // skips an entity without an identifier.
    let text = r#"{"format_version": "1.20.70", "minecraft:entity": {"description": null, "components": {}}}"#;
    let outcome = crate::common::outcome(text, &cx());
    assert!(outcome.value.is_none());
    assert_eq!(
        crate::common::codes(&outcome.diagnostics, Severity::Warning),
        ["core/missing_identifier"]
    );
}

#[test]
fn the_step_from_1_20_80_gives_panic_all_damage_sources() {
    quiet::<v1_20_80::Entity>(&["1_20_80_panic_sources"]);
}

#[test]
fn the_step_from_1_21_0_inserts_the_armor_slot_mapping() {
    quiet::<v1_21_0::Entity>(&["1_21_0_armor_slot_mapping"]);
}

#[test]
fn the_step_from_1_21_10_rewrites_the_dolphin_s_follow_owner() {
    quiet::<v1_21_10::Entity>(&["1_21_10_follow_owner_dolphin"]);
}

#[test]
fn the_step_from_1_21_20_tells_the_lookat_member_it_removes() {
    let found = step::<v1_21_20::Entity>("1_21_20_looked_at_home_damage_sensor", Run::default());
    assert_eq!(removed(&found), [REMOVED_BY_UPGRADE]);
    assert_eq!(
        texts(&found),
        [
            "components/minecraft:lookat/allow_invulnerable | `allow_invulnerable` was removed by the 1.21.40 upgrade"
        ]
    );
}

#[test]
fn the_step_from_1_21_20_rewrites_the_fishing_hook_and_the_arrow_without_a_finding() {
    quiet::<v1_21_20::Entity>(&["1_21_20_fishing_hook", "1_21_20_arrow"]);
}

#[test]
fn the_step_from_1_21_40_inserts_renders_when_invisible_for_the_spider_and_the_strider() {
    quiet::<v1_21_40::Entity>(&["1_21_40_spider", "1_21_40_strider"]);
}

#[test]
fn the_step_from_1_21_60_writes_float_wander_defaults_and_the_boat_s_collidable() {
    quiet::<v1_21_60::Entity>(&["1_21_60_float_wander", "1_21_60_boat_collidable"]);
}

#[test]
fn the_step_from_1_21_70_moves_vanilla_leashable_distances_into_a_preset() {
    quiet::<v1_21_70::Entity>(&["1_21_70_leashable_presets"]);
}

#[test]
fn the_step_from_1_21_80_removes_a_null_group_with_the_game_s_text() {
    let found = step::<v1_21_80::Entity>("1_21_80_null_groups", Run::default());
    let legacy = [(
        "entity_server/null_group_removed",
        "component group 'gone' is null and was removed",
    )];
    let codes: Vec<_> = found.iter().map(|d| d.code.clone()).collect();
    assert!(
        codes.len() == legacy.len()
            && codes
                .iter()
                .zip(&legacy)
                .all(|(code, (name, line))| same_line(code, name, line)),
        "{codes:?}"
    );
}

#[test]
fn the_step_from_1_21_89_writes_the_leashable_and_breedable_defaults() {
    quiet::<v1_21_89::Entity>(&["1_21_89_leashable_breed"]);
}

#[test]
fn the_step_from_1_21_90_notes_the_enderman_s_own_chance_it_replaces() {
    // The fixture's own `chance: 9` is replaced by the step's 0.05: told as dropped.
    let found = step::<v1_21_90::Entity>("1_21_90_enderman_renames", Run::default());
    assert_eq!(
        texts(&found),
        ["components/minecraft:behavior.enderman_take_block/chance | field dropped"]
    );
}

#[test]
fn the_step_from_1_21_100_turns_dash_into_dash_action_with_free_camera() {
    quiet::<v1_21_100::Entity>(&["1_21_100_free_camera_dash"]);
}

#[test]
fn the_step_from_1_21_110_inserts_the_projectile_markers() {
    quiet::<v1_21_110::Entity>(&["1_21_110_projectile_markers"]);
}

#[test]
fn the_step_from_1_21_120_moves_result_items_and_intervals() {
    quiet::<v1_21_120::Entity>(&["1_21_120_ageable_breedable_interval"]);
}

#[test]
fn the_step_from_1_21_130_splits_breedable() {
    quiet::<v1_21_130::Entity>(&["1_21_130_breedable_split"]);
}

#[test]
fn the_step_from_1_21_130_tells_target_distance_removed_and_skip_data_replaced() {
    // `target_distance` is removed without a replacement: a `DroppedField` information, the
    // game's upgrade drops it silently.
    // The fixture's own `regular_skip_data` is replaced by the step's: told as dropped
    // (a note, INFO: the game's step writes over it).
    let found = step::<v1_21_130::Entity>("1_21_130_look_at_interact_jump", Run::default());
    assert_eq!(warned(&found), Vec::<&str>::new());
    let noted: Vec<String> = found
        .iter()
        .filter(|f| f.severity == Severity::Info)
        .map(|f| format!("{} {}", f.code.id(), f.location.json_path))
        .collect();
    assert!(
        noted.contains(
            &"core/dropped_field minecraft:entity/components/minecraft:jump.dynamic/regular_skip_data"
                .to_owned()
        ),
        "{noted:?}"
    );
    assert!(
        noted.iter().any(
            |n| n.starts_with("entity_server/member_removed_by_upgrade ")
                && n.ends_with("/target_distance")
        ),
        "{noted:?}"
    );
    assert_eq!(
        found
            .iter()
            .next()
            .unwrap()
            .to_string()
            .rsplit(" | ")
            .next(),
        Some("`target_distance` was removed by the 1.26.0 upgrade")
    );
}

#[test]
fn the_step_from_1_21_130_renames_members_of_typed_components() {
    quiet::<v1_21_130::Entity>(&["1_21_130_typed_to_typed"]);
}

#[test]
fn the_step_from_1_26_0_rewrites_buoyant_and_splits_pushable() {
    quiet::<v1_26_0::Entity>(&["1_26_0_buoyant_pushable"]);
}

#[test]
fn the_step_from_1_26_10_inserts_uses_legacy_friction() {
    quiet::<v1_26_10::Entity>(&["1_26_10_legacy_friction"]);
}

#[test]
fn do_not_upgrade_skips_the_legacy_friction_insert() {
    // Skipped with `do_not_upgrade`.
    let before = r#"{"format_version": "1.26.10", "minecraft:entity": {"description": {"identifier": "demo:x"},
        "components": {}, "do_not_upgrade": true}}"#;
    let (out, _) = run_text::<v1_26_10::Entity>(before, Run::default(), &cx());
    assert_eq!(
        out.as_object().unwrap().get("components"),
        Some(&json("{}"))
    );
}

/// The game's 1.26.20 writes 2.0 / 1.3 / 1.5 / 1.0 with a runtime ×0.4; the crate writes the
/// products.
#[test]
fn the_step_from_1_26_10_writes_the_egg_s_knockback_rules() {
    quiet::<v1_26_10::Entity>(&["1_26_10_knockback_rules_egg"]);
}

#[test]
fn the_step_from_1_26_10_notes_the_drowned_s_own_knockback_rules_it_replaces() {
    // The drowned's own `apply_knockback_rules` is replaced by the fixer's: told, as INFO.
    let found = step::<v1_26_10::Entity>("1_26_10_knockback_rules_drowned", Run::default());
    assert!(warned(&found).is_empty(), "{found:#?}");
    assert_eq!(
        found
            .iter()
            .map(|d| (d.severity, d.location.json_path.to_string()))
            .collect::<Vec<_>>(),
        [(
            Severity::Info,
            "minecraft:entity/components/minecraft:apply_knockback_rules".to_owned()
        )]
    );
}

#[test]
fn the_iron_golem_s_knockback_rules_are_the_constants_of_its_original_version() {
    // The iron golem of at 1.19.0: the constants of 1.18.30 and later.
    let at_1_19_0 = Run {
        original: Some(FormatVersion::new(1, 19, 0)),
        skip_section_a: false,
    };
    let found = step::<v1_26_10::Entity>("1_26_10_knockback_rules_iron_golem", at_1_19_0);
    assert!(found.is_empty(), "{found:#?}");
    // An iron golem originally below 1.18.30 gets the older constants.
    let before = r#"{"format_version": "1.26.10", "minecraft:entity": {"description": {"identifier": "minecraft:iron_golem"}, "components": {}}}"#;
    let old = Run {
        original: Some(FormatVersion::new(1, 16, 0)),
        skip_section_a: false,
    };
    let (out, _) = run_text::<v1_26_10::Entity>(before, old, &cx());
    let rules = out
        .as_object()
        .unwrap()
        .get("components")
        .unwrap()
        .as_object()
        .unwrap()
        .get("minecraft:apply_knockback_rules")
        .cloned();
    assert_eq!(
        rules,
        Some(json(
            r#"{"presets": [{"horizontal_power": 0.8, "vertical_power": 1.6, "vertical_velocity_cap": 0.8, "check_if_target_is_immersed_in_water": false}]}"#
        ))
    );
}

#[test]
fn the_step_from_1_26_10_renames_follow_target_captain_to_follow_target_leader() {
    quiet::<v1_26_10::Entity>(&["1_26_10_follow_target_leader"]);
}

#[test]
fn the_step_from_1_26_20_writes_the_knockback_preset_defaults() {
    quiet::<v1_26_20::Entity>(&["1_26_20_to_1_26_30"]);
}

#[test]
fn the_step_from_1_26_30_notes_the_on_attack_its_on_kill_replaces() {
    // The `on_attack` of `melee_attack` that its `on_kill` replaces is told as dropped.
    let found = step::<v1_26_30::Entity>("1_26_30_on_kill_overlap", Run::default());
    let codes: Vec<_> = found.iter().map(|d| d.code.clone()).collect();
    assert!(
        codes.len() == 2
            && codes[0] == Code::from(&core_codes::DROPPED_FIELD)
            && same_line(
                &codes[1],
                "entity_server/not_a_valid_value",
                "'bogus' is not a valid 'should_bounce' value."
            ),
        "{codes:?}"
    );
    assert_eq!(
        found.iter().next().unwrap().location.json_path.to_string(),
        "minecraft:entity/components/minecraft:behavior.melee_attack/on_attack"
    );
}

#[test]
fn the_step_from_1_26_30_migrates_the_old_shapes_without_a_finding() {
    quiet::<v1_26_30::Entity>(&["1_26_30_shape_migrations"]);
}

#[test]
fn the_step_from_1_26_30_keeps_the_interval_pair_over_the_scalar_and_tells_the_drop() {
    // Both forms: the pair wins, the scalar is dropped.
    let before = r#"{"format_version": "1.26.30", "minecraft:entity": {"description": {"identifier": "demo:x"},
        "components": {"minecraft:behavior.ranged_attack": {"attack_interval": 2, "attack_interval_min": 1}}}}"#;
    let (out, found) = run_text::<v1_26_30::Entity>(before, Run::default(), &cx());
    assert_eq!(removed(&found), [REMOVED_BY_UPGRADE]);
    assert_eq!(
        texts(&found),
        [
            "components/minecraft:behavior.ranged_attack/attack_interval | `attack_interval` was removed by the 1.26.40 upgrade"
        ]
    );
    let goal = out
        .as_object()
        .unwrap()
        .get("components")
        .unwrap()
        .as_object()
        .unwrap()
        .get("minecraft:behavior.ranged_attack")
        .cloned();
    assert_eq!(
        goal,
        Some(json(r#"{"attack_interval": {"min": 1, "max": 0}}"#))
    );
}

#[test]
fn the_step_from_1_26_40_builds_attack_range_and_names_the_projectile_anchors() {
    let before = r#"{"format_version": "1.26.40", "minecraft:entity": {"description": {"identifier": "demo:x"},
        "components": {"minecraft:behavior.ranged_attack": {"priority": 2, "attack_radius": 15, "attack_radius_min": 4, "attack_interval": {"min": 1, "max": 3}},
                       "minecraft:projectile": {"anchor": 1}},
        "component_groups": {"a": {"minecraft:projectile": {"anchor": 0}}, "b": {"minecraft:projectile": {"anchor": 2}}, "c": {"minecraft:projectile": {"anchor": 7}}}}}"#;
    let (out, found) = run_text::<v1_26_40::Entity>(before, Run::default(), &cx());
    let payload = out.as_object().unwrap();
    // The step converts to the typed structs: the expected members are compared as the newest
    // struct writes them.
    assert_eq!(
        payload.get("components"),
        Some(&latest_components(
            r#"{"minecraft:behavior.ranged_attack": {"priority": 2, "attack_range": {"min": 4, "max": 15}, "attack_interval": {"min": 1, "max": 3}, "in_range_movement_mode": "hold_position"},
                "minecraft:projectile": {"anchor": "eye_height", "multiple_targets": true}, "minecraft:uses_legacy_ambient_sounds": {}}"#
        ))
    );
    let groups = payload
        .get("component_groups")
        .unwrap()
        .as_object()
        .unwrap();
    for (name, anchor) in [("a", "origin"), ("b", "middle"), ("c", "origin")] {
        assert_eq!(
            groups.get(name),
            Some(&latest_components(&format!(
                r#"{{"minecraft:projectile": {{"anchor": "{anchor}", "multiple_targets": true}}}}"#
            ))),
            "{name}"
        );
    }
    assert_eq!(
        found
            .iter()
            .filter(|d| d.code.id() == "entity_server/not_a_valid_value")
            .count(),
        1,
        "{found:#?}"
    );
}

/// The pufferfish's `movement` / `underwater_movement` 0.13 are inserted when
/// absent; an author's value is kept.
#[test]
fn the_step_from_1_12_0_inserts_the_pufferfish_s_movement_only_when_absent() {
    let before = r#"{"format_version": "1.12.0", "minecraft:entity": {
        "description": {"identifier": "minecraft:pufferfish"},
        "components": {"minecraft:movement": {"value": 0.2}}
    }}"#;
    let (out, _) = run_text::<v1_12_0::Entity>(before, Run::default(), &cx());
    let components = out
        .as_object()
        .and_then(|p| p.get("components"))
        .and_then(Value::as_object)
        .cloned()
        .unwrap();
    assert_eq!(
        components.get("minecraft:movement"),
        Some(&json(r#"{"value": 0.2}"#))
    );
    assert_eq!(
        components.get("minecraft:underwater_movement"),
        Some(&json(&format!(r#"{{"value": {}}}"#, f64::from(0.13_f32))))
    );
}

/// The `_custom` twin of a vanilla-only fixture is the same document with
/// a custom identifier (`ActorType::Mob`); it comes out of the step unchanged except for the
/// switch default branches that apply to `Mob`. Runs `S`'s step over `<name>.before.json` with
/// the identifier `demo:custom` and returns the payload before and after.
fn custom_twin<S>(name: &str) -> (Value, Value)
where
    S: Upgrade + VersionStruct,
    S::Next: VersionStruct,
{
    let before = fixture(&format!("upgrade/{name}.before.json"));
    let mut document = json(&before);
    let identifier = document
        .as_object_mut()
        .and_then(|d| d.get_mut("minecraft:entity"))
        .and_then(Value::as_object_mut)
        .and_then(|p| p.get_mut("description"))
        .and_then(Value::as_object_mut)
        .expect("a description");
    identifier.insert("identifier", Value::from("demo:custom"));
    let text = bedrock_addon_json::to_text(&document).unwrap();
    let (out, found) = run_text::<S>(&text, Run::default(), &cx());
    assert!(found.is_empty(), "{name}_custom: {found:#?}");
    let mut input = payload_of(&document);
    // The step's output carries the description as read.
    if let (Some(out), Some(input)) = (out.as_object(), input.as_object_mut())
        && let Some(description) = out.get("description")
    {
        input.insert("description", description.clone());
    }
    (input, out)
}

/// Each listed vanilla-only fixture's `_custom` twin comes out of its step unchanged.
fn unchanged_twins<S>(names: &[&str])
where
    S: Upgrade + VersionStruct,
    S::Next: VersionStruct,
{
    for name in names {
        let (input, out) = custom_twin::<S>(name);
        assert_eq!(
            out,
            input,
            "{name}_custom: the step changed a custom entity:\n{}",
            bedrock_addon_json::to_text(&out).unwrap()
        );
    }
}

#[test]
fn the_custom_twins_of_vanilla_only_fixtures_come_out_of_their_step_unchanged() {
    unchanged_twins::<v1_18_20::Entity>(&["1_18_20_player_exhaustion"]);
    unchanged_twins::<v1_19_0::Entity>(&[
        "1_19_0_magma_cube_area_attack",
        "1_19_0_slime_area_attack",
    ]);
}

#[test]
fn the_follow_owner_op_of_the_step_from_1_21_10_applies_to_a_custom_entity() {
    // The dolphin op is vanilla-only; the section-B op on `follow_owner` applies to every type.
    let (_, out) = custom_twin::<v1_21_10::Entity>("1_21_10_follow_owner_dolphin");
    assert_eq!(
        out.as_object().unwrap().get("components"),
        Some(&json(
            r#"{"minecraft:behavior.follow_owner": {"speed_multiplier": 1, "post_teleport_distance": 1}}"#
        ))
    );
    unchanged_twins::<v1_21_20::Entity>(&["1_21_20_fishing_hook", "1_21_20_arrow"]);
    unchanged_twins::<v1_21_40::Entity>(&["1_21_40_spider", "1_21_40_strider"]);
    unchanged_twins::<v1_21_60::Entity>(&["1_21_60_boat_collidable"]);
}

/// The old shapes (`beg.look_time` and `float_wander.float_duration` arrays,
/// `ranged_attack.attack_interval_min`) in a 1.26.40 document are strict errors.
#[test]
fn the_old_range_shapes_are_strict_errors_at_1_26_40() {
    for (goal, members) in [
        ("minecraft:behavior.beg", r#""look_time": [2, 4]"#),
        (
            "minecraft:behavior.float_wander",
            r#""float_duration": [0.1, 0.35]"#,
        ),
        (
            "minecraft:behavior.ranged_attack",
            r#""attack_interval_min": 1"#,
        ),
    ] {
        let text = format!(
            r#"{{"format_version": "1.26.40", "minecraft:entity": {{"description": {{"identifier": "demo:x"}}, "components": {{"{goal}": {{"priority": 1, {members}}}}}}}}}"#
        );
        let outcome = crate::common::outcome(&text, &cx());
        let errors: Vec<String> = outcome
            .diagnostics
            .iter()
            .filter(|d| d.severity >= Severity::Error)
            .map(|d| d.location.json_path.to_string())
            .collect();
        assert!(
            errors
                .iter()
                .any(|at| at.starts_with(&format!("minecraft:entity/components/{goal}"))),
            "{goal}: {:#?}",
            outcome.diagnostics
        );
        // The same members at 1.26.30 convert without an error.
        let older = text.replace("1.26.40", "1.26.30");
        let outcome = crate::common::outcome(&older, &cx());
        assert!(
            crate::common::codes(&outcome.diagnostics, Severity::Error).is_empty(),
            "{goal} at 1.26.30: {:#?}",
            outcome.diagnostics
        );
    }
}

// ---- a step that reads a value as its default says so ----

// ---- no step and no legacy reader rewrites or drops a value in silence ----

// ---- the five `collectUpgraders` ops of 1.26.40 → 1.26.50 ----

/// The components the 1.26.50 step inserts.
const AFTER_OPS_1_26_50: [&str; 5] = [
    "minecraft:can_stand_on_powder_snow",
    "minecraft:uses_legacy_ambient_sounds",
    "minecraft:block_movement_slowdown_immunity",
    "minecraft:freezing_immune",
    "minecraft:freezing_vulnerable",
];

/// The written component `key` of `section` (`components` or a group) of `entity`, if any.
fn written_component(
    entity: &bedrock_addon_family_entity_server::Entity,
    group: Option<&str>,
    key: &str,
) -> Option<Value> {
    let document = json(&entity.to_json().expect("the entity writes"));
    let payload = payload_of(&document);
    let section = match group {
        None => payload.as_object()?.get("components")?.clone(),
        Some(name) => payload
            .as_object()?
            .get("component_groups")?
            .as_object()?
            .get(name)?
            .clone(),
    };
    section.as_object()?.get(key).cloned()
}

/// The game's uses-legacy-ambient-sounds tests (1.26.60): the
/// builder's entity without components at 1.26.20 has the component after the load, the
/// same entity at 1.26.50 has not ("Uses Legacy Ambient Sounds flag should (not) be set.").
#[test]
fn uses_legacy_ambient_sounds_is_set_below_1_26_50_and_not_at_it() {
    use crate::common::stable;
    for (fixture_name, set) in [
        ("engine/ambient_sounds_1_26_20.json", true),
        ("engine/ambient_sounds_1_26_50.json", false),
    ] {
        let (entity, found) = stable(&fixture(fixture_name), &cx());
        assert!(
            crate::common::codes(&found, Severity::Warning).is_empty(),
            "{fixture_name}: {found:#?}"
        );
        assert_eq!(
            written_component(&entity, None, "minecraft:uses_legacy_ambient_sounds").is_some(),
            set,
            "{fixture_name}"
        );
    }
}

/// The step sets `uses_legacy_ambient_sounds` whatever the file wrote (`setComponent`), with
/// the value the file wrote replaced by the default-constructed one; a replaced value is
/// noted where it was.
#[test]
fn uses_legacy_ambient_sounds_replaces_what_the_file_wrote() {
    let before = r#"{"format_version": "1.26.40", "minecraft:entity": {"description": {"identifier": "demo:x"},
        "components": {"minecraft:uses_legacy_ambient_sounds": {"made_up": 1}}}}"#;
    let (out, found) = run_text::<v1_26_40::Entity>(before, Run::default(), &cx());
    let components = out.as_object().unwrap().get("components").unwrap();
    assert_eq!(
        components
            .as_object()
            .unwrap()
            .get("minecraft:uses_legacy_ambient_sounds"),
        Some(&json("{}"))
    );
    assert_eq!(
        texts(&found)
            .iter()
            .map(|t| t.split(" | ").next().unwrap_or_default().to_owned())
            .collect::<Vec<_>>(),
        ["components/minecraft:uses_legacy_ambient_sounds"],
        "{found:#?}"
    );
}

#[test]
fn do_not_upgrade_does_not_stop_the_uses_legacy_ambient_sounds_insert() {
    // The op is a cereal upgrader, not the fixer.
    let skipped = r#"{"format_version": "1.26.40", "minecraft:entity": {"description": {"identifier": "demo:x"}, "do_not_upgrade": true,
        "components": {"minecraft:uses_legacy_ambient_sounds": {"made_up": 1}}}}"#;
    let (out, _) = run_text::<v1_26_40::Entity>(skipped, Run::default(), &cx());
    assert!(
        out.as_object()
            .and_then(|p| p.get("components"))
            .and_then(Value::as_object)
            .is_some_and(|c| c.contains_key("minecraft:uses_legacy_ambient_sounds"))
    );
}

/// The vanilla oracle of the other four ops: an older vanilla copy of each entity, upgraded,
/// carries exactly what the 1.26.50 copy writes for the inserted components (the 1.26.50 copy
/// itself is not upgraded, so it has no `uses_legacy_ambient_sounds`).
#[test]
fn upgraded_older_vanilla_files_hold_what_the_1_26_50_files_write() {
    use crate::common::stable;
    for (name, older, group) in [
        ("spider", "1_26_0", None),
        ("cave_spider", "1_26_0", None),
        ("fox", "1_26_0", None),
        (
            "sulfur_cube",
            "1_26_40",
            Some("minecraft:sulfur_cube_medium_with_block"),
        ),
        ("strider", "1_26_30", None),
        ("skeleton", "1_26_30", None),
    ] {
        let (upgraded, found) = stable(&vanilla(&format!("{name}_{older}.json")), &cx());
        assert!(
            crate::common::codes(&found, Severity::Error).is_empty(),
            "{name} {older}: {found:#?}"
        );
        let (retail, _) = stable(&vanilla(&format!("{name}_1_26_50.json")), &cx());
        for key in AFTER_OPS_1_26_50 {
            if key == "minecraft:uses_legacy_ambient_sounds" {
                assert!(written_component(&upgraded, None, key).is_some(), "{name}");
                assert!(written_component(&retail, None, key).is_none(), "{name}");
                continue;
            }
            assert_eq!(
                written_component(&upgraded, None, key),
                written_component(&retail, None, key),
                "{name}: {key} in components"
            );
            if let Some(group) = group {
                assert_eq!(
                    written_component(&upgraded, Some(group), key),
                    written_component(&retail, Some(group), key),
                    "{name}: {key} in {group}"
                );
            }
        }
    }
}

/// The step from 1.26.60 turns off `scale_damage_with_difficulty` in every projectile's
/// `impact_damage`, in `components` and in each component group alike, and gives a projectile
/// without an `impact_damage` none.
#[test]
fn the_step_from_1_26_60_turns_off_scale_damage_with_difficulty() {
    let before = r#"{"format_version": "1.26.60", "minecraft:entity": {
        "description": {"identifier": "demo:x"},
        "components": {"minecraft:projectile": {"on_hit": {"impact_damage": {}}}},
        "component_groups": {
            "demo:thrown": {"minecraft:projectile": {"on_hit": {"impact_damage": {}}}},
            "demo:landed": {"minecraft:projectile": {"on_hit": {"remove_on_hit": {}}}}}}}"#;
    let (out, found) = run_text::<v1_26_60::Entity>(before, Run::default(), &cx());
    assert!(found.is_empty(), "{found:#?}");
    let scales = |section: &[&str]| {
        let mut path = section.to_vec();
        path.extend(["minecraft:projectile", "on_hit", "impact_damage"]);
        let (key, within) = path.split_last().map(|(k, w)| (*k, w))?;
        member_at(&out, within, key)?
            .as_object()?
            .get("scale_damage_with_difficulty")
            .cloned()
    };
    assert_eq!(scales(&["components"]), Some(json("false")));
    assert_eq!(
        scales(&["component_groups", "demo:thrown"]),
        Some(json("false"))
    );
    assert_eq!(scales(&["component_groups", "demo:landed"]), None);
}

/// The 1.26.40 document with the given identifier, `components` and `component_groups`, run
/// through the steps to the newest version.
fn run_inserting_step(identifier: &str, components: &str, groups: &str) -> Value {
    let before = format!(
        r#"{{"format_version": "1.26.40", "minecraft:entity": {{"description": {{"identifier": "{identifier}"}}, "components": {components}, "component_groups": {groups}}}}}"#
    );
    run_text::<v1_26_40::Entity>(&before, Run::default(), &cx()).0
}

/// The member `key` of the object at `section` below the written document's root.
fn member_at(out: &Value, section: &[&str], key: &str) -> Option<Value> {
    let mut node = out.clone();
    for step in section {
        node = node.as_object()?.get(step)?.clone();
    }
    node.as_object()?.get(key).cloned()
}

/// The identifier-bound ops one by one, on documents without the component: each of the
/// seven freezing-immune mobs, the three freezing-vulnerable ones and the two spiders; a
/// component the file has is left as written.
#[test]
fn the_step_from_1_26_40_inserts_by_identifier_only_when_absent() {
    for id in [
        "minecraft:creaking",
        "minecraft:skeleton",
        "minecraft:wither",
        "minecraft:ender_dragon",
        "minecraft:polar_bear",
        "minecraft:snow_golem",
        "minecraft:stray",
    ] {
        let out = run_inserting_step(id, "{}", "{}");
        assert_eq!(
            member_at(&out, &["components"], "minecraft:freezing_immune"),
            Some(json("{}")),
            "{id}"
        );
    }
    for id in [
        "minecraft:strider",
        "minecraft:blaze",
        "minecraft:magma_cube",
    ] {
        let out = run_inserting_step(id, "{}", "{}");
        assert_eq!(
            member_at(&out, &["components"], "minecraft:freezing_vulnerable"),
            Some(json("{}")),
            "{id}"
        );
    }
    for id in ["minecraft:spider", "minecraft:cave_spider"] {
        let out = run_inserting_step(id, "{}", "{}");
        assert_eq!(
            member_at(
                &out,
                &["components"],
                "minecraft:block_movement_slowdown_immunity"
            ),
            Some(json(r#"{"blocks": ["minecraft:web"]}"#)),
            "{id}"
        );
        let kept = run_inserting_step(
            id,
            r#"{"minecraft:block_movement_slowdown_immunity": {"blocks": ["minecraft:honey_block"]}}"#,
            "{}",
        );
        assert_eq!(
            member_at(
                &kept,
                &["components"],
                "minecraft:block_movement_slowdown_immunity"
            ),
            Some(json(r#"{"blocks": ["minecraft:honey_block"]}"#)),
            "{id}: present, left as written"
        );
    }
}

/// The sulfur cube's goes to its group, a group's own `type_family` with `lightweight` gets
/// `can_stand_on_powder_snow`, and a custom entity gets none of them.
#[test]
fn the_step_from_1_26_40_inserts_the_sulfur_cube_s_freezing_immunity_into_its_group() {
    // The sulfur cube's goes to its group, when the group exists, and not to `components`.
    let out = run_inserting_step(
        "minecraft:sulfur_cube",
        "{}",
        r#"{"minecraft:sulfur_cube_medium_with_block": {}, "other": {}}"#,
    );
    let group = [
        "component_groups",
        "minecraft:sulfur_cube_medium_with_block",
    ];
    assert_eq!(
        member_at(&out, &group, "minecraft:freezing_immune"),
        Some(json("{}"))
    );
    assert_eq!(
        member_at(&out, &["components"], "minecraft:freezing_immune"),
        None
    );
    assert_eq!(
        member_at(
            &out,
            &["component_groups", "other"],
            "minecraft:freezing_immune"
        ),
        None
    );
}

#[test]
fn the_step_from_1_26_40_inserts_can_stand_on_powder_snow_by_the_lightweight_family() {
    // `lightweight`: in `components`, and in a group by the group's own family.
    let out = run_inserting_step(
        "demo:x",
        r#"{"minecraft:type_family": {"family": ["mob", "lightweight"]}}"#,
        r#"{"light": {"minecraft:type_family": {"family": ["lightweight"]}}, "heavy": {"minecraft:type_family": {"family": ["mob"]}}}"#,
    );
    assert_eq!(
        member_at(&out, &["components"], "minecraft:can_stand_on_powder_snow"),
        Some(json("{}"))
    );
    assert_eq!(
        member_at(
            &out,
            &["component_groups", "light"],
            "minecraft:can_stand_on_powder_snow"
        ),
        Some(json("{}"))
    );
    assert_eq!(
        member_at(
            &out,
            &["component_groups", "heavy"],
            "minecraft:can_stand_on_powder_snow"
        ),
        None
    );
}

#[test]
fn the_step_from_1_26_40_inserts_only_uses_legacy_ambient_sounds_into_a_custom_entity() {
    // A custom entity without the family: only `uses_legacy_ambient_sounds`.
    let out = run_inserting_step("demo:skeleton", "{}", "{}");
    let components = out.as_object().unwrap().get("components").unwrap();
    assert_eq!(
        components
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["minecraft:uses_legacy_ambient_sounds"]
    );
}

// ---- the legacy fixer's 1.26.50 gates ----

/// The enderman's teleport projectile filter `_createEnderManProjectileFilter12650` builds.
const ENDERMAN_PROJECTILE_FILTER: &str = r#"{"none_of": [
    {"test": "is_family", "subject": "other", "value": "splash_potion"},
    {"test": "is_family", "subject": "other", "value": "lingering_potion"},
    {"test": "is_family", "subject": "other", "value": "snowball"},
    {"test": "is_family", "subject": "other", "value": "xp_bottle"}]}"#;

/// The 1.26.50 enderman teleport fixer, for `minecraft:enderman`
/// below 1.26.50: `teleports_on_projectile_hit: true` and the projectile filter, each when
/// absent, in `components` and in the groups; not for another type, not with
/// `do_not_upgrade`.
#[test]
fn the_enderman_teleport_gets_its_projectile_members_below_1_26_50() {
    let document = |identifier: &str, skip: bool| {
        format!(
            r#"{{"format_version": "1.26.40", "minecraft:entity": {{"description": {{"identifier": "{identifier}"}}{},
            "components": {{"minecraft:teleport": {{"random_teleports": true}}}},
            "component_groups": {{"g": {{"minecraft:teleport": {{"teleports_on_projectile_hit": false}}}}}}}}}}"#,
            if skip {
                r#", "do_not_upgrade": true"#
            } else {
                ""
            }
        )
    };
    let teleport = |out: &Value, section: &[&str]| -> Value {
        let mut node = out.clone();
        for step in section {
            node = node.as_object().unwrap().get(step).unwrap().clone();
        }
        node.as_object()
            .unwrap()
            .get("minecraft:teleport")
            .unwrap()
            .clone()
    };
    let (out, _) = run_text::<v1_26_40::Entity>(
        &document("minecraft:enderman", false),
        Run::default(),
        &cx(),
    );
    // (The written typed teleport holds its other members too; the two the op inserts:)
    let members = |t: Value| {
        let t = t.as_object().cloned().unwrap();
        (
            t.get("teleports_on_projectile_hit").cloned(),
            t.get("projectile_filter").cloned(),
        )
    };
    let filter = Some(json(ENDERMAN_PROJECTILE_FILTER));
    assert_eq!(
        members(teleport(&out, &["components"])),
        (Some(Value::from(true)), filter.clone())
    );
    assert_eq!(
        members(teleport(&out, &["component_groups", "g"])),
        (Some(Value::from(false)), filter)
    );
    for (identifier, skip) in [("demo:enderman", false), ("minecraft:enderman", true)] {
        let (out, _) =
            run_text::<v1_26_40::Entity>(&document(identifier, skip), Run::default(), &cx());
        assert_eq!(
            members(teleport(&out, &["components"])),
            (Some(Value::from(false)), None),
            "{identifier} skip {skip}: the typed default `false`, no filter"
        );
    }
}

#[test]
fn an_upgraded_1_26_10_vanilla_enderman_teleports_on_a_projectile_hit_as_the_1_26_50_one_does() {
    // The vanilla oracle: the 1.26.10 enderman upgraded writes what the 1.26.50 one writes.
    let (upgraded, _) = crate::common::stable(&vanilla("enderman_1_26_10.json"), &cx());
    let (retail, _) = crate::common::stable(&vanilla("enderman_1_26_50.json"), &cx());
    let flag = |entity: &bedrock_addon_family_entity_server::Entity| {
        written_component(entity, None, "minecraft:teleport").and_then(|t| {
            t.as_object()
                .and_then(|t| t.get("teleports_on_projectile_hit"))
                .cloned()
        })
    };
    assert_eq!(flag(&upgraded), Some(Value::from(true)));
    assert_eq!(flag(&upgraded), flag(&retail));
}

/// A 1.26.40 document with `projectile` and `behavior.follow_mob`, written and not, in
/// `components` and a group, with `do_not_upgrade`.
const PROJECTILE_AND_FOLLOW_MOB: &str = r#"{"format_version": "1.26.40", "minecraft:entity": {"description": {"identifier": "demo:x"}, "do_not_upgrade": true,
        "components": {"minecraft:projectile": {"power": 1}, "minecraft:behavior.follow_mob": {"priority": 2}},
        "component_groups": {"g": {"minecraft:projectile": {"multiple_targets": false}, "minecraft:behavior.follow_mob": {"abort_navigation_on_stop": true}}}}}"#;

/// The member `name` of the written component `key` of `entity`'s `components` or `group`.
fn written_member(
    entity: &bedrock_addon_family_entity_server::Entity,
    group: Option<&str>,
    key: &str,
    name: &str,
) -> Option<Value> {
    written_component(entity, group, key)
        .and_then(|c| c.as_object().and_then(|c| c.get(name)).cloned())
}

/// The 1.26.50 components fixer, below 1.26.50, `do_not_upgrade` or not:
/// `projectile.multiple_targets: true` when absent, in every section; a written value is kept.
#[test]
fn the_step_from_1_26_40_inserts_multiple_targets_into_a_projectile_without_it() {
    let (entity, found) = crate::common::stable(PROJECTILE_AND_FOLLOW_MOB, &cx());
    assert!(
        crate::common::codes(&found, Severity::Warning).is_empty(),
        "{found:#?}"
    );
    assert_eq!(
        written_member(&entity, None, "minecraft:projectile", "multiple_targets"),
        Some(Value::from(true))
    );
    assert_eq!(
        written_member(
            &entity,
            Some("g"),
            "minecraft:projectile",
            "multiple_targets"
        ),
        Some(Value::from(false))
    );
}

/// The 1.26.50 components fixer gives `behavior.follow_mob` `abort_navigation_on_stop: false`
/// when absent: the goal holds the value the conversion gives (the fixer's `false`, the file's
/// `true`), and the write-back leaves the member out, told at each place: 1.26.60's
/// `follow_mob` deprecates the name, so no document of the newest version may hold it.
#[test]
fn follow_mob_holds_abort_navigation_on_stop_below_1_26_50_and_does_not_write_it() {
    use bedrock_addon_family_entity_server::goal::FollowMob;
    let (entity, found) = crate::common::stable(PROJECTILE_AND_FOLLOW_MOB, &cx());
    let goal = |map: &bedrock_addon_core::document::ComponentMap<
        bedrock_addon_family_entity_server::component::EntityComponent,
    >| {
        map.get::<FollowMob>()
            .map(FollowMob::abort_navigation_on_stop)
    };
    assert_eq!(goal(&entity.components), Some(false));
    assert_eq!(goal(&entity.component_groups["g"].components), Some(true));
    for group in [None, Some("g")] {
        assert_eq!(
            written_member(
                &entity,
                group,
                "minecraft:behavior.follow_mob",
                "abort_navigation_on_stop"
            ),
            None,
            "{group:?}"
        );
    }
    for at in [
        "minecraft:entity/components/minecraft:behavior.follow_mob/abort_navigation_on_stop",
        "minecraft:entity/component_groups/g/minecraft:behavior.follow_mob/abort_navigation_on_stop",
    ] {
        assert!(
            found.iter().any(|f| f.code.id() == "core/member_not_kept"
                && f.severity == Severity::Info
                && f.location.json_path.to_string() == at),
            "{at}: {found:#?}"
        );
    }
}

/// The vanilla oracle: the 1.26.40 trident keeps its written `multiple_targets: false`, as
/// 1.26.50 writes.
#[test]
fn an_upgraded_1_26_40_vanilla_trident_keeps_its_multiple_targets_as_the_1_26_50_one_does() {
    let (upgraded, _) = crate::common::stable(&vanilla("thrown_trident_1_26_40.json"), &cx());
    let (retail, _) = crate::common::stable(&vanilla("thrown_trident_1_26_50.json"), &cx());
    let targets = |entity: &bedrock_addon_family_entity_server::Entity| {
        written_member(entity, None, "minecraft:projectile", "multiple_targets")
    };
    assert_eq!(targets(&upgraded), Some(Value::from(false)));
    assert_eq!(targets(&upgraded), targets(&retail));
}

/// A 1.26.50 document is not upgraded: nothing is inserted into its `follow_mob`.
#[test]
fn a_1_26_50_follow_mob_gets_no_abort_navigation_on_stop() {
    let newest = PROJECTILE_AND_FOLLOW_MOB
        .replace("1.26.40", "1.26.50")
        .replace(
            r#", "minecraft:behavior.follow_mob": {"abort_navigation_on_stop": true}"#,
            "",
        );
    let (newest, _) = crate::common::stable(&newest, &cx());
    assert!(
        written_member(
            &newest,
            None,
            "minecraft:behavior.follow_mob",
            "abort_navigation_on_stop"
        )
        .is_none()
    );
}

/// A 1.26.50 document that writes `follow_mob`'s `abort_navigation_on_stop` is refused: the
/// name is deprecated at its typed version.
#[test]
fn a_1_26_50_follow_mob_with_abort_navigation_on_stop_is_refused() {
    let refused = crate::common::outcome(
        &PROJECTILE_AND_FOLLOW_MOB.replace("1.26.40", "1.26.50"),
        &cx(),
    );
    assert!(refused.value.is_none());
    assert!(
        refused.diagnostics.iter().any(|f| f.severity == Severity::Error
            && f.code.id() == "core/deprecated_member_worded"
            && f.location.json_path.to_string()
                == "minecraft:entity/component_groups/g/minecraft:behavior.follow_mob/abort_navigation_on_stop"),
        "{:#?}",
        refused.diagnostics
    );
}

/// The adjacent versions of every 1.26.50 gate of this step: a 1.26.49 document goes through
/// the 1.26.40 → 1.26.50 step (the fixer's sections A and B, the five `collectUpgraders` ops)
/// and may still write `follow_mob`'s `abort_navigation_on_stop`; a 1.26.50 document is past
/// the step, and the name is deprecated in it.
#[test]
fn the_1_26_50_gates_hold_at_1_26_49_and_not_at_1_26_50() {
    let spider = |version: &str| {
        format!(
            r#"{{"format_version": "{version}", "minecraft:entity": {{"description": {{"identifier": "minecraft:spider"}},
            "components": {{"minecraft:projectile": {{"power": 1}}}}}}}}"#
        )
    };
    let enderman = |version: &str| {
        format!(
            r#"{{"format_version": "{version}", "minecraft:entity": {{"description": {{"identifier": "minecraft:enderman"}},
            "components": {{"minecraft:teleport": {{"random_teleports": true}}}}}}}}"#
        )
    };
    let member = |entity: &bedrock_addon_family_entity_server::Entity, key: &str, name: &str| {
        written_component(entity, None, key)
            .and_then(|c| c.as_object().and_then(|c| c.get(name)).cloned())
    };
    // 1.26.49: every gate fires.
    let (old, _) = crate::common::stable(&spider("1.26.49"), &cx());
    assert_eq!(
        written_component(&old, None, "minecraft:block_movement_slowdown_immunity")
            .and_then(|c| c.as_object().and_then(|c| c.get("blocks")).cloned()),
        Some(json(r#"["minecraft:web"]"#))
    );
    assert!(written_component(&old, None, "minecraft:uses_legacy_ambient_sounds").is_some());
    assert_eq!(
        member(&old, "minecraft:projectile", "multiple_targets"),
        Some(Value::from(true))
    );
    let (old, _) = crate::common::stable(&enderman("1.26.49"), &cx());
    assert_eq!(
        member(&old, "minecraft:teleport", "teleports_on_projectile_hit"),
        Some(Value::from(true))
    );
    assert_eq!(
        member(&old, "minecraft:teleport", "projectile_filter"),
        Some(json(ENDERMAN_PROJECTILE_FILTER))
    );
    // 1.26.50: none does.
    let (new, _) = crate::common::stable(&spider("1.26.50"), &cx());
    assert!(written_component(&new, None, "minecraft:block_movement_slowdown_immunity").is_none());
    assert!(written_component(&new, None, "minecraft:uses_legacy_ambient_sounds").is_none());
    assert_ne!(
        member(&new, "minecraft:projectile", "multiple_targets"),
        Some(Value::from(true))
    );
    let (new, _) = crate::common::stable(&enderman("1.26.50"), &cx());
    assert_ne!(
        member(&new, "minecraft:teleport", "teleports_on_projectile_hit"),
        Some(Value::from(true))
    );
    assert_eq!(
        member(&new, "minecraft:teleport", "projectile_filter"),
        None
    );
    // follow_mob's deprecated name: told and not kept at 1.26.49, refused at 1.26.50.
    let follow = |version: &str| {
        format!(
            r#"{{"format_version": "{version}", "minecraft:entity": {{"description": {{"identifier": "demo:x"}},
            "components": {{"minecraft:behavior.follow_mob": {{"abort_navigation_on_stop": true}}}}}}}}"#
        )
    };
    let at = "minecraft:entity/components/minecraft:behavior.follow_mob/abort_navigation_on_stop";
    let said = |found: &bedrock_addon_core::diagnostic::Diagnostics| -> Vec<String> {
        found
            .iter()
            .filter(|f| f.location.json_path.to_string() == at)
            .map(|f| format!("{} {:?}", f.code.id(), f.severity))
            .collect()
    };
    let (_, found) = crate::common::stable(&follow("1.26.49"), &cx());
    assert_eq!(said(&found), ["core/member_not_kept Info"], "{found:#?}");
    let refused = crate::common::outcome(&follow("1.26.50"), &cx());
    assert!(refused.value.is_none());
    assert_eq!(
        said(&refused.diagnostics),
        ["core/deprecated_member_worded Error"],
        "{:#?}",
        refused.diagnostics
    );
}
