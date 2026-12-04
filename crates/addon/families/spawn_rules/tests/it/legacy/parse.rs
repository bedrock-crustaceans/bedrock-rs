//! Reading a standard document's conditions into values: what a member gives, what an absent or
//! out-of-range one defaults to, and what stays as the author wrote it.

mod vanilla;

use bedrock_addon_core::id::BlockId;
use bedrock_addon_core::id::EntityId;
use bedrock_addon_family_spawn_rules::{Difficulty, OneOrMany, PopulationControl};
use bedrock_addon_shared_shapes::BlockDescriptor;

use crate::common::{
    WRONG_SHAPE_KEYS, condition, context, document, legacy, loads, standard, wrong_shapes,
};

#[test]
fn an_empty_condition_gives_the_default_filters() {
    let (c, r, d) = condition("");
    assert!(d.is_empty(), "{d:#?}");
    assert_eq!(c.spawn_weight(), 100);
    assert_eq!((r.height_min, r.height_max), (i32::MIN, i32::MAX));
    assert_eq!((r.spawn_distance_min, r.spawn_distance_max), (24, 128));
    assert_eq!((r.world_age_min, r.world_age_max), (0, u64::MAX));
    assert_eq!((r.village_distance, r.village_border_tolerance), (0, 0));
    assert_eq!(r.delay_spawn_chance, 0);
    assert!(r.bubble_spawner);
}

