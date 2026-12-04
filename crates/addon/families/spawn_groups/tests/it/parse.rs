//! Reading a spawn group into the typed value: the members of a condition and what the runtime
//! keeps of them, the defaults, and the documents that are refused.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::id::EntityId;
use bedrock_addon_family_spawn_groups::Difficulty;

use super::common::{closes_with, has_text, loads, missing_field, one, rejected, template};

#[test]
fn a_group_reads_its_identifier_and_population_control() {
    let document = loads(&template(r#""minecraft:spawns_on_surface": {}"#));
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    assert_eq!(document.description.identifier.as_str(), "test:test_mob");
    assert_eq!(
        document.description.population_control.as_deref(),
        Some("monster")
    );
}

#[test]
fn the_identifier_is_kept_verbatim() {
    let text = r#"{"format_version": "1.11.0", "minecraft:spawn_groups": {"description": {"identifier": "pig"}, "conditions": [{}]}}"#;
    assert_eq!(loads(text).description.identifier.as_str(), "pig");
}

#[test]
fn a_group_without_an_identifier_is_refused_with_the_game_s_text() {
    let d = rejected(r#"{ "format_version": "1.8.0", "minecraft:spawn_groups": {} }"#);
    assert!(
        has_text(
            &d,
            missing_field,
            Severity::Error,
            "Missing identifier in spawn rule file"
        ),
        "{d:#?}"
    );
    assert!(closes_with(&d, "Failed to load spawn groups"), "{d:#?}");
    assert_eq!(d.len(), 2);
}

#[test]
fn a_weight_default_is_read() {
    assert_eq!(one(r#""minecraft:weight": { "default": 50 }"#).0, 50);
}

#[test]
fn a_condition_without_a_weight_weighs_100() {
    assert_eq!(one(r#""minecraft:spawns_on_surface": {}"#).0, 100);
}

#[test]
fn a_negative_weight_default_weighs_zero() {
    assert_eq!(one(r#""minecraft:weight": { "default": -3 }"#).0, 0);
}

#[test]
fn a_density_limit_reads_both_caps() {
    let (_, r, _) = one(r#""minecraft:density_limit": { "surface": 50, "underground": 50 }"#);
    assert_eq!((r.surface_cap, r.underground_cap), (50, 50));
}

#[test]
fn an_empty_density_limit_has_no_caps() {
    let (_, r, _) = one(r#""minecraft:density_limit": {}"#);
    assert_eq!((r.surface_cap, r.underground_cap), (-1, -1));
}

#[test]
fn block_filters_read_into_the_runtime_rules() {
    let (_, r, d) = one(
        r#""minecraft:spawns_on_block_filter": ["test:block"], "minecraft:spawns_on_block_prevented_filter": ["test:block"], "minecraft:spawns_above_block_filter": { "blocks": "test:block", "distance": 10 }"#,
    );
    assert!(d.is_empty(), "{d:#?}");
    assert_eq!(r.spawns_on_blocks.len(), 1);
    assert_eq!(r.spawns_on_blocks_prevented.len(), 1);
    assert_eq!(
        (r.spawns_above_blocks.len(), r.above_block_distance),
        (1, 10)
    );
}

#[test]
fn an_above_block_filter_without_a_distance_is_one_block_high() {
    let (_, r, _) = one(r#""minecraft:spawns_above_block_filter": { "blocks": "test:block" }"#);
    assert_eq!(r.above_block_distance, 1);
}

#[test]
fn an_empty_block_filter_reads_no_blocks() {
    let (_, r, d) = one(r#""minecraft:spawns_on_block_filter": []"#);
    assert!(d.is_empty() && r.spawns_on_blocks.is_empty());
}

#[test]
fn a_herd_object_reads_like_a_one_element_array() {
    let fields = r#""min_size": 2, "max_size": 4, "event": "e", "event_skip_count": 1, "initial_event": "i", "initial_event_count": 3"#;
    let (_, object, _) = one(&format!(r#""minecraft:herd": {{ {fields} }}"#));
    let (_, array, _) = one(&format!(r#""minecraft:herd": [{{ {fields} }}]"#));
    assert_eq!(object.herds, array.herds);
    let herd = &object.herds[0];
    assert_eq!((herd.min_size, herd.max_size), (2, 4));
    assert_eq!((herd.event.as_str(), herd.event_skip_count), ("e", 1));
    assert_eq!(
        (herd.initial_event.as_str(), herd.initial_event_count),
        ("i", 3)
    );
}

#[test]
fn an_empty_herd_has_the_default_size_of_one() {
    let (_, defaults, _) = one(r#""minecraft:herd": {}"#);
    let herd = &defaults.herds[0];
    assert_eq!(
        (herd.min_size, herd.max_size, herd.event.as_str()),
        (1, 1, "")
    );
    assert_eq!(
        (
            herd.event_skip_count,
            herd.initial_event.as_str(),
            herd.initial_event_count
        ),
        (0, "", 0)
    );
}

#[test]
fn permute_types_read_their_weights_and_guaranteed_counts() {
    let (_, r, _) = one(
        r#""minecraft:permute_type": [{ "weight": 30, "entity_type": "test:test_permute_1" }, { "weight": 70, "entity_type": "test:test_permute_2", "guaranteed_count": 1, "min_guaranteed": 2 }]"#,
    );
    assert_eq!(
        r.permutations,
        vec![
            (30, EntityId::parse("test:test_permute_1")),
            (70, EntityId::parse("test:test_permute_2"))
        ]
    );
    assert_eq!(
        r.guaranteed,
        vec![(1, EntityId::parse("test:test_permute_2"))]
    );
}

#[test]
fn a_brightness_filter_reads_min_and_max() {
    let (_, r, _) = one(r#""minecraft:brightness_filter": { "min": 2, "max": 4 }"#);
    assert_eq!((r.brightness_min, r.brightness_max), (2, 4));
}

#[test]
fn a_brightness_outside_0_to_15_is_clamped() {
    let (_, r, _) = one(r#""minecraft:brightness_filter": { "min": -5, "max": 99 }"#);
    assert_eq!((r.brightness_min, r.brightness_max), (0, 15));
}

#[test]
fn a_height_filter_reads_min_and_max() {
    let (_, r, _) = one(r#""minecraft:height_filter": { "min": 2, "max": 4 }"#);
    assert_eq!((r.height_min, r.height_max), (2, 4));
}

#[test]
fn an_empty_height_filter_has_the_default_range() {
    let (_, r, _) = one(r#""minecraft:height_filter": {}"#);
    assert_eq!((r.height_min, r.height_max), (24, 128));
}

#[test]
fn presence_flags_set_their_spawners() {
    let (_, r, d) = one(
        r#""minecraft:spawns_on_surface": {}, "minecraft:spawns_underground": {}, "minecraft:spawns_underwater": {}, "minecraft:spawns_lava": {}, "minecraft:disallow_spawns_in_bubble": {}, "minecraft:is_persistent": {}, "minecraft:is_experimental": {}"#,
    );
    assert!(d.is_empty());
    assert!(r.surface_spawner && r.underground_spawner && r.underwater_spawner && r.lava_spawner);
    assert!(!r.bubble_spawner && r.persistent && r.experimental);
}

#[test]
fn a_presence_flag_set_to_false_still_sets_its_spawner() {
    let (_, r, _) = one(r#""minecraft:spawns_on_surface": false"#);
    assert!(r.surface_spawner);
}

#[test]
fn a_biome_filter_is_kept_on_the_condition() {
    let document = loads(&template(
        r#""minecraft:biome_filter": {"test": "has_biome_tag", "operator": "==", "value": "animal"}"#,
    ));
    assert!(document.diagnostics().is_empty());
    let condition = &document.conditions.as_ref().unwrap()[0];
    assert!(condition.biome_filter.is_some());
}

#[test]
fn a_difficulty_filter_reads_min_and_max() {
    let (_, r, _) = one(r#""minecraft:difficulty_filter": { "min": "easy", "max": "hard" }"#);
    assert_eq!(
        (r.difficulty_min, r.difficulty_max),
        (Difficulty::Easy, Difficulty::Hard)
    );
}

#[test]
fn difficulty_names_are_case_insensitive() {
    let (_, r, _) = one(r#""minecraft:difficulty_filter": { "min": "EASY" }"#);
    assert_eq!(r.difficulty_min, Difficulty::Easy);
}

#[test]
fn a_distance_filter_reads_min_and_max() {
    let (_, r, d) = one(r#""minecraft:distance_filter": { "min": 2, "max": 4 }"#);
    assert!(d.is_empty());
    assert_eq!((r.spawn_distance_min, r.spawn_distance_max), (2, 4));
}

#[test]
fn a_distance_above_the_cap_is_clamped_to_1024() {
    let (_, r, _) = one(r#""minecraft:distance_filter": { "min": 2, "max": 1025 }"#);
    assert_eq!((r.spawn_distance_min, r.spawn_distance_max), (2, 1024));
    assert_eq!(r.spawn_distance_cap, 1024);
}

#[test]
fn a_world_age_filter_without_a_max_has_no_ceiling() {
    let (_, r, _) = one(r#""minecraft:world_age_filter": { "min": 2 }"#);
    assert_eq!((r.world_age_min, r.world_age_max), (2, u64::MAX));
}

#[test]
fn a_delay_filter_reads_its_members() {
    let (_, r, d) = one(
        r#""minecraft:delay_filter": { "min": 2, "max": 4, "identifier": "test:test_permute_1", "spawn_chance": 20 }"#,
    );
    assert!(d.is_empty());
    assert_eq!(
        (
            r.delay_min,
            r.delay_max,
            r.delay_identifier.as_str(),
            r.delay_spawn_chance
        ),
        (2, 4, "test:test_permute_1", 20)
    );
}

#[test]
fn a_negative_delay_min_is_clamped_to_zero() {
    let (_, r, _) =
        one(r#""minecraft:delay_filter": { "min": -5, "max": 3, "identifier": "x:y" }"#);
    assert_eq!((r.delay_min, r.delay_max), (0, 3));
}

#[test]
fn a_condition_without_a_delay_filter_has_spawn_chance_zero() {
    let (_, r, _) = one(r#""minecraft:spawns_on_surface": {}"#);
    assert_eq!(r.delay_spawn_chance, 0);
}

#[test]
fn a_mob_event_filter_reads_its_event() {
    let (_, r, _) = one(r#""minecraft:mob_event_filter": { "event": "minecraft:village_raid" }"#);
    assert_eq!(r.mob_event, "minecraft:village_raid");
}

#[test]
fn a_player_in_village_filter_reads_distance_and_tolerance() {
    let (_, r, d) = one(
        r#""minecraft:player_in_village_filter": { "distance": 10, "village_border_tolerance": 4 }"#,
    );
    assert!(d.is_empty());
    assert_eq!((r.village_distance, r.village_border_tolerance), (10, 4));
}

#[test]
fn a_spawn_event_is_kept_without_a_finding() {
    let document = loads(&template(r#""minecraft:spawn_event": {"event": "x"}"#));
    assert!(document.diagnostics().is_empty());
    assert!(
        document.conditions.as_ref().unwrap()[0]
            .spawn_event
            .is_some()
    );
}

#[test]
fn a_document_whose_payload_key_is_the_spawn_rules_one_is_refused() {
    let text = r#"{"format_version": "1.11.0", "minecraft:spawn_rules": {"description": {"identifier": "x:g"}}}"#;
    let d = rejected(text);
    assert_eq!(
        super::common::names(&d, Severity::Error)[0],
        "spawn/missing_identifier_payload",
        "{d:#?}"
    );
    assert!(
        has_text(
            &d,
            |c| matches!(c.id(), "spawn/missing_identifier_payload"),
            Severity::Error,
            "Missing identifier in spawn rule file"
        ),
        "{d:#?}"
    );
    assert!(closes_with(&d, "Failed to load spawn groups"));
}

#[test]
fn a_root_array_is_refused_as_not_an_object() {
    let d = rejected(r#"[ { "format_version": "1.11.0" } ]"#);
    assert!(
        has_text(
            &d,
            |c| matches!(c.id(), "spawn/not_an_object"),
            Severity::Error,
            "Spawn rules json was not formatted as an object"
        ),
        "{d:#?}"
    );
}

#[test]
fn an_empty_root_array_is_refused_for_its_missing_version() {
    let d = rejected("[]");
    assert!(
        has_text(
            &d,
            |c| matches!(c.id(), "core/no_valid_version"),
            Severity::Error,
            "no valid version passed by the caller or found in the input"
        ),
        "{d:#?}"
    );
}

#[test]
fn a_json_syntax_error_is_the_one_error_and_has_no_closing_line() {
    let d = rejected(
        r#"{ "format_version": "1.11.0", "minecraft:spawn_groups": { "description": { "identifier": "x:g" }, } "#,
    );
    assert_eq!(
        super::common::names(&d, Severity::Error),
        ["core/syntax"],
        "{d:#?}"
    );
    // The game logs nothing and keeps an empty document; this crate refuses the file.
    assert!(!closes_with(&d, "Failed to load spawn groups"));
}

#[test]
fn a_group_without_conditions_loads_with_no_runtime_rules() {
    for text in [
        r#"{"format_version": "1.11.0", "minecraft:spawn_groups": {"description": {"identifier": "x:g"}}}"#,
        r#"{"format_version": "1.11.0", "minecraft:spawn_groups": {"description": {"identifier": "x:g"}, "conditions": {}}}"#,
        r#"{"format_version": "1.11.0", "minecraft:spawn_groups": {"description": {"identifier": "x:g"}, "conditions": []}}"#,
    ] {
        assert!(loads(text).spawn_rules().is_empty(), "{text}");
    }
}
