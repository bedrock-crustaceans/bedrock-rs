//! The Brain: its memories, the components that need the Brain Prototype experiment.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::load::Experiment;

use crate::common::{
    codes, component_keys, cx, doc, outcome, payload_with, refusing_codes, stable, with_code,
    with_components,
};

const BRAIN: &str = r#""brain": { "memories": [
    { "name": "x:target", "type": "entity_ref", "persists": true },
    { "name": "x:has_nectar", "type": "bool" },
    { "name": "x:target", "type": "int" }
], "internal_memory_access_mappings": { "beehive_has_nectar": "x:has_nectar" } }"#;

#[test]
fn brain_without_the_experiment_rejects_the_entity() {
    assert_eq!(
        refusing_codes("1.26.50", &payload_with("x:bee", BRAIN), &cx()),
        ["core/turn_on_toggle"]
    );
    let outcome = outcome(&doc("1.26.50", &payload_with("x:bee", BRAIN)), &cx());
    let found = with_code(&outcome.diagnostics, "core/turn_on_toggle");
    assert_eq!(
        found[0].to_string().rsplit(" | ").next(),
        Some("To use member 'brain', turn on the 'brain_prototype' toggle in settings")
    );
}

#[test]
fn brain_with_the_experiment_keeps_two_memories_of_one_name_and_two_types() {
    let mut brain = cx();
    brain.experiments.insert(Experiment::BrainPrototype);
    let (entity, found) = stable(&doc("1.26.50", &payload_with("x:bee", BRAIN)), &brain);
    let memories = &entity.brain.as_ref().unwrap().memories;
    // The game's memory set takes the name and the type as the key: an
    // `entity_ref` and an `int` of one name are two memories, both kept, nothing said.
    assert_eq!(memories.len(), 3);
    let kinds: Vec<_> = memories
        .iter()
        .filter(|m| m.name == "x:target")
        .map(|m| m.kind)
        .collect();
    assert_eq!(
        kinds,
        [
            bedrock_addon_family_entity_server::MemoryType::EntityRef,
            bedrock_addon_family_entity_server::MemoryType::Int
        ]
    );
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn brain_keeps_the_first_of_two_memories_of_one_name_and_type() {
    let mut brain = cx();
    brain.experiments.insert(Experiment::BrainPrototype);
    let text = payload_with(
        "x:bee",
        r#""brain": { "memories": [ { "name": "x:n", "type": "int", "persists": true }, { "name": "x:n", "type": "int" } ] }"#,
    );
    let (entity, found) = stable(&doc("1.26.50", &text), &brain);
    let memories = &entity.brain.as_ref().unwrap().memories;
    // The game keeps the first, in silence: the
    // later entry is dropped with an information of the crate's own.
    assert_eq!(memories.len(), 1);
    assert_eq!(memories[0].persists, Some(true));
    assert_eq!(codes(&found, Severity::Info), ["core/invalid_value"]);
    assert_eq!(
        found.iter().next().unwrap().location.json_path.to_string(),
        "minecraft:entity/brain/memories/1"
    );
}

#[test]
fn brain_beehive_mapping_must_name_a_bool_memory() {
    let mut brain = cx();
    brain.experiments.insert(Experiment::BrainPrototype);
    let text = payload_with(
        "x:bee",
        r#""brain": { "memories": [ { "name": "x:n", "type": "int" } ], "internal_memory_access_mappings": { "beehive_has_nectar": "x:n" } }"#,
    );
    let (_, found) = stable(&doc("1.26.50", &text), &brain);
    // No line of the game: an information of the crate's own.
    assert_eq!(codes(&found, Severity::Info), ["core/unresolved_reference"]);
}

#[test]
fn brain_below_1_21_130_is_an_unknown_member() {
    // From 1.21.89 a strict slice refuses it; below, it is told and not kept.
    let refused = outcome(&doc("1.21.120", &payload_with("x:bee", BRAIN)), &cx());
    assert!(refused.value.is_none());
    assert_eq!(
        codes(&refused.diagnostics, Severity::Error),
        ["core/unrecognized_field"]
    );
    let (entity, found) = stable(&doc("1.21.80", &payload_with("x:bee", BRAIN)), &cx());
    assert!(entity.brain.is_none());
    assert_eq!(
        codes(&found, Severity::Warning),
        ["core/unrecognized_field"]
    );
    let payload = bedrock_addon_json::JsonPath::of_keys(["minecraft:entity"]);
    assert!(found.unknown().get(&payload, "brain").is_none());
}

/// The Brain memory goals and sensors need the Brain Prototype
/// experiment; without it each is `MissingToggles` and dropped, the entity loads. The generic
/// `memory_behavior.move_to_position.<name>` is not gated.
#[test]
fn brain_components_need_the_brain_prototype() {
    let text = with_components(
        "1.26.50",
        r#""minecraft:memory_behavior.wait": {"duration": {"min": 1, "max": 2}},
           "minecraft:memory_behavior.move_to_position.home": {"priority": 1}"#,
    );
    let (entity, found) = stable(&text, &cx());
    assert_eq!(
        codes(&found, Severity::Info),
        ["core/turn_on_toggle"],
        "{found:#?}"
    );
    assert_eq!(
        component_keys(&entity),
        ["minecraft:memory_behavior.move_to_position.home"]
    );
    let mut brain = cx();
    brain.experiments.insert(Experiment::BrainPrototype);
    let (entity, found) = stable(&text, &brain);
    assert!(found.is_empty(), "{found:#?}");
    assert_eq!(component_keys(&entity).len(), 2);
}

/// `property_memory_mapping` needs the Brain Prototype experiment
/// Without it `MissingToggles` and the member is dropped, the entity loads.
#[test]
fn property_memory_mapping_needs_the_brain_prototype() {
    let text = doc(
        "1.26.50",
        r#"{"description": {"identifier": "x:a", "property_memory_mapping": {"x:p": "x:m"}}, "components": {}}"#,
    );
    let (entity, found) = stable(&text, &cx());
    assert_eq!(
        found.iter().map(|d| d.code.clone()).collect::<Vec<_>>(),
        [
            core_codes::TURN_ON_TOGGLE.with([
                "member",
                "property_memory_mapping",
                "brain_prototype"
            ])
        ]
    );
    assert!(entity.description.property_memory_mapping.is_none());
    let mut brain = cx();
    brain.experiments.insert(Experiment::BrainPrototype);
    let (entity, found) = stable(&text, &brain);
    assert!(found.is_empty(), "{found:#?}");
    assert!(entity.description.property_memory_mapping.is_some());
}
