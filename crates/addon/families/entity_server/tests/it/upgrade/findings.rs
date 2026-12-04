//! What a step tells: a value it replaces, drops, moves or reads as another is told at the
//! member the file has. A legacy member beside the member a step writes it to, the turtle's
//! and the pufferfish's own values the fixer replaces, and the findings of the typed read of a
//! member a step moved.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::document::Content;
use bedrock_addon_family_entity_server::history::v1_13_0;

use crate::common::step::{Run, run_text};
use crate::common::told::{has, has_none_dropped, has_not, has_not_dropped, rereads, told};
use crate::common::{cx, doc};

#[test]
fn a_target_range_beside_max_dist_is_noted_as_replaced() {
    let (found, written) = told(
        "1.16.0",
        "demo:x",
        r#""components": {"minecraft:behavior.drop_item_for": {"priority": 1, "max_dist": 3, "target_range": [9, 9, 9]}}"#,
    );
    has(
        &found,
        "core/dropped_field Info components/minecraft:behavior.drop_item_for/target_range",
    );
    assert!(
        written.contains(r#""target_range": [ 3.0, 3.0, 3.0 ]"#),
        "{written}"
    );
    // The same range: nothing is replaced.
    let (found, _) = told(
        "1.16.0",
        "demo:x",
        r#""components": {"minecraft:behavior.drop_item_for": {"priority": 1, "max_dist": 3, "target_range": [3, 3, 3]}}"#,
    );
    has_none_dropped(&found);
}

#[test]
fn a_max_wait_time_beside_wait_time_is_noted_as_replaced() {
    let (found, written) = told(
        "1.16.0",
        "demo:x",
        r#""components": {"minecraft:behavior.explore_outskirts": {"priority": 1, "wait_time": 600, "max_wait_time": 99}}"#,
    );
    has(
        &found,
        "core/dropped_field Info components/minecraft:behavior.explore_outskirts/max_wait_time",
    );
    assert!(written.contains(r#""max_wait_time": 30"#), "{written}");
    assert!(!written.contains("99"), "{written}");
}

#[test]
fn a_trigger_s_filters_and_event_go_into_the_on_damage_it_has() {
    for sensor in [
        r#"{"triggers": [{"cause": "fire", "filters": {"test": "has_tag", "value": "a"}, "event": "x:e", "on_damage": {"event": "x:mine", "target": "self"}}]}"#,
        r#"{"cause": "fire", "filters": {"test": "has_tag", "value": "a"}, "event": "x:e", "on_damage": {"event": "x:mine", "target": "self"}}"#,
    ] {
        let (found, written) = told(
            "1.12.0",
            "demo:x",
            &format!(r#""components": {{"minecraft:damage_sensor": {sensor}}}"#),
        );
        // Both members are under `on_damage`, as the folder says; the event the file's
        // `on_damage` had is written over and noted there; what the move does not write
        // (`target`) stays.
        assert!(written.contains(r#""event": "x:e""#), "{sensor}: {written}");
        assert!(written.contains(r#""value": "a""#), "{sensor}: {written}");
        assert!(
            written.contains(r#""target": "self""#),
            "{sensor}: {written}"
        );
        assert!(!written.contains("x:mine"), "{sensor}: {written}");
        let at = if sensor.starts_with(r#"{"triggers""#) {
            "components/minecraft:damage_sensor/triggers/0/on_damage/event"
        } else {
            "components/minecraft:damage_sensor/on_damage/event"
        };
        has(&found, &format!("core/dropped_field Info {at}"));
    }
}

#[test]
fn an_entry_of_breeds_with_a_later_entry_of_its_mate_replaces_is_noted() {
    let (found, written) = told(
        "1.21.120",
        "demo:x",
        r#""components": {"minecraft:breedable": {"breeds_with": [{"mate_type": "demo:a", "baby_type": "demo:b", "breed_event": {"event": "x:first"}}, {"mate_type": "demo:a", "baby_type": "demo:c"}]}}"#,
    );
    has(
        &found,
        "core/dropped_field Info components/minecraft:breedable/breeds_with/0/breed_event",
    );
    has(
        &found,
        "core/dropped_field Info components/minecraft:breedable/breeds_with/0/baby_type",
    );
    assert!(written.contains(r#""demo:a": "demo:c""#), "{written}");
    assert!(!written.contains("x:first"), "{written}");
    // Two mates: nothing is replaced.
    let (found, _) = told(
        "1.21.120",
        "demo:x",
        r#""components": {"minecraft:breedable": {"breeds_with": [{"mate_type": "demo:a", "baby_type": "demo:b"}, {"mate_type": "demo:d", "baby_type": "demo:c"}]}}"#,
    );
    has_none_dropped(&found);
}

#[test]
fn an_offspring_of_the_file_the_breedable_split_replaces_is_noted() {
    let (found, written) = told(
        "1.21.120",
        "demo:x",
        r#""components": {"minecraft:breedable": {"breeds_with": {"mate_type": "demo:a", "baby_type": "demo:b"}}, "minecraft:offspring": {"offspring_pairs": {"demo:z": "demo:y"}, "blend_attributes": false}}"#,
    );
    has(
        &found,
        "core/dropped_field Info components/minecraft:offspring",
    );
    assert!(written.contains(r#""demo:a": "demo:b""#), "{written}");
    assert!(!written.contains("demo:z"), "{written}");
    // A `breedable` that gives no offspring leaves the file's own where it is.
    let (found, written) = told(
        "1.21.120",
        "demo:x",
        r#""components": {"minecraft:breedable": {"require_tame": false}, "minecraft:offspring": {"offspring_pairs": {"demo:z": "demo:y"}}}"#,
    );
    has_none_dropped(&found);
    assert!(written.contains(r#""demo:z": "demo:y""#), "{written}");
}

#[test]
fn the_turtle_s_own_lightning_multiplier_the_fixer_replaces_is_noted() {
    for (sensor, at) in [
        (
            r#"[{"cause": "lightning", "deals_damage": true, "damage_multiplier": 3}]"#,
            "components/minecraft:damage_sensor/0/damage_multiplier",
        ),
        (
            r#"{"cause": "lightning", "deals_damage": true, "damage_multiplier": 3}"#,
            "components/minecraft:damage_sensor/damage_multiplier",
        ),
        (
            r#"{"triggers": {"cause": "lightning", "damage_multiplier": 3}}"#,
            "components/minecraft:damage_sensor/triggers/damage_multiplier",
        ),
    ] {
        let (found, written) = told(
            "1.12.0",
            "minecraft:turtle",
            &format!(r#""components": {{"minecraft:damage_sensor": {sensor}}}"#),
        );
        has(&found, &format!("core/dropped_field Info {at}"));
        assert!(
            written.contains(r#""damage_multiplier": 2000"#),
            "{sensor}: {written}"
        );
    }
    // The fixer's own number: nothing to note.
    let (found, _) = told(
        "1.12.0",
        "minecraft:turtle",
        r#""components": {"minecraft:damage_sensor": [{"cause": "lightning", "deals_damage": true, "damage_multiplier": 2000}]}"#,
    );
    assert!(
        !found.iter().any(|f| f.contains("damage_multiplier")),
        "{found:#?}"
    );
}

#[test]
fn the_pufferfish_s_own_groups_and_events_the_fixer_replaces_are_noted() {
    let (found, written) = told(
        "1.12.0",
        "minecraft:pufferfish",
        r#""component_groups": {"minecraft:pufferfish_puffed": {"minecraft:scale": {"value": 7.5}}, "minecraft:full_puff": {"minecraft:variant": {"value": 9}}, "keep": {"minecraft:scale": {"value": 2.5}}}, "components": {"minecraft:health": {"value": 3}}, "events": {"minecraft:on_puff": {"add": {"component_groups": ["minecraft:pufferfish_puffed"]}}, "minecraft:on_deflate": {}}"#,
    );
    // The group and the event the fixer takes out, and the group of its own it writes over
    // the file's; the empty event holds nothing and is not noted.
    has(
        &found,
        "core/dropped_field Info component_groups/minecraft:pufferfish_puffed",
    );
    has(
        &found,
        "core/dropped_field Info component_groups/minecraft:full_puff",
    );
    has(&found, "core/dropped_field Info events/minecraft:on_puff");
    assert!(
        !found
            .iter()
            .any(|f| f.ends_with("events/minecraft:on_deflate")),
        "{found:#?}"
    );
    assert!(
        !found.iter().any(|f| f.ends_with("component_groups/keep")),
        "{found:#?}"
    );
    assert!(!written.contains("7.5"), "{written}");
    assert!(written.contains("2.5"), "{written}");
}

#[test]
fn a_component_a_step_renames_over_one_the_file_has_is_noted() {
    for (version, old, new) in [
        (
            "1.16.200",
            "minecraft:scaffolding_climber",
            "minecraft:block_climber",
        ),
        (
            "1.21.90",
            "minecraft:body_rotation_axis_aligned",
            "minecraft:rotation_axis_aligned",
        ),
        (
            "1.26.10",
            "minecraft:behavior.follow_target_captain",
            "minecraft:behavior.follow_target_leader",
        ),
    ] {
        let (found, _) = told(
            version,
            "demo:x",
            &format!(r#""components": {{"{old}": {{"priority": 1}}, "{new}": {{"priority": 2}}}}"#),
        );
        has(&found, &format!("core/dropped_field Info components/{new}"));
        // The same value in both: nothing is replaced.
        let (found, _) = told(
            version,
            "demo:x",
            &format!(r#""components": {{"{old}": {{"priority": 1}}, "{new}": {{"priority": 1}}}}"#),
        );
        // (A marker's legacy reader tells `priority` itself: not the step's note.)
        has_not_dropped(&found, &format!("Info components/{new}"));
    }
}

#[test]
fn a_finding_of_a_member_a_step_moved_names_the_member_of_the_file() {
    // (rows: version, components, the path told, the path
    // the upgraded document has, which is not told).
    let rows = [
        (
            "1.20.70",
            r#"{"minecraft:behavior.follow_target_captain": {"priority": "x"}}"#,
            "components/minecraft:behavior.follow_target_captain/priority",
            "follow_target_leader",
        ),
        (
            "1.16.100",
            r#"{"minecraft:scaffolding_climber": 7}"#,
            "components/minecraft:scaffolding_climber",
            "block_climber",
        ),
        (
            "1.21.130",
            r#"{"minecraft:behavior.look_at_player": {"min_look_time": 1e39, "max_look_time": 4}}"#,
            "components/minecraft:behavior.look_at_player/min_look_time",
            "look_at_player/look_time",
        ),
        (
            "1.12.0",
            r#"{"minecraft:interact": [{"on_interact": {"event": 7}}]}"#,
            "components/minecraft:interact/0/on_interact",
            "interactions",
        ),
        (
            "1.16.0",
            r#"{"minecraft:behavior.drop_item_for": {"priority": 1, "max_dist": "x"}}"#,
            "components/minecraft:behavior.drop_item_for/max_dist",
            "target_range",
        ),
    ];
    let mut wrong = Vec::new();
    for (version, components, at, not_at) in rows {
        let (found, _) = told(version, "demo:x", &format!(r#""components": {components}"#));
        if !found
            .iter()
            .any(|f| f.ends_with(&format!(" {at}")) || f.contains(&format!(" {at}/")))
        {
            wrong.push(format!(
                "{version} {components}: nothing at {at} in {found:?}"
            ));
        }
        if found.iter().any(|f| f.contains(not_at)) {
            wrong.push(format!(
                "{version} {components}: a finding names {not_at}: {found:?}"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// --- more cases ---------

#[test]
fn a_movement_type_beside_simulate_waves_is_noted_as_replaced() {
    let at = "core/dropped_field Info components/minecraft:buoyant/movement_type";
    let (found, written) = told(
        "1.26.0",
        "demo:x",
        r#""components": {"minecraft:buoyant": {"simulate_waves": false, "movement_type": "waves"}}"#,
    );
    has(&found, at);
    assert!(written.contains(r#""movement_type": "none""#), "{written}");
    let (found, written) = told(
        "1.26.0",
        "demo:x",
        r#""components": {"minecraft:buoyant": {"simulate_waves": true, "movement_type": "bobbing"}}"#,
    );
    has(&found, at);
    assert!(written.contains(r#""movement_type": "waves""#), "{written}");
    // The same value: nothing is replaced.
    let (found, _) = told(
        "1.26.0",
        "demo:x",
        r#""components": {"minecraft:buoyant": {"simulate_waves": true, "movement_type": "waves"}}"#,
    );
    has_not(&found, at);
}

#[test]
fn a_pushable_by_component_the_pushable_split_replaces_is_noted() {
    let entity = "core/dropped_field Info components/minecraft:pushable_by_entity";
    let block = "core/dropped_field Info components/minecraft:pushable_by_block";
    let (found, written) = told(
        "1.26.0",
        "demo:x",
        r#""components": {"minecraft:pushable": {"is_pushable": true}, "minecraft:pushable_by_entity": {"use_default_with_overlap_check": true, "presets": [{"pushable_by": "all"}]}, "minecraft:pushable_by_block": {"b": 2}}"#,
    );
    has(&found, entity);
    has(&found, block);
    assert!(
        written.contains(r#""minecraft:pushable_by_block": {}"#),
        "{written}"
    );
    assert!(!written.contains("pushable_by\""), "{written}");
}

#[test]
fn a_pushable_that_does_not_hold_leaves_the_file_s_pushable_by_components_alone() {
    let entity = "core/dropped_field Info components/minecraft:pushable_by_entity";
    let block = "core/dropped_field Info components/minecraft:pushable_by_block";
    // A member that does not hold leaves the file's component alone; an empty one of the
    // file is what the step writes.
    let (found, written) = told(
        "1.26.0",
        "demo:x",
        r#""components": {"minecraft:pushable": {"is_pushable": false}, "minecraft:pushable_by_entity": {"presets": [{"pushable_by": "all"}]}, "minecraft:pushable_by_block": {}}"#,
    );
    has_not(&found, entity);
    has_not(&found, block);
    // `pushable_by` is no member of the newest preset: told, not kept.
    // The legacy reader of `pushable_by_entity` (typed first at 1.26.20) has no child
    // (it binds nothing): the file's component is the game's unknown-member line.
    has(
        &found,
        "core/child_not_valid Error components/minecraft:pushable_by_entity/presets",
    );
    assert!(!written.contains(r#""pushable_by": "all""#), "{written}");
}

#[test]
fn a_pushable_by_component_the_pushable_split_replaces_in_a_group_is_noted_at_the_group() {
    let (found, _) = told(
        "1.26.0",
        "demo:x",
        r#""component_groups": {"g": {"minecraft:pushable": {}, "minecraft:pushable_by_block": {"b": 2}}}"#,
    );
    has(
        &found,
        "core/dropped_field Info component_groups/g/minecraft:pushable_by_block",
    );
}

#[test]
fn an_impact_damage_knockback_flag_the_step_sets_is_noted() {
    let (found, written) = told(
        "1.21.100",
        "demo:x",
        r#""components": {"minecraft:projectile": {"on_hit": {"impact_damage": {"damage": 1, "apply_knockback_to_blocking_targets": false}}}}"#,
    );
    has(
        &found,
        "core/dropped_field Info components/minecraft:projectile/on_hit/impact_damage/apply_knockback_to_blocking_targets",
    );
    assert!(
        written.contains(r#""apply_knockback_to_blocking_targets": true"#),
        "{written}"
    );
    let (found, _) = told(
        "1.21.100",
        "demo:x",
        r#""component_groups": {"g": {"minecraft:projectile": {"on_hit": {"impact_damage": {"damage": 1, "apply_knockback_to_blocking_targets": "x"}}}}}"#,
    );
    has(
        &found,
        "core/dropped_field Info component_groups/g/minecraft:projectile/on_hit/impact_damage/apply_knockback_to_blocking_targets",
    );
    let (found, _) = told(
        "1.21.100",
        "demo:x",
        r#""components": {"minecraft:projectile": {"on_hit": {"impact_damage": {"damage": 1, "apply_knockback_to_blocking_targets": true}}}}"#,
    );
    has_none_dropped(&found);
}

#[test]
fn a_subsensors_that_is_no_list_is_noted_as_replaced() {
    let (found, written) = told(
        "1.19.50",
        "demo:x",
        r#""components": {"minecraft:entity_sensor": {"sensor_range": 5, "subsensors": {"range": 9, "event": "x:f"}}}"#,
    );
    has(
        &found,
        "core/invalid_type Info components/minecraft:entity_sensor/subsensors",
    );
    assert!(!written.contains("x:f"), "{written}");
    let (found, _) = told(
        "1.19.50",
        "demo:x",
        r#""component_groups": {"g": {"minecraft:entity_sensor": {"sensor_range": 5, "subsensors": "zz"}}}"#,
    );
    has(
        &found,
        "core/invalid_type Info component_groups/g/minecraft:entity_sensor/subsensors",
    );
}

#[test]
fn a_subsensors_list_of_the_file_is_kept_behind_the_one_the_root_members_make() {
    // A list of the file is kept behind the one the root members make.
    let (found, written) = told(
        "1.19.50",
        "demo:x",
        // information, told at `subsensors/0/event`, is a finding about `subsensors`)
        r#""components": {"minecraft:entity_sensor": {"sensor_range": 5, "subsensors": [{"range": 9, "event": "x:f"}]}}, "events": {"x:f": {}}"#,
    );
    assert!(
        !found.iter().any(|f| f.contains("subsensors")),
        "{found:#?}"
    );
    assert!(written.contains("x:f"), "{written}");
}

#[test]
fn a_finding_of_a_subsensor_the_1_20_0_step_shifted_names_the_member_of_the_file() {
    // the root members become `subsensors[0]` and the
    // file's own subsensors move one place on. Nothing tells of a subsensor today (the
    // sensor is held as written), so the step is run alone and a finding of a later check
    // is told at each place of its output.
    use bedrock_addon_core::diagnostic::{
        Code, Diagnostic, Diagnostics, Location, Phase, Severity,
    };
    use bedrock_addon_core::vanilla::ActorType;
    use bedrock_addon_core::version::FormatVersionInput;
    use bedrock_addon_core::versioning::{ParseCx, Upgrade, UpgradeCx, VersionStruct, Versioned};
    use bedrock_addon_family_entity_server::history::v1_20_0;
    use bedrock_addon_json::JsonPath;
    use bedrock_addon_json::JsonSlice;

    let payload = r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:entity_sensor": {"sensor_range": 5, "event": "e", "subsensors": [{"range": 1}, {"range": 2}]}}}"#;
    let load = cx();
    let version = <v1_20_0::Entity as Versioned>::VERSION;
    let parse = ParseCx {
        load: &load,
        written: FormatVersionInput {
            version: Some(version),
            beta_literal: false,
            prerelease: false,
        },
        original_version: version,
        at: JsonPath::new(),
    };
    let mut found = Diagnostics::default();
    let entity = v1_20_0::Entity::parse(JsonSlice::new(payload), &parse, &mut found)
        .expect("the 1.20.0 struct takes it");
    let _ = entity.upgrade(&mut UpgradeCx {
        load: &load,
        original_version: version,
        identifier: "demo:x",
        actor_type: ActorType::Mob,
        skip_section_a: false,
        reading: load.reading,
        diagnostics: &mut found,
    });
    let sensor = "minecraft:entity/components/minecraft:entity_sensor";
    let rows = [
        ("subsensors/0/range", "sensor_range"),
        ("subsensors/0/event", "event"),
        ("subsensors/1/range", "subsensors/0/range"),
        ("subsensors/2/range", "subsensors/1/range"),
        ("subsensors/2", "subsensors/1"),
    ];
    for (after, _) in rows {
        let mut at = JsonPath::new();
        for segment in format!("{sensor}/{after}").split('/') {
            match segment.parse::<usize>() {
                Ok(index) => at.push_index(index),
                Err(_) => at.push(segment),
            }
        }
        found.push(Diagnostic::new(
            Code::from(&core_codes::INVALID_VALUE),
            Severity::Warning,
            Phase::Validate,
            Location::new(None, None, at, None),
        ));
    }
    found.name_as_the_file_has_it();
    let told: Vec<String> = found
        .iter()
        .map(|f| f.location.json_path.to_string())
        .collect();
    let expected: Vec<String> = rows
        .iter()
        .map(|(_, before)| format!("{sensor}/{before}"))
        .collect();
    assert_eq!(told, expected);
}

#[test]
fn what_a_step_takes_apart_and_does_not_read_is_told_where_the_file_has_it() {
    // The judge's inputs with an unknown member, one more element, and a member a step adds
    // Rows of version, identifier, payload members, the finding.
    let rows = [
        (
            "1.12.0",
            "demo:x",
            r#""components": {"minecraft:fall_damage": {"value": 2, "zz": 3}}"#,
            "core/unrecognized_field Info components/minecraft:fall_damage/zz",
        ),
        (
            "1.12.0",
            "demo:x",
            r#""components": {"minecraft:scheduler": {"scheduled_events": [{"zz": 3, "scheduled_event": {"event": "e"}}]}}"#,
            "core/unrecognized_field Info components/minecraft:scheduler/scheduled_events/0/zz",
        ),
        (
            "1.12.0",
            "demo:x",
            r#""component_groups": {"g": {"minecraft:environment_sensor": [{"zz": 3, "on_environment": {"event": "e"}}]}}"#,
            "core/unrecognized_field Info component_groups/g/minecraft:environment_sensor/0/zz",
        ),
        (
            "1.21.120",
            "demo:x",
            r#""components": {"minecraft:breedable": {"breeds_with": [{"mate_type": "demo:a", "baby_type": "demo:b"}, {"mate_type": 7, "baby_type": "demo:c"}]}}"#,
            "core/dropped_field Info components/minecraft:breedable/breeds_with/1",
        ),
        (
            "1.21.120",
            "demo:x",
            r#""components": {"minecraft:breedable": {"breeds_with": {"mate_type": 7, "baby_type": "demo:c"}}}"#,
            "core/dropped_field Info components/minecraft:breedable/breeds_with",
        ),
        (
            "1.18.0",
            "minecraft:ocelot",
            r#""components": {}, "component_groups": {"minecraft:wild_child_ocelot_spawn": {"minecraft:spawn_entity": {"entities": {"spawn_entity": "demo:mine"}}}}, "events": {"minecraft:entity_spawned": {}}"#,
            "core/dropped_field Info component_groups/minecraft:wild_child_ocelot_spawn/minecraft:spawn_entity",
        ),
        (
            "1.21.100",
            "demo:x",
            r#""components": {"minecraft:behavior.take_block": {"priority": 1, "xz_range": [1, 2, 9]}}"#,
            "core/unrecognized_field Info components/minecraft:behavior.take_block/xz_range/2",
        ),
        // (From 1.21.89 a strict slice refuses it: told below.) An element beyond
        // the two the legacy range reader reads is the crate's word: an information.
        (
            "1.21.80",
            "demo:x",
            r#""components": {"minecraft:behavior.place_block": {"priority": 1, "y_range": [1, 2, 9]}}"#,
            "core/unrecognized_field Info components/minecraft:behavior.place_block/y_range/2",
        ),
    ];
    let mut wrong = Vec::new();
    for (version, identifier, rest, finding) in rows {
        let (found, _) = told(version, identifier, rest);
        if !found.iter().any(|f| f == finding) {
            wrong.push(format!("{version} {rest}: no `{finding}` in {found:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_hurt_when_wet_that_makes_no_rain_entry_is_told_at_the_component() {
    // a `hurt_on_condition` of the file without a
    // `damage_conditions` list gets no entry, and the component went
    // without a word.
    for (rest, at) in [
        (
            r#""components": {"minecraft:hurt_on_condition": {"zz": 1}, "minecraft:hurt_when_wet": {"value": true}}"#,
            "components",
        ),
        (
            r#""components": {"minecraft:hurt_on_condition": {"damage_conditions": {"cause": "lava"}}, "minecraft:hurt_when_wet": true}"#,
            "components",
        ),
        (
            r#""components": {}, "component_groups": {"g": {"minecraft:hurt_on_condition": 5, "minecraft:hurt_when_wet": true}}"#,
            "component_groups/g",
        ),
    ] {
        let (found, written) = told("1.12.0", "demo:x", rest);
        has(
            &found,
            &format!(
                "entity_server/component_removed_by_upgrade Info {at}/minecraft:hurt_when_wet"
            ),
        );
        assert!(!written.contains("in_water_or_rain"), "{written}");
    }
    // A list takes the entry, and nothing is to tell.
    let (found, written) = told(
        "1.12.0",
        "demo:x",
        r#""components": {"minecraft:hurt_on_condition": {"damage_conditions": []}, "minecraft:hurt_when_wet": {"value": true}}"#,
    );
    assert!(written.contains("in_water_or_rain"), "{written}");
    assert!(
        !found.iter().any(|f| f.contains("hurt_when_wet")),
        "{found:#?}"
    );
}

#[test]
fn a_member_of_hurt_when_wet_beside_its_value_is_told() {
    let (found, written) = told(
        "1.12.0",
        "demo:x",
        r#""components": {"minecraft:hurt_when_wet": {"value": true, "zz": 3}}"#,
    );
    has(
        &found,
        "core/unrecognized_field Info components/minecraft:hurt_when_wet/zz",
    );
    assert!(written.contains("in_water_or_rain"), "{written}");
}

#[test]
fn a_fall_damage_beside_a_damage_sensor_without_a_trigger_list_is_carried() {
    // the step took `fall_damage` and returned at a
    // `triggers` that is no list, so the component and its 2.5 went without a word. The
    // value that is no list is replaced by the list of the `fall` trigger, and told.
    for (section, sensor, at) in [
        ("components", r#"{"triggers": "none"}"#, "/triggers"),
        ("components", r#"{"triggers": true}"#, "/triggers"),
        ("component_groups/g", "7", ""),
    ] {
        let members = format!(
            r#"{{"minecraft:damage_sensor": {sensor}, "minecraft:fall_damage": {{"value": 2.5}}}}"#
        );
        let rest = if section == "components" {
            format!(r#""components": {members}"#)
        } else {
            format!(r#""components": {{}}, "component_groups": {{"g": {members}}}"#)
        };
        let (found, written) = told("1.12.0", "demo:x", &rest);
        assert!(
            written.contains(r#""damage_multiplier": 2.5"#),
            "{sensor}: {written}"
        );
        has(
            &found,
            &format!("core/invalid_type Info {section}/minecraft:damage_sensor{at}"),
        );
    }
    // A `null` sensor is an absent one: the trigger is made and nothing is told.
    let (found, written) = told(
        "1.12.0",
        "demo:x",
        r#""components": {"minecraft:damage_sensor": null, "minecraft:fall_damage": {"value": 2.5}}"#,
    );
    assert!(written.contains(r#""damage_multiplier": 2.5"#), "{written}");
    assert!(
        !found.iter().any(|f| f.contains("damage_sensor")),
        "{found:#?}"
    );
}

#[test]
fn a_stop_if_holding_item_of_the_file_below_1_26_30_is_told() {
    // the member gate forgets the member below 1.26.30 and
    // its finding was held back as if the 1.26.20 step had written the `false`.
    let at = "components/minecraft:behavior.pickup_items/stop_if_holding_item";
    // At 1.26.20 the goal is read by its typed struct, which lacks the member: the strict
    // slice refuses the document.
    let refused = crate::common::outcome(
        &doc(
            "1.26.20",
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:behavior.pickup_items": {"priority": 1, "stop_if_holding_item": true}}}"#,
        ),
        &cx(),
    );
    assert!(refused.value.is_none());
    for version in ["1.20.0"] {
        for value in ["false", "true"] {
            let (found, _) = told(
                version,
                "demo:x",
                &format!(
                    r#""components": {{"minecraft:behavior.pickup_items": {{"priority": 1, "stop_if_holding_item": {value}}}}}"#
                ),
            );
            let here: Vec<_> = found.iter().filter(|f| f.ends_with(at)).collect();
            assert_eq!(
                here,
                [&format!("core/unrecognized_field Info {at}")],
                "{version} {value}: {found:#?}"
            );
        }
        // The `false` the step writes is not the file's: nothing is told.
        let (found, _) = told(
            version,
            "demo:x",
            r#""components": {"minecraft:behavior.pickup_items": {"priority": 1}}"#,
        );
        assert!(!found.iter().any(|f| f.ends_with(at)), "{found:#?}");
    }
}

#[test]
fn the_upgrades_that_go_with_an_entity_version_are_told() {
    // an `entity_version` that is refused, or gated, takes
    // the payload's `upgrades` with it, and the one finding
    // was at `description/entity_version`.
    // The 1.26.20 toggle gate is no refusal: it takes nothing with it.
    for (version, entity_version) in [
        ("1.26.30", r#""x""#),
        ("1.26.30", r#"{"upgrades": [{"upgrade_to": 1}]}"#),
    ] {
        let (found, written) = told(
            version,
            "demo:x",
            &format!(
                r#""description": {{"identifier": "demo:x", "entity_version": {entity_version}}}, "components": {{}}, "upgrades": {{"h": {{}}}}"#
            ),
        );
        // An information of the crate's own (no game line for the member).
        has(&found, "core/dropped_field Info upgrades");
        assert!(!written.contains("upgrades"), "{written}");
    }
    // A failure inside `entity_version` takes the whole member: told at the member too.
    let (found, _) = told(
        "1.26.30",
        "demo:x",
        r#""description": {"identifier": "demo:x", "entity_version": {"upgrades": [{"upgrade_to": 1}]}}, "components": {}"#,
    );
    has(
        &found,
        // The game's level-3 structure line, a kept error.
        "entity_server/no_string_name Error description/entity_version/upgrades/0/name",
    );
    has(&found, "core/dropped_field Info description/entity_version");
    has_not_dropped(&found, "Info upgrades");
    // The handlers of a version that reads stay, and nothing is told.
    let (found, written) = told(
        "1.26.30",
        "demo:x",
        r#""description": {"identifier": "demo:x", "entity_version": {"upgrades": [{"upgrade_to": 1, "name": "h"}]}}, "components": {}, "upgrades": {"h": {}}"#,
    );
    assert!(written.contains(r#""upgrades": { "h": {} }"#), "{written}");
    has_none_dropped(&found);
}

#[test]
fn a_member_of_entity_version_the_reader_does_not_read_is_told() {
    // the version is rebuilt from `upgrades`, and an entry
    // from `upgrade_to` and `name`.
    let (found, written) = told(
        "1.26.30",
        "demo:x",
        r#""description": {"identifier": "demo:x", "entity_version": {"upgrades": [{"upgrade_to": 1, "name": "h", "zz": 3}], "yy": 4}}, "components": {}, "upgrades": {"h": {}}"#,
    );
    has(
        &found,
        "core/unrecognized_field Info description/entity_version/yy",
    );
    has(
        &found,
        "core/unrecognized_field Info description/entity_version/upgrades/0/zz",
    );
    assert!(written.contains(r#""name": "h""#), "{written}");
}

#[test]
fn the_skip_key_and_a_payload_version_that_is_not_the_document_s_are_told() {
    // `do_not_upgrade` is read as a flag and
    // `format_version` in the payload by the version selection; neither is written.
    for version in ["1.16.0", "1.26.50"] {
        let (found, written) = told(
            version,
            "demo:x",
            r#""components": {}, "do_not_upgrade": true"#,
        );
        has(&found, "core/dropped_field Info do_not_upgrade");
        assert!(!written.contains("do_not_upgrade"), "{written}");
        let (found, _) = told(
            version,
            "demo:x",
            r#""components": {}, "format_version": "1.2.0""#,
        );
        has(&found, "core/unrecognized_field Info format_version");
        // The payload's version that IS the document's says nothing.
        let (found, _) = told(
            version,
            "demo:x",
            &format!(r#""components": {{}}, "format_version": "{version}""#),
        );
        assert!(
            !found.iter().any(|f| f.ends_with("format_version")),
            "{found:#?}"
        );
    }
}

#[test]
fn a_ranged_radius_pair_whose_min_is_above_its_max_is_the_range_as_written() {
    // The game's 1.26.40 → 1.26.50 upgrade makes `attack_range`
    // {min = `attack_radius_min`, max = `attack_radius`} with no check, and
    // the typed range binds `min` / `max` with no order
    // constraint: the pair is the range in the order written, no member is unknown, and the
    // written text reads again to itself.
    for version in ["1.26.40", "1.20.0"] {
        let (found, written) = told(
            version,
            "demo:x",
            r#""components": {"minecraft:behavior.ranged_attack": {"priority": 1, "attack_radius_min": 10, "attack_radius": 2}}"#,
        );
        assert!(
            !found
                .iter()
                .any(|f| f.contains("Warning") || f.contains("Error")),
            "{version}: {found:#?}"
        );
        assert!(
            // (The 1.26.40 struct holds `f32`s, written `4.0`.)
            written
                .replace(".0", "")
                .contains(r#""attack_range": { "min": 10, "max": 2 }"#),
            "{version}: {written}"
        );
        assert!(
            !written.contains("attack_radius_min") && !written.contains(r#""attack_radius""#),
            "{version}: {written}"
        );
        rereads(&written);
        // A pair in order is the range, and nothing is told of it.
        let (found, written) = told(
            version,
            "demo:x",
            r#""components": {"minecraft:behavior.ranged_attack": {"priority": 1, "attack_radius_min": 4, "attack_radius": 15}}"#,
        );
        assert!(
            !found.iter().any(|f| f.contains("attack_ra")),
            "{version}: {found:#?}"
        );
        assert!(
            written.contains(r#""attack_range": { "min": 4"#),
            "{written}"
        );
        rereads(&written);
    }
}

#[test]
fn a_half_of_a_ranged_radius_is_told_at_the_member_the_file_has() {
    // a half that is no number took the other half with it,
    // told at `attack_range`, a member the file does not have.
    let at = "components/minecraft:behavior.ranged_attack";
    let (found, written) = told(
        "1.20.0",
        "demo:x",
        r#""components": {"minecraft:behavior.ranged_attack": {"priority": 1, "attack_radius_min": "near", "attack_radius": 9}}"#,
    );
    // The legacy schema reader's type line; strict at 1.20.0, the goal at its
    // defaults.
    has(
        &found,
        &format!("core/unknown_child_option Error {at}/attack_radius_min"),
    );
    assert!(
        !found.iter().any(|f| f.contains("attack_range")),
        "{found:#?}"
    );
    assert!(!written.contains(r#""max": 9"#), "{written}");
}

#[test]
fn a_lower_radius_alone_is_the_range_up_to_the_default_upper_end() {
    // The legacy `attack_radius` defaults to 0, so a lower end alone is
    // `attack_range {min: 4, max: 0}`, as the game's upgrade makes it; nothing is unknown.
    for version in ["1.26.40", "1.20.0"] {
        let (found, written) = told(
            version,
            "demo:x",
            r#""components": {"minecraft:behavior.ranged_attack": {"priority": 1, "attack_radius_min": 4}}"#,
        );
        assert!(
            !found
                .iter()
                .any(|f| f.contains("Warning") || f.contains("Error")),
            "{version}: {found:#?}"
        );
        assert!(
            // (The 1.26.40 struct holds `f32`s, written `4.0`.)
            written
                .replace(".0", "")
                .contains(r#""attack_range": { "min": 4, "max": 0 }"#),
            "{version}: {written}"
        );
        assert!(!written.contains("attack_radius_min"), "{written}");
        rereads(&written);
    }
}

#[test]
fn a_finding_of_a_member_a_lenient_component_read_moved_names_the_member_of_the_file() {
    // the legacy single rider (`riders/0`), the legacy single
    // effect of a projectile (`mob_effect/effects/0`) and the projectile's aliases were
    // moved without a record, so the typed read told of members the file does not have.
    let rows = [
        // `addrider`'s legacy reader is a schema reader (typed first at 1.21.130): the game's
        // type line at the member the file has.
        (
            r#""minecraft:addrider": {"entity_type": 5}"#,
            "core/unknown_child_option Error components/minecraft:addrider/entity_type",
            "riders",
        ),
        (
            r#""minecraft:addrider": {"entity_type": "minecraft:skeleton", "spawn_event": 7}"#,
            "core/unknown_child_option Error components/minecraft:addrider/spawn_event",
            "riders",
        ),
        (
            r#""minecraft:projectile": {"on_hit": {"mob_effect": {"effect": "poison", "amplifier": "strong", "durationeasy": 5}}}"#,
            "core/invalid_value Info components/minecraft:projectile/on_hit/mob_effect/amplifier",
            "effects",
        ),
        (
            // A number, not a bool: the 1.26.30 step makes a bool the name it stands for
            // under the alias too.
            r#""minecraft:projectile": {"shouldbounce": 7}"#,
            "core/invalid_value Info components/minecraft:projectile/shouldbounce",
            "projectile/should_bounce",
        ),
        (
            r#""minecraft:projectile": {"hitWater": "yes"}"#,
            "core/invalid_value Info components/minecraft:projectile/hitWater",
            "projectile/hit_water",
        ),
        (
            r#""minecraft:projectile": {"on_hit": {"impact_damage": {"catchFire": "yes"}}}"#,
            "core/invalid_value Info components/minecraft:projectile/on_hit/impact_damage/catchFire",
            "impact_damage/catch_fire",
        ),
    ];
    let mut wrong = Vec::new();
    for (component, finding, not_at) in rows {
        let (found, _) = told(
            "1.16.0",
            "demo:x",
            &format!(r#""components": {{{component}}}"#),
        );
        if !found.iter().any(|f| f == finding) {
            wrong.push(format!("{component}: no `{finding}` in {found:?}"));
        }
        if let Some(elsewhere) = found.iter().find(|f| f.contains(not_at)) {
            wrong.push(format!("{component}: `{elsewhere}`"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_bool_under_the_alias_shouldbounce_is_converted_as_should_bounce_is() {
    // A bool under the legacy reader's alias `shouldbounce` is converted as `should_bounce`
    // is: it is neither told `InvalidValue` nor read as the default.
    let at = "components/minecraft:projectile";
    for version in ["1.16.0", "1.26.30"] {
        for (flag, name) in [("true", "if_invulnerable"), ("false", "no")] {
            let projectile = |member: &str| {
                told(
                    version,
                    "demo:x",
                    &format!(r#""components": {{"minecraft:projectile": {{"{member}": {flag}}}}}"#),
                )
            };
            let (found, written) = projectile("shouldbounce");
            assert!(found.is_empty(), "{version} {flag}: {found:#?}");
            assert!(
                written.contains(&format!(r#""should_bounce": "{name}""#)),
                "{version} {flag}: {written}"
            );
            assert_eq!(
                (found, written),
                projectile("should_bounce"),
                "{version} {flag}"
            );
        }
        // A string outside the set is the step's to tell, at the member the file has.
        let (found, written) = told(
            version,
            "demo:x",
            r#""components": {"minecraft:projectile": {"shouldbounce": "sometimes"}}"#,
        );
        assert_eq!(
            found,
            [format!(
                "entity_server/not_a_valid_value Error {at}/shouldbounce"
            )],
            "{version}"
        );
        assert!(written.contains(r#""should_bounce": "no""#), "{written}");
        // The member beside its alias is the one read; the alias stays an unknown member.
        let (found, written) = told(
            version,
            "demo:x",
            r#""components": {"minecraft:projectile": {"shouldbounce": true, "should_bounce": "if_no_damage_dealt"}}"#,
        );
        assert_eq!(
            found,
            [format!("core/unrecognized_field Info {at}/shouldbounce")],
            "{version}"
        );
        assert!(
            written.contains(r#""should_bounce": "if_no_damage_dealt""#),
            "{written}"
        );
        // Told, not kept.
        assert!(!written.contains(r#""shouldbounce""#), "{written}");
    }
    // From 1.26.40 the member is a name: no step converts a bool, under either spelling.
    for member in ["shouldbounce", "should_bounce"] {
        let (found, written) = told(
            "1.26.40",
            "demo:x",
            &format!(r#""components": {{"minecraft:projectile": {{"{member}": true}}}}"#),
        );
        assert_eq!(found, [format!("core/invalid_value Info {at}/{member}")]);
        assert!(written.contains(r#""should_bounce": "no""#), "{written}");
    }
}

#[test]
fn the_impact_damage_of_a_projectile_under_its_aliases_is_converted_by_the_1_26_30_step() {
    // The same step's other migration (`impact_damage`) read the member
    // names alone: the old default it writes into `power_multiplier` took the place of the
    // file's `powermultiplier`, and nothing below `onHit` was converted.
    for version in ["1.21.120", "1.26.30"] {
        let projectile = |members: &str| {
            told(
                version,
                "demo:x",
                &format!(r#""components": {{"minecraft:projectile": {{{members}}}}}"#),
            )
        };
        // The file's multiplier under its alias is the multiplier.
        let (found, written) = projectile(r#""on_hit": {"impact_damage": {"powermultiplier": 5}}"#);
        assert!(found.is_empty(), "{version}: {found:#?}");
        assert!(written.contains(r#""power_multiplier": 5"#), "{written}");
        assert_eq!(
            (found, written),
            projectile(r#""on_hit": {"impact_damage": {"power_multiplier": 5}}"#),
            "{version}"
        );
        // `onHit` is `on_hit`: the old default and the old flag below it are converted.
        let (found, written) =
            projectile(r#""onHit": {"impact_damage": {"semi_random_diff_damage": true}}"#);
        assert!(found.is_empty(), "{version}: {found:#?}");
        assert!(written.contains(r#""power_multiplier": 2"#), "{written}");
        assert!(
            written.contains(r#""difficulty_randomization": "additive""#),
            "{written}"
        );
        assert_eq!(
            (found, written),
            projectile(r#""on_hit": {"impact_damage": {"semi_random_diff_damage": true}}"#),
            "{version}"
        );
        // What the typed read tells below a renamed member names the member of the file.
        let (found, _) = projectile(r#""onHit": {"impact_damage": {"powermultiplier": "much"}}"#);
        // The findings are those of the members, each at the member the file has.
        let (of_the_members, _) =
            projectile(r#""on_hit": {"impact_damage": {"power_multiplier": "much"}}"#);
        let as_written: Vec<String> = of_the_members
            .iter()
            .map(|f| {
                f.replace("on_hit", "onHit")
                    .replace("power_multiplier", "powermultiplier")
            })
            .collect();
        assert_eq!(found, as_written, "{version}");
        assert_eq!(
            found[0],
            "core/invalid_value Info components/minecraft:projectile/onHit/impact_damage/powermultiplier",
            "{version}"
        );
    }
}

#[test]
fn the_old_flag_of_impact_damage_under_its_alias_is_converted_by_the_1_26_30_step() {
    // `semirandomdiffdamage` (the
    // `impact_damage` aliases) was the one alias of the step's two migrations left out: told
    // `UnrecognizedField`, the randomization `none`.
    for version in ["1.21.120", "1.26.30"] {
        let projectile = |members: &str| {
            told(
                version,
                "demo:x",
                &format!(
                    r#""components": {{"minecraft:projectile": {{"on_hit": {{"impact_damage": {{{members}}}}}}}}}"#
                ),
            )
        };
        for (flag, name) in [("true", "additive"), ("false", "none")] {
            let (found, written) = projectile(&format!(r#""semirandomdiffdamage": {flag}"#));
            assert!(found.is_empty(), "{version} {flag}: {found:#?}");
            assert!(
                written.contains(&format!(r#""difficulty_randomization": "{name}""#)),
                "{version} {flag}: {written}"
            );
            assert_eq!(
                (found, written),
                projectile(&format!(r#""semi_random_diff_damage": {flag}"#)),
                "{version} {flag}"
            );
        }
        // What the step tells of the member it tells at the alias the file has.
        let (found, _) = projectile(r#""semirandomdiffdamage": "yes""#);
        assert_eq!(
            found,
            [
                "core/invalid_type Info components/minecraft:projectile/on_hit/impact_damage/semirandomdiffdamage"
            ],
            "{version}"
        );
        let (found, written) = projectile(
            r#""semirandomdiffdamage": true, "difficulty_randomization": "multiplicative""#,
        );
        assert_eq!(
            found,
            [
                "entity_server/member_removed_by_upgrade Info components/minecraft:projectile/on_hit/impact_damage/semirandomdiffdamage"
            ],
            "{version}"
        );
        assert!(
            written.contains(r#""difficulty_randomization": "multiplicative""#),
            "{written}"
        );
    }
    // From 1.26.40 no step reads the flag: an unknown member under either spelling, kept.
    for member in ["semirandomdiffdamage", "semi_random_diff_damage"] {
        let (found, written) = told(
            "1.26.40",
            "demo:x",
            &format!(
                r#""components": {{"minecraft:projectile": {{"on_hit": {{"impact_damage": {{"{member}": true}}}}}}}}"#
            ),
        );
        assert_eq!(
            found,
            [format!(
                "core/unrecognized_field Info components/minecraft:projectile/on_hit/impact_damage/{member}"
            )]
        );
        // Told, not kept.
        assert!(
            !written.contains(&format!(r#""{member}": true"#)),
            "{written}"
        );
    }
}

#[test]
fn the_1_21_110_step_sets_the_knockback_flag_below_on_hit_and_not_below_its_alias() {
    // The game's fixer sets, on `on_hit.impact_damage`
    // (`apply_knockback_to_blocking_targets: true`, written unconditionally). The fixer does
    // not read the legacy reader's alias `onHit`, so below it the flag is the file's, or the
    // default. Nothing the file holds goes without a word.
    let flag = "apply_knockback_to_blocking_targets";
    let at = "components/minecraft:projectile";
    for version in ["1.16.0", "1.21.100"] {
        let projectile = |member: &str, damage: &str| {
            told(
                version,
                "demo:x",
                &format!(
                    r#""components": {{"minecraft:projectile": {{"{member}": {{"impact_damage": {{{damage}}}}}}}}}"#
                ),
            )
        };
        let wrote = |written: &str, value: bool| {
            assert!(
                written.contains(&format!(r#""{flag}": {value}"#)),
                "{version}: {written}"
            );
        };
        // Below `on_hit` the step writes `true`, over a `false` of the file, which is noted.
        let (found, written) = projectile("on_hit", r#""damage": 1"#);
        assert!(found.is_empty(), "{version}: {found:#?}");
        wrote(&written, true);
        let (found, written) = projectile("on_hit", &format!(r#""damage": 1, "{flag}": false"#));
        assert_eq!(
            found,
            [format!(
                "core/dropped_field Info {at}/on_hit/impact_damage/{flag}"
            )],
            "{version}"
        );
        wrote(&written, true);
        // Below `onHit` the step writes nothing: the default, or what the file says.
        let (found, written) = projectile("onHit", r#""damage": 1"#);
        assert!(found.is_empty(), "{version}: {found:#?}");
        wrote(&written, false);
        for value in [false, true] {
            let (found, written) =
                projectile("onHit", &format!(r#""damage": 1, "{flag}": {value}"#));
            assert!(found.is_empty(), "{version} {value}: {found:#?}");
            wrote(&written, value);
        }
    }
}

/// Where in the file a member a step moved is, as the loaded document's findings answer it
/// after the loader gave each finding its file: the `look_time` range the
/// 1.21.130 step builds is at the `min_look_time` the file has; a member nothing moved is
/// where it is.
#[test]
fn the_document_answers_where_a_moved_member_is_in_the_file() {
    use bedrock_addon_json::JsonPath;
    let text = doc(
        "1.21.120",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:behavior.look_at_player": {"priority": 1, "min_look_time": 3}}}"#,
    );
    let document = crate::common::parse(&text).expect("the entity loads");
    let goal = [
        "minecraft:entity",
        "components",
        "minecraft:behavior.look_at_player",
    ];
    let at = |member: &[&str]| JsonPath::new().with(&goal).with(member);
    let found = document.diagnostics();
    assert_eq!(
        found.place_of(&at(&["look_time", "min"])),
        at(&["min_look_time"])
    );
    assert_eq!(found.place_of(&at(&["look_time"])), at(&["min_look_time"]));
    assert_eq!(found.place_of(&at(&["priority"])), at(&["priority"]));
}

/// The upgrade-phase `InvalidType` warnings of `components` at `version`, by path, and the
/// written entity.
fn misread(version: &str, components: &str) -> (Vec<String>, String) {
    use bedrock_addon_core::diagnostic::Phase;
    use bedrock_addon_core::document::Content;
    let text = crate::common::doc(
        version,
        &format!(r#"{{"description": {{"identifier": "demo:x"}}, "components": {components}}}"#),
    );
    let (entity, found) = crate::common::stable(&text, &cx());
    let told = found
        .iter()
        .filter(|f| {
            f.phase == Phase::Upgrade
                && f.severity == Severity::Info
                && f.code.id() == "core/invalid_type"
        })
        .map(|f| f.location.json_path.to_string())
        .collect();
    (told, entity.to_json().expect("the entity writes"))
}

#[test]
fn a_simulate_waves_that_is_no_bool_is_read_as_false_and_told() {
    let at = "minecraft:entity/components/minecraft:buoyant/simulate_waves";
    for value in [r#""true""#, "1", "null"] {
        let (told, written) = misread(
            "1.26.0",
            &format!(r#"{{"minecraft:buoyant": {{"simulate_waves": {value}}}}}"#),
        );
        assert_eq!(told, [at], "{value}");
        assert!(
            written.contains(r#""movement_type": "none""#),
            "{value}: {written}"
        );
    }
    for (value, movement) in [("true", "waves"), ("false", "none")] {
        let (told, written) = misread(
            "1.26.0",
            &format!(r#"{{"minecraft:buoyant": {{"simulate_waves": {value}}}}}"#),
        );
        assert!(told.is_empty(), "{value}: {told:?}");
        assert!(
            written.contains(&format!(r#""movement_type": "{movement}""#)),
            "{value}: {written}"
        );
    }
}

#[test]
fn a_pushable_member_that_is_no_bool_is_read_as_true_and_told() {
    let base = "minecraft:entity/components/minecraft:pushable";
    for (pushable, at) in [
        (r#"{"is_pushable": 0}"#, format!("{base}/is_pushable")),
        (
            r#"{"is_pushable_by_piston": "no"}"#,
            format!("{base}/is_pushable_by_piston"),
        ),
        ("7", base.to_owned()),
        ("false", base.to_owned()),
    ] {
        let (told, written) = misread(
            "1.26.0",
            &format!(r#"{{"minecraft:pushable": {pushable}}}"#),
        );
        assert_eq!(told, [at], "{pushable}");
        assert!(
            written.contains("minecraft:pushable_by_entity")
                && written.contains("minecraft:pushable_by_block"),
            "{pushable}: {written}"
        );
    }
    let (told, written) = misread(
        "1.26.0",
        r#"{"minecraft:pushable": {"is_pushable": false, "is_pushable_by_piston": true}}"#,
    );
    assert!(told.is_empty(), "{told:?}");
    assert!(
        !written.contains("minecraft:pushable_by_entity")
            && written.contains("minecraft:pushable_by_block"),
        "{written}"
    );
}

#[test]
fn a_semi_random_diff_damage_that_is_no_bool_is_read_as_false_and_told() {
    let at = "minecraft:entity/components/minecraft:projectile/on_hit/impact_damage/semi_random_diff_damage";
    let projectile = |value: &str| {
        format!(
            r#"{{"minecraft:projectile": {{"on_hit": {{"impact_damage": {{"damage": 1, "semi_random_diff_damage": {value}}}}}}}}}"#
        )
    };
    for value in [r#""true""#, "1"] {
        let (told, written) = misread("1.26.30", &projectile(value));
        assert_eq!(told, [at], "{value}");
        assert!(
            written.contains(r#""difficulty_randomization": "none""#),
            "{value}: {written}"
        );
    }
    for (value, randomization) in [("true", "additive"), ("false", "none")] {
        let (told, written) = misread("1.26.30", &projectile(value));
        assert!(told.is_empty(), "{value}: {told:?}");
        assert!(
            written.contains(&format!(r#""difficulty_randomization": "{randomization}""#)),
            "{value}: {written}"
        );
    }
}

/// Every finding of the entity `identifier` with `components` at `version`, as
/// `<code> <severity> <path below components>`, and the written entity.
fn said(version: &str, identifier: &str, components: &str) -> (Vec<String>, String) {
    use bedrock_addon_core::document::Content;
    let text = crate::common::doc(
        version,
        &format!(
            r#"{{"description": {{"identifier": "{identifier}"}}, "components": {components}}}"#
        ),
    );
    let (entity, found) = crate::common::stable(&text, &cx());
    let said = found
        .iter()
        .map(|f| {
            let path = f.location.json_path.to_string();
            let path = path
                .strip_prefix("minecraft:entity/components/")
                .unwrap_or(&path);
            format!("{} {:?} {path}", f.code.id(), f.severity)
        })
        .collect();
    (said, entity.to_json().expect("the entity writes"))
}

/// The list: each value a step or the last step's typed read took as
/// another value, replaced or dropped is told at the member as the file has it, and the
/// entity holds what it held before.
#[test]
#[expect(clippy::too_many_lines, reason = "one row per case of the table")]
fn a_value_a_step_or_the_typed_read_takes_as_another_is_told_at_the_member() {
    // (version, identifier, components, the finding, what the written entity holds)
    let rows: &[(&str, &str, &str, &str, &str)] = &[
        (
            "1.21.120",
            "demo:x",
            r#"{"minecraft:breedable": {"breeds_with": [{"mate_type": 7, "baby_type": "demo:x", "breed_event": {"event": "e"}}]}}"#,
            "core/invalid_type Info minecraft:breedable/breeds_with/0/mate_type",
            r#""breeds_with": {}"#,
        ),
        (
            "1.21.120",
            "demo:x",
            r#"{"minecraft:breedable": {"breeds_with": "demo:x"}}"#,
            "core/invalid_type Info minecraft:breedable/breeds_with",
            r#""breeds_with": {}"#,
        ),
        (
            "1.21.130",
            "demo:x",
            r#"{"minecraft:breedable": {"breeds_with": {"baby_type": "demo:x"}}}"#,
            "core/missing_required_field Info minecraft:breedable/breeds_with",
            r#""breeds_with": {}"#,
        ),
        (
            "1.21.130",
            "demo:x",
            r#"{"minecraft:breedable": {"breeds_with": [{"mate_type": "demo:x", "weight": 2}]}}"#,
            "core/unrecognized_field Info minecraft:breedable/breeds_with/0/weight",
            r#""breeds_with": { "demo:x": {} }"#,
        ),
        (
            "1.21.120",
            "demo:x",
            r#"{"minecraft:ageable": {"feed_items": "wheat", "transform_to_item": "bowl"}}"#,
            "core/dropped_field Info minecraft:ageable/transform_to_item",
            r#""minecraft:ageable": {"#,
        ),
        (
            "1.21.120",
            "demo:x",
            // No `feed_items` at all (vanilla's own axolotl): nothing is fed, so nothing is
            // lost but the member; the game drops it without a word: INFO.
            r#"{"minecraft:ageable": {"transform_to_item": "bowl"}}"#,
            "core/dropped_field Info minecraft:ageable/transform_to_item",
            r#""minecraft:ageable": {"#,
        ),
        (
            "1.12.0",
            "demo:x",
            r#"{"minecraft:fall_damage": {"value": "2"}}"#,
            "core/invalid_type Info minecraft:fall_damage/value",
            r#""deals_damage": "no""#,
        ),
        (
            "1.12.0",
            "demo:x",
            r#"{"minecraft:damage_sensor": [{"cause": "fall", "deals_damage": false}], "minecraft:fall_damage": {"value": 2}}"#,
            "core/dropped_field Info minecraft:damage_sensor/0/deals_damage",
            r#""damage_multiplier": 2.0"#,
        ),
        (
            "1.16.0",
            "demo:x",
            r#"{"minecraft:behavior.explore_outskirts": {"wait_time": "600"}}"#,
            "core/invalid_type Info minecraft:behavior.explore_outskirts/wait_time",
            r#""max_wait_time": 0.0"#,
        ),
        (
            "1.16.0",
            "demo:x",
            r#"{"minecraft:behavior.explore_outskirts": {"wait_time": 1e39}}"#,
            "core/invalid_value Info minecraft:behavior.explore_outskirts/wait_time",
            r#""max_wait_time": 1"#,
        ),
        (
            "1.13.0",
            "demo:x",
            r#"{"minecraft:behavior.circle_around_anchor": {"radius_change_chance": "5", "height_change_chance": 4}}"#,
            "core/invalid_type Info minecraft:behavior.circle_around_anchor/radius_change_chance",
            r#""radius_adjustment_chance": 1.0"#,
        ),
        (
            "1.13.0",
            "demo:x",
            r#"{"minecraft:behavior.circle_around_anchor": {"radius_change_chance": 5, "height_change_chance": 0.5}}"#,
            "core/invalid_value Info minecraft:behavior.circle_around_anchor/height_change_chance",
            r#""height_adjustment_chance": 1.0"#,
        ),
        (
            "1.13.0",
            "minecraft:cod",
            r#"{"minecraft:behavior.swim_wander": {"interval": "x"}}"#,
            "core/invalid_type Info minecraft:behavior.swim_wander/interval",
            r#""interval": 1.0"#,
        ),
        (
            "1.21.70",
            "demo:x",
            r#"{"minecraft:leashable": {"soft_distance": 2, "presets": {"soft_distance": 4}}}"#,
            "core/invalid_type Info minecraft:leashable/presets",
            r#""presets": [ { "soft_distance": 2, "spring_type": "bouncy""#,
        ),
        (
            "1.19.0",
            "demo:x",
            r#"{"minecraft:behavior.take_flower": {"filters": {"all_of": {"test": "is_family", "value": "x"}}}}"#,
            "core/invalid_type Info minecraft:behavior.take_flower/filters/all_of",
            r#""all_of": [ { "test": "is_daytime", "value": true } ]"#,
        ),
        (
            "1.19.0",
            "demo:x",
            r#"{"minecraft:behavior.offer_flower": {"filters": {"all_of": 7}}}"#,
            "core/invalid_type Info minecraft:behavior.offer_flower/filters/all_of",
            r#""all_of": [ { "test": "is_daytime", "value": true } ]"#,
        ),
        (
            "1.19.50",
            "demo:x",
            r#"{"minecraft:behavior.trade_with_player": {"filters": {"all_of": "x"}}}"#,
            "core/invalid_type Info minecraft:behavior.trade_with_player/filters/all_of",
            r#""all_of": [ { "test": "in_water", "value": false }"#,
        ),
        (
            "1.12.0",
            "minecraft:iron_golem",
            r#"{"minecraft:behavior.target_when_pushed": {"priority": 1, "entity_types": 7}}"#,
            "core/invalid_type Info minecraft:behavior.target_when_pushed/entity_types",
            // The fixer's `minecraft:filters` is no member the descriptor reads: told, not
            // kept.
            r#""entity_types": [ {} ]"#,
        ),
        // The typed read of the last step: a goal that is `null` is absent.
        (
            "1.26.40",
            "demo:x",
            r#"{"minecraft:behavior.beg": null}"#,
            "core/value_rewritten Info minecraft:behavior.beg",
            r#""description""#,
        ),
        // An object where a number or a range stands: the member the range does not read.
        // (From 1.21.89 the strict slice refuses it: told below.)
        (
            "1.21.80",
            "demo:x",
            // The legacy schema reader takes a number only: its type line, the goal at its
            // defaults.
            r#"{"minecraft:behavior.ranged_attack": {"attack_interval": {"a": 1}}}"#,
            "core/unknown_child_option Error minecraft:behavior.ranged_attack/attack_interval",
            r#""minecraft:behavior.ranged_attack": { "in_range_movement_mode": "hold_position" }"#,
        ),
        (
            "1.26.30",
            "demo:x",
            r#"{"minecraft:behavior.beg": {"look_time": {"a": 1, "min": 2}}}"#,
            "core/unrecognized_field Info minecraft:behavior.beg/look_time/a",
            // beg's `look_time` is read by the integer range reader, which reads `min`.
            r#""look_time": { "min": 2 }"#,
        ),
        (
            "1.21.100",
            "demo:x",
            r#"{"minecraft:behavior.take_block": {"xz_range": {"a": 1}}}"#,
            "core/unrecognized_field Info minecraft:behavior.take_block/xz_range/a",
            r#""xz_range": {}"#,
        ),
        (
            "1.16.0",
            "demo:x",
            r#"{"minecraft:projectile": {"on_hit": {"impact_damage": {"damage": {"a": 1}}}}}"#,
            "core/unrecognized_field Info minecraft:projectile/on_hit/impact_damage/damage/a",
            r#""damage": {}"#,
        ),
    ];
    // Every row is run; the rows that do not hold are shown together.
    let mut wrong = Vec::new();
    for (version, identifier, components, finding, holds) in rows {
        let (said, written) = said(version, identifier, components);
        // On one line, as `{ "a": 1 }`.
        let written = written.split_whitespace().collect::<Vec<_>>().join(" ");
        if !said.iter().any(|one| one == finding) {
            wrong.push(format!(
                "{version} {components}: {finding} is not among {said:?}"
            ));
        }
        if !written.contains(holds) {
            wrong.push(format!(
                "{version} {components}: `{holds}` is not in {written}"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // A `components` that is `null` is an absent one (an information marks it), and a well-formed value says nothing.
    let (null, _) = said("1.26.40", "demo:x", "null");
    assert_eq!(
        null,
        ["core/value_rewritten Info minecraft:entity/components"]
    );
    for (version, components) in [
        (
            "1.21.120",
            r#"{"minecraft:ageable": {"feed_items": ["wheat"], "transform_to_item": "bowl"}}"#,
        ),
        (
            "1.13.0",
            r#"{"minecraft:behavior.circle_around_anchor": {"radius_change_chance": 5}}"#,
        ),
    ] {
        let (said, _) = said(version, "demo:x", components);
        assert!(said.is_empty(), "{version} {components}: {said:#?}");
    }
}

/// The 1.12.0 fixer gives the iron golem's `target_when_pushed` an entity type whose
/// filter is under `minecraft:filters` / `minecraft:all_of` (the fixer writes them,
/// and nothing else in the game reads either string; the schema
/// reader matches member names by their exact hash): the reader does not read it. The crate
/// tells it at the member and does not keep it.
#[test]
fn the_iron_golem_fixer_s_prefixed_filter_is_not_read() {
    use crate::common::stable;
    let text = r#"{"format_version": "1.12.0", "minecraft:entity": {"description": {"identifier": "minecraft:iron_golem"}, "components": {}}}"#;
    let (entity, found) = stable(text, &cx());
    let at = "minecraft:entity/components/minecraft:behavior.target_when_pushed/entity_types/0/minecraft:filters";
    assert!(
        found
            .iter()
            .any(|f| f.code.id() == "core/unrecognized_field"
                && f.location.json_path.to_string() == at),
        "{found:#?}"
    );
    let written = entity.to_json().unwrap();
    assert!(!written.contains("minecraft:filters"), "{written}");
}

/// A swim-wander interval beyond an int: what the game's `asInt` makes of it is a developer
/// assert at most, no content-log line, so the crate's note is an information;
/// a fraction is truncated with an information as before.
#[test]
fn a_swim_wander_interval_beyond_an_int_is_an_information() {
    for interval in ["1e10", "2.5"] {
        let before = format!(
            r#"{{"format_version": "1.13.0", "minecraft:entity": {{"description": {{"identifier": "minecraft:cod"}},
        "components": {{"minecraft:behavior.swim_wander": {{"interval": {interval}, "look_ahead": 2.0}}}}}}}}"#
        );
        let (_, found) = run_text::<v1_13_0::Entity>(&before, Run::default(), &cx());
        let severities: Vec<Severity> = found
            .iter()
            .filter(|d| d.code.id() == "core/invalid_value")
            .map(|d| d.severity)
            .collect();
        assert_eq!(severities, [Severity::Info], "{interval}");
    }
}
