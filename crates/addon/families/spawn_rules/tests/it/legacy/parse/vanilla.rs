//! Standard spawn rules the game itself wrote or tests with: a document using every key, the
//! five drop-4 rules and the engine's template.

use bedrock_addon_core::id::EntityId;
use bedrock_addon_family_spawn_rules::{Condition, Difficulty, MobSpawnRules, OneOrMany};
use bedrock_addon_family_spawn_rules::{PopulationControl, SpawnRules};

use bedrock_addon_core::diagnostic::Severity;

use crate::common::{
    DROP_4, context, engine_standard_template, fixture, found, loads, names, rejected, standard,
};

/// The two conditions of the all-keys document, and the spawn rules of the first.
fn all_keys() -> (Condition, MobSpawnRules, Condition) {
    let document = loads(&fixture("legacy_all_keys.json"), &context());
    let conditions = standard(&document).conditions.clone().expect("conditions");
    let first = conditions[0].clone();
    let rules = first.to_spawn_rules();
    (first, rules, conditions[1].clone())
}

#[test]
fn a_document_using_every_key_loads_without_a_finding() {
    let document = loads(&fixture("legacy_all_keys.json"), &context());
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    let rules = standard(&document);
    assert_eq!(
        rules.description.population_control(),
        Some(PopulationControl::Animal)
    );
    assert_eq!(rules.conditions.as_ref().unwrap().len(), 2);
}

#[test]
fn the_first_condition_reads_its_weight_event_and_biome_filter() {
    let (first, rules, _) = all_keys();
    assert_eq!(first.spawn_weight(), 8);
    assert!(first.spawn_event.is_some());
    assert!(first.biome_filter.is_some());
    assert_eq!(rules.rarity, 3);
}

#[test]
fn the_first_condition_reads_its_caps_and_block_filters() {
    let (_, r, _) = all_keys();
    assert_eq!((r.surface_cap, r.underground_cap), (4, 2));
    assert_eq!(r.spawns_on_blocks.len(), 1);
    assert_eq!(r.spawns_on_blocks_prevented.len(), 2);
    assert_eq!(
        (r.spawns_above_blocks.len(), r.above_block_distance),
        (1, 3)
    );
}

#[test]
fn the_first_condition_reads_its_herd() {
    let (_, r, _) = all_keys();
    assert_eq!(r.herds.len(), 1);
    let herd = &r.herds[0];
    assert_eq!((herd.min_size, herd.max_size), (2, 4));
    assert_eq!(
        (herd.event.as_str(), herd.event_skip_count),
        ("minecraft:entity_born", 1)
    );
    assert_eq!(
        (herd.initial_event.as_str(), herd.initial_event_count),
        ("minecraft:start", 2)
    );
}

#[test]
fn the_first_condition_reads_its_permutations_and_guaranteed_spawns() {
    let (_, r, _) = all_keys();
    assert_eq!(
        r.permutations,
        vec![
            (95, EntityId::parse("x:mob")),
            (5, EntityId::parse("x:mob_baby"))
        ]
    );
    assert_eq!(r.guaranteed, vec![(1, EntityId::parse("x:mob_baby"))]);
}

#[test]
fn the_first_condition_reads_its_range_filters() {
    let (_, r, _) = all_keys();
    assert_eq!((r.brightness_min, r.brightness_max), (7, 15));
    assert_eq!((r.height_min, r.height_max), (0, 64));
    assert_eq!(
        (r.difficulty_min, r.difficulty_max),
        (Difficulty::Easy, Difficulty::Normal)
    );
    assert_eq!((r.spawn_distance_min, r.spawn_distance_max), (12, 100));
    assert_eq!((r.world_age_min, r.world_age_max), (100, 2000));
}

#[test]
fn the_first_condition_reads_its_delay_village_and_mob_event() {
    let (_, r, _) = all_keys();
    assert_eq!((r.delay_min, r.delay_max), (600, 660));
    assert_eq!(
        (r.delay_identifier.as_str(), r.delay_spawn_chance),
        ("x:mob", 25)
    );
    assert_eq!(r.mob_event, "minecraft:pillager_patrols_event");
    assert_eq!((r.village_distance, r.village_border_tolerance), (48, 32));
}

#[test]
fn the_first_condition_reads_its_flags() {
    let (_, r, _) = all_keys();
    assert!(r.adjust_for_weather);
    assert!(r.surface_spawner && r.underground_spawner && r.underwater_spawner && r.lava_spawner);
    assert!(!r.bubble_spawner);
    assert!(r.experimental && r.persistent);
}

#[test]
fn the_second_condition_reads_a_herd_array_and_a_permutation_object() {
    let (_, _, second) = all_keys();
    assert!(matches!(second.herd, Some(OneOrMany::Many(ref h)) if h.len() == 2));
    assert!(matches!(second.permute_type, Some(OneOrMany::One(_))));
    let r = second.to_spawn_rules();
    assert_eq!(r.herds.len(), 2);
    assert_eq!(
        (r.herds[1].min_size, r.herds[1].event.as_str()),
        (3, "minecraft:make_white")
    );
    assert_eq!(second.spawn_weight(), 100);
}

#[test]
fn the_drop_4_spawn_rules_load_without_a_finding() {
    for name in DROP_4 {
        let document = loads(&fixture(&format!("drop_4/{name}.json")), &context());
        assert!(
            document.diagnostics().is_empty(),
            "{name}: {:#?}",
            document.diagnostics()
        );
        assert!(
            matches!(document.value(), SpawnRules::Standard(_)),
            "{name}"
        );
    }
}

#[test]
fn frostbite_has_three_conditions_of_weights_50_45_and_25() {
    let frostbite = loads(&fixture("drop_4/frostbite.json"), &context());
    let weights: Vec<_> = standard(&frostbite)
        .conditions
        .as_ref()
        .expect("conditions")
        .iter()
        .map(Condition::spawn_weight)
        .collect();
    assert_eq!(weights, [50, 45, 25]);
}

/// Vanilla's 1.26.70 stray declares the engine's own version. The game picks the reader by the
/// version alone, in every world, and its simplified parser (half open to the engine) does not
/// read the engine's version: the game refuses its own file.
#[test]
fn the_1_26_70_stray_is_refused_in_every_world() {
    let d = rejected(&fixture("vanilla_1.26.70/stray.json"), &context());
    assert_eq!(
        names(&d, Severity::Error),
        ["core/no_parser_for_version", "spawn_rules/failed_rules"]
    );
}

#[test]
fn the_engine_s_standard_template_loads_without_a_finding() {
    let document = loads(&engine_standard_template(), &context());
    assert!(
        found(document.diagnostics()).is_empty(),
        "{:#?}",
        document.diagnostics()
    );
}