#[test]
fn a_weight_default_below_0_reads_as_0() {
    let (c, _, d) = condition(r#""minecraft:weight": {"default": -3}"#);
    assert_eq!(c.spawn_weight(), 0);
    assert!(d.is_empty(), "{d:#?}");
}

#[test]
fn a_weight_without_a_default_weighs_100() {
    let (c, _, d) = condition(r#""minecraft:weight": {}"#);
    assert_eq!(c.spawn_weight(), 100);
    assert!(d.is_empty(), "{d:#?}");
}

#[test]
fn a_rarity_defaults_to_0_and_is_read_when_given() {
    let (_, r, _) = condition(r#""minecraft:weight": {"default": 8}"#);
    assert_eq!(r.rarity, 0);
    let (_, r, _) = condition(r#""minecraft:weight": {"default": 8, "rarity": 3}"#);
    assert_eq!(r.rarity, 3);
}

#[test]
fn a_permutation_without_a_weight_weighs_1() {
    for body in [
        r#""minecraft:permute_type": [{"entity_type": "minecraft:zombie"}]"#,
        r#""minecraft:permute_type": {"entity_type": "minecraft:zombie"}"#,
    ] {
        let (_, rules, d) = condition(body);
        assert!(d.is_empty(), "{body}: {d:#?}");
        assert_eq!(
            rules.permutations,
            vec![(1, EntityId::parse("minecraft:zombie"))],
            "{body}"
        );
    }
}

#[test]
fn a_permutation_s_guaranteed_count_is_read_into_the_guaranteed_spawns() {
    let (_, rules, _) = condition(
        r#""minecraft:permute_type": [{"weight": 1, "entity_type": "x:a", "guaranteed_count": 2, "min_guaranteed": 3}]"#,
    );
    assert_eq!(rules.guaranteed, vec![(2, EntityId::parse("x:a"))]);
}

#[test]
fn a_village_filter_without_a_distance_reads_distance_0_and_the_tolerance_as_given_or_10() {
    let (_, rules, _) =
        condition(r#""minecraft:player_in_village_filter": {"village_border_tolerance": 4}"#);
    assert_eq!(
        (rules.village_distance, rules.village_border_tolerance),
        (0, 4)
    );
    let (_, rules, _) = condition(r#""minecraft:player_in_village_filter": {}"#);
    assert_eq!(
        (rules.village_distance, rules.village_border_tolerance),
        (0, 10)
    );
}

#[test]
fn an_empty_height_filter_reads_the_range_24_to_128() {
    let (_, r, d) = condition(r#""minecraft:height_filter": {}"#);
    assert!(d.is_empty(), "{d:#?}");
    assert_eq!((r.height_min, r.height_max), (24, 128));
}

#[test]
fn a_brightness_range_beyond_0_to_15_is_clamped() {
    let (_, r, _) = condition(r#""minecraft:brightness_filter": {"min": -5, "max": 99}"#);
    assert_eq!((r.brightness_min, r.brightness_max), (0, 15));
}

#[test]
fn an_empty_distance_filter_reads_the_range_24_to_128() {
    let (_, r, _) = condition(r#""minecraft:distance_filter": {}"#);
    assert_eq!((r.spawn_distance_min, r.spawn_distance_max), (24, 128));
}

#[test]
fn a_distance_range_beyond_0_to_128_is_clamped() {
    let (_, r, d) = condition(r#""minecraft:distance_filter": {"min": -4, "max": 500}"#);
    assert_eq!((r.spawn_distance_min, r.spawn_distance_max), (0, 128));
    assert!(!d.has_errors());
}

#[test]
fn a_negative_delay_minimum_is_clamped_to_0() {
    for (min, max) in [(-3, 2), (-5, 3)] {
        let (_, r, _) = condition(&format!(
            r#""minecraft:delay_filter": {{"min": {min}, "max": {max}, "identifier": "x"}}"#
        ));
        assert_eq!(
            (r.delay_min, r.delay_max, r.delay_spawn_chance),
            (0, max, 100),
            "{min}"
        );
    }
}

#[test]
fn a_difficulty_name_is_read_whatever_its_case() {
    let (_, r, d) = condition(r#""minecraft:difficulty_filter": {"min": "EASY"}"#);
    assert!(d.is_empty(), "{d:#?}");
    assert_eq!(
        (r.difficulty_min, r.difficulty_max),
        (Difficulty::Easy, Difficulty::Hard)
    );
}

#[test]
fn a_population_control_is_read_whatever_its_case() {
    let document = loads(
        &document(
            "1.8.0",
            r#"{"description": {"identifier": "x:mob", "population_control": "Monster"}, "conditions": []}"#,
        ),
        &context(),
    );
    assert!(document.diagnostics().is_empty());
    assert_eq!(
        standard(&document).description.population_control(),
        Some(PopulationControl::Monster)
    );
}

#[test]
fn a_flag_is_set_by_its_presence_whatever_its_value() {
    let (_, r, d) =
        condition(r#""minecraft:spawns_on_surface": false, "minecraft:is_persistent": 0"#);
    assert!(d.is_empty(), "{d:#?}");
    assert!(r.surface_spawner && r.persistent);
    let (_, r, _) = condition(r#""minecraft:disallow_spawns_in_bubble": {}"#);
    assert!(!r.bubble_spawner);
}

#[test]
fn a_failed_descriptor_leaves_the_others_of_the_list_in_place() {
    let (c, r, _) =
        condition(r#""minecraft:spawns_on_block_filter": [5, "minecraft:grass_block"]"#);
    assert_eq!(
        r.spawns_on_blocks,
        vec![BlockDescriptor::block(BlockId::parse(
            "minecraft:grass_block"
        ))]
    );
    assert!(c.spawns_on_block_filter.is_some());
}

#[test]
fn an_empty_block_filter_list_reads_as_no_blocks_without_a_finding() {
    let (_, r, d) = condition(r#""minecraft:spawns_on_block_filter": []"#);
    assert!(d.is_empty() && r.spawns_on_blocks.is_empty());
}

#[test]
fn a_condition_that_is_no_object_is_left_out_of_the_list() {
    for element in ["5", "[]"] {
        let document = loads(&legacy(element), &context());
        assert!(
            standard(&document).conditions.as_ref().unwrap().is_empty(),
            "{element}"
        );
    }
}

#[test]
fn a_herd_element_that_is_no_object_is_left_out_of_the_list() {
    let (c, _, _) = condition(r#""minecraft:herd": [3, {"min_size": 2, "max_size": 2}]"#);
    let herds = c.to_spawn_rules().herds;
    assert_eq!(herds.len(), 1);
    assert_eq!((herds[0].min_size, herds[0].max_size), (2, 2));
}

#[test]
fn a_herd_or_permutation_given_as_a_wrong_type_is_left_out() {
    let (_, r, _) = condition(r#""minecraft:herd": [3], "minecraft:permute_type": ["x"]"#);
    assert!(r.herds.is_empty() && r.permutations.is_empty());
}

#[test]
fn conditions_that_are_not_an_array_read_as_absent() {
    let text = document(
        "1.8.0",
        r#"{"description": {"identifier": "x:mob", "population_control": "animal"}, "conditions": {}}"#,
    );
    let document = loads(&text, &context());
    assert!(standard(&document).conditions.is_none());
}

#[test]
fn a_member_written_as_null_reads_as_absent() {
    let document = loads(
        &legacy(r#"{"minecraft:herd": {"min_size": null, "max_size": 3}}"#),
        &context(),
    );
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    let condition = &standard(&document).conditions.as_ref().unwrap()[0];
    let OneOrMany::One(herd) = condition.herd.as_ref().unwrap() else {
        panic!("one herd");
    };
    assert_eq!((herd.min_size, herd.max_size), (None, Some(3)));
    assert_eq!(condition.to_spawn_rules().herds[0].min_size, 1);
}

#[test]
fn a_member_of_the_wrong_shape_is_kept_as_written_and_read_as_its_default() {
    let document = loads(&wrong_shapes(), &context());
    let rules = standard(&document);
    let condition = &rules.conditions.as_ref().unwrap()[0];
    for key in WRONG_SHAPE_KEYS {
        assert!(condition.extra.get(key).is_some(), "{key}");
    }
    let r = condition.to_spawn_rules();
    assert_eq!((r.height_min, r.height_max), (24, 128));
    assert_eq!(r.delay_spawn_chance, 100);
}
