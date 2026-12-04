//! Reading a simplified document into values: the placement, the conditions and the defaults of
//! what is absent.

use bedrock_addon_family_spawn_rules::Placement;

use crate::common::{REGISTERED, engine, experiment, found, load, loads, modern, simplified};

/// A simplified document with a placement of `kind` and every other placement member given, and
/// one condition using the herd, permutation and mob event members.
fn full_placement(kind: &str) -> String {
    modern(
        "1.21.60",
        &format!(
            r#", "placement": {{"type": "{kind}", "heightmap": "minecraft:motion_blocking", "spawn_predicate": "minecraft:animal", "spawn_obstruction_predicate": "minecraft:mob"}}, "conditions": [{{"weight": 8, "herds": [{{"max": 4}}, {{}}], "permute_types": [{{"weight": 2, "min_guaranteed": 1, "entity_type": "x:baby"}}], "mob_event_filter": "x:event"}}]"#
        ),
    )
}

#[test]
fn every_placement_type_reads_as_written() {
    for kind in [
        "minecraft:on_ground",
        "minecraft:in_water",
        "minecraft:in_lava",
        "minecraft:no_restrictions",
    ] {
        let document = loads(&full_placement(kind), &experiment());
        assert!(
            document.diagnostics().is_empty(),
            "{kind}: {:#?}",
            document.diagnostics()
        );
        let rules = simplified(&document);
        assert_eq!(rules.placement.as_ref().unwrap().resolved_type(), kind);
    }
}

#[test]
fn the_other_placement_members_read_as_written() {
    let document = loads(&full_placement("minecraft:on_ground"), &experiment());
    let placement = simplified(&document).placement.as_ref().unwrap();
    assert_eq!(placement.resolved_heightmap(), "minecraft:motion_blocking");
    assert_eq!(placement.resolved_spawn_predicate(), "minecraft:animal");
    assert_eq!(
        placement.resolved_spawn_obstruction_predicate(),
        "minecraft:mob"
    );
}

#[test]
fn a_herd_without_a_min_reads_a_min_of_1() {
    let document = loads(&full_placement("minecraft:on_ground"), &experiment());
    let herds = simplified(&document).conditions.as_ref().unwrap()[0]
        .herds
        .clone()
        .unwrap();
    assert_eq!((herds[0].min(), herds[0].max()), (1, 4));
}

#[test]
fn an_empty_herd_reads_a_min_and_a_max_of_1() {
    let document = loads(&full_placement("minecraft:on_ground"), &experiment());
    let herds = simplified(&document).conditions.as_ref().unwrap()[0]
        .herds
        .clone()
        .unwrap();
    assert_eq!((herds[1].min(), herds[1].max()), (1, 1));
}

#[test]
fn a_herd_in_the_middle_of_several_reads_its_own_members() {
    let text = modern(
        "1.21.60",
        r#", "conditions": [{"weight": 1, "herds": [{"min": 1}, {"max": 6}, {"min": 2, "max": 6, "event": "minecraft:make_white"}]}]"#,
    );
    let document = loads(&text, &experiment());
    let herds = simplified(&document).conditions.as_ref().unwrap()[0]
        .herds
        .clone()
        .unwrap();
    assert_eq!((herds[1].min(), herds[1].max()), (1, 6));
}

#[test]
fn a_permutation_reads_its_weight_and_min_guaranteed() {
    let document = loads(&full_placement("minecraft:on_ground"), &experiment());
    let condition = &simplified(&document).conditions.as_ref().unwrap()[0];
    let permute = &condition.permute_types.as_ref().unwrap()[0];
    assert_eq!((permute.weight, permute.min_guaranteed), (2, Some(1)));
}

#[test]
fn a_mob_event_filter_reads_as_written() {
    let document = loads(&full_placement("minecraft:on_ground"), &experiment());
    let condition = &simplified(&document).conditions.as_ref().unwrap()[0];
    assert_eq!(condition.mob_event_filter, Some("x:event".to_owned()));
}

#[test]
fn a_placement_of_registered_names_loads_without_a_finding() {
    let document = loads(&modern("1.21.60", REGISTERED), &experiment());
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    let placement = simplified(&document).placement.as_ref().unwrap();
    assert_eq!(
        placement.resolved_spawn_predicate(),
        "minecraft:light_monster"
    );
}

#[test]
fn a_document_without_a_placement_reads_its_optional_members_as_absent() {
    let document = loads(
        &modern("1.21.60", r#", "conditions": [{"weight": 99}]"#),
        &experiment(),
    );
    assert!(document.diagnostics().is_empty());
    let rules = simplified(&document);
    assert!(rules.placement.is_none());
    let condition = &rules.conditions.as_ref().unwrap()[0];
    assert_eq!(condition.weight, 99);
    assert!(condition.herds.is_none() && condition.permute_types.is_none());
    assert!(condition.mob_event_filter.is_none() && condition.biome_filter.is_none());
}

#[test]
fn a_document_with_only_a_description_loads() {
    assert!(load(&modern("1.21.60", ""), &experiment()).is_ok());
}

#[test]
fn a_herd_with_min_above_max_loads_without_a_finding() {
    let document = loads(
        &modern(
            "1.21.60",
            r#", "conditions": [{"weight": 1, "herds": [{"min": 5, "max": 2}]}]"#,
        ),
        &experiment(),
    );
    assert!(document.diagnostics().is_empty());
}

#[test]
fn placement_names_without_a_namespace_resolve_to_the_games_defaults() {
    let document = loads(
        &modern(
            "1.21.60",
            r#", "placement": {"heightmap": "motion_blocking", "spawn_predicate": "monster"}, "conditions": []"#,
        ),
        &experiment(),
    );
    let placement = simplified(&document).placement.as_ref().unwrap();
    assert_eq!(
        placement.resolved_heightmap(),
        "minecraft:motion_blocking_no_leaves"
    );
    assert_eq!(placement.resolved_spawn_predicate(), "minecraft:mob");
}

#[test]
fn an_absent_placement_resolves_to_the_runtime_defaults() {
    let placement = Placement::default();
    assert_eq!(placement.resolved_type(), "minecraft:no_restrictions");
    assert_eq!(
        placement.resolved_heightmap(),
        "minecraft:motion_blocking_no_leaves"
    );
    assert_eq!(
        placement.resolved_spawn_obstruction_predicate(),
        "minecraft:mob"
    );
}

#[test]
fn an_empty_placement_type_resolves_to_the_default_without_a_finding() {
    let document = loads(
        &modern(
            "1.21.60",
            r#", "placement": {"type": ""}, "conditions": []"#,
        ),
        &experiment(),
    );
    assert!(document.diagnostics().is_empty());
}

#[test]
fn the_engine_s_simplified_documents_load_without_a_finding() {
    for name in ["case-5.json", "case-6.json", "case-8.json", "case-9.json"] {
        let document = loads(&engine(name), &experiment());
        assert!(
            found(document.diagnostics()).is_empty(),
            "{name}: {:#?}",
            document.diagnostics()
        );
    }
}
