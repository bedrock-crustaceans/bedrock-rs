//! Reading a `minecraft:processor_list`: its processor types, rules and predicates.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::id::ProcessorListId;
use bedrock_addon_family_jigsaw::{
    Axis, BlockEntityModifier, BlockPredicate, CappedDelegate, IntProvider, PositionPredicate,
    Processor, ProcessorList,
};
use bedrock_addon_shared_shapes::StateValue;

use crate::common::{document, load_fixture, located_errors, names, rejected};

#[test]
fn a_capped_limit_is_a_number_a_constant_or_a_uniform() {
    let jigsaw = load_fixture("processor_types");
    let capped = jigsaw
        .processors
        .get(&ProcessorListId::from_static("demo:capped"))
        .expect("loaded");
    let limits: Vec<&IntProvider> = capped
        .processors
        .iter()
        .map(|p| match p {
            Processor::Capped { limit, .. } => limit,
            other => panic!("{other:?}"),
        })
        .collect();
    assert!(matches!(limits[0], IntProvider::Value(2)));
    assert!(matches!(
        limits[1],
        IntProvider::Constant { value, .. } if *value == 2
    ));
    assert!(matches!(
        limits[2],
        IntProvider::Uniform { min_inclusive, max_inclusive, .. }
            if (*min_inclusive, *max_inclusive) == (1, 3)
    ));
}

#[test]
fn the_rule_predicates_read_their_forms() {
    let jigsaw = load_fixture("predicates");
    let list = jigsaw
        .processors
        .get(&ProcessorListId::from_static("demo:predicates"))
        .expect("loaded");
    let Processor::Rule { rules, .. } = &list.processors[0] else {
        panic!("a rule processor");
    };
    assert_eq!(rules.len(), 9, "every rule kept");
    let BlockPredicate::BlockstateMatch { block_state, .. } = rules[4].input_predicate() else {
        panic!("blockstate_match");
    };
    assert!(!block_state.object, "the string form");
    let BlockPredicate::RandomBlockstateMatch { block_state, .. } = rules[5].input_predicate()
    else {
        panic!("random_blockstate_match");
    };
    assert_eq!(
        block_state.states.get("pillar_axis"),
        Some(&StateValue::String("y".into()))
    );
    let Some(
        position @ PositionPredicate::AxisAlignedLinearPos {
            min_chance,
            max_chance,
            min_dist,
            max_dist,
            ..
        },
    ) = &rules[6].position_predicate
    else {
        panic!("axis_aligned_linear_pos");
    };
    assert_eq!(position.axis(), Some(Axis::Y));
    assert!(min_chance.is_none() && max_chance.is_none());
    assert!(min_dist.is_none() && max_dist.is_none());
    assert!(
        rules[8].block_entity_modifier.is_none(),
        "the empty loot table's modifier is dropped, the rule kept"
    );
}

#[test]
fn an_unknown_block_loads_and_keeps_its_rule() {
    let jigsaw = load_fixture("unknown_block");
    let list = jigsaw
        .processors
        .get(&ProcessorListId::from_static("test:unknown_block"))
        .expect("loaded");
    let Processor::Rule { rules, .. } = &list.processors[0] else {
        panic!("a rule processor");
    };
    assert_eq!(rules[0].output_state.name.as_str(), "test:invalid");
}

#[test]
fn a_limit_neither_a_number_nor_a_well_formed_object_rejects_the_list() {
    let list = r#"{"description": {"identifier": "demo:l"}, "processors": [{"processor_type": "minecraft:capped", "limit": {"type": "uniform", "value": 2}, "delegate": {"processor_type": "minecraft:rule", "rules": []}}]}"#;
    let d = rejected::<ProcessorList>(
        "worldgen/processors/l.json",
        &document("1.21.20", "minecraft:processor_list", list),
    );
    assert_eq!(
        names(&d, Severity::Error),
        ["core/invalid_enum_value", "jigsaw/processors_failed"]
    );
    assert_eq!(
        d.iter()
            .find(|f| f.code.id() == "core/invalid_enum_value")
            .expect("the enum value")
            .location
            .json_path
            .to_string(),
        "minecraft:processor_list/processors/0/limit/type"
    );
    let string = list.replace(r#"{"type": "uniform", "value": 2}"#, r#""2""#);
    let d = rejected::<ProcessorList>(
        "worldgen/processors/l.json",
        &document("1.21.20", "minecraft:processor_list", &string),
    );
    assert_eq!(
        names(&d, Severity::Error),
        ["core/invalid_type", "jigsaw/processors_failed"]
    );
}

#[test]
fn a_null_processor_array_rejects_the_list() {
    let list = r#"{"format_version": "1.21.20", "minecraft:processor_list": {"description": {"identifier": "demo:l"}, "processors": null}}"#;
    let d = rejected::<ProcessorList>("worldgen/processors/l.json", list);
    assert_eq!(
        located_errors(&d),
        [(
            "core/invalid_type",
            "minecraft:processor_list/processors".to_owned()
        )]
    );
}

#[test]
fn a_processor_list_at_1_21_20_reads_its_processors() {
    let jigsaw = load_fixture("each_document_at_1_21_20");
    let list = jigsaw
        .processors
        .get(&ProcessorListId::from_static("demo:ruin_rot"))
        .expect("the processor list");
    assert!(matches!(
        &list.processors[0],
        Processor::ProtectedBlocks { value, .. } if value == "minecraft:features_cannot_replace"
    ));
}

#[test]
fn the_vanilla_trail_ruins_processor_list_reads_its_rules() {
    let jigsaw = load_fixture("vanilla_trail_ruins");
    let roads = jigsaw
        .processors
        .get(&ProcessorListId::from_static(
            "minecraft:trail_ruins_roads_archaeology",
        ))
        .expect("the processor list");
    let Processor::Capped {
        delegate: CappedDelegate::Rule { rules, .. },
        limit: IntProvider::Value(2),
        ..
    } = &roads.processors[1]
    else {
        panic!("a capped rule processor: {:?}", roads.processors[1]);
    };
    assert!(matches!(
        rules[0].block_entity_modifier,
        Some(BlockEntityModifier::AppendLoot { .. })
    ));
    assert!(matches!(
        rules[0].location_predicate(),
        BlockPredicate::AlwaysTrue { .. }
    ));
    let Processor::Rule { rules, .. } = &roads.processors[0] else {
        panic!("a rule processor");
    };
    assert!(matches!(
        &rules[0].input_predicate,
        Some(BlockPredicate::RandomBlockMatch { probability, .. }) if (*probability - 0.2).abs() < 1e-6
    ));
}
