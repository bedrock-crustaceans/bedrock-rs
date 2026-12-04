//! Reading an entity document: the members of its description and payload, its components,
//! groups and events, and the input that is refused.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::{ComponentRef, Placed};
use bedrock_addon_core::id::EntityId;
use bedrock_addon_family_entity_server::{
    Entity, Event, PropertyDefault, PropertyType, SpawnCategory,
};

use crate::common::{COW, codes, cx, doc, json, parse, reparse, stable};

#[test]
fn a_1_26_50_entity_reads_every_member_of_its_document() {
    let (entity, diagnostics) = stable(&doc("1.26.50", COW), &cx());
    assert_eq!(codes(&diagnostics, Severity::Warning), Vec::<&str>::new());
    let description = &entity.description;
    assert_eq!(description.identifier.as_str(), "demo:cow");
    assert!(entity.is_spawnable());
    assert!(entity.is_summonable());
    assert_eq!(description.spawn_category, Some(SpawnCategory::Creature));
    let description_at = bedrock_addon_json::JsonPath::of_keys(["minecraft:entity", "description"]);
    assert_eq!(
        diagnostics
            .unknown()
            .get(&description_at, "is_experimental"),
        Some(&json("false"))
    );
    let mood = &entity.properties()["demo:mood"];
    assert_eq!(mood.kind, PropertyType::Enum);
    assert_eq!(mood.default, Some(PropertyDefault::Enum("calm".to_owned())));
    assert!(matches!(
        entity.properties()["demo:size"].default,
        Some(PropertyDefault::Expression(_))
    ));
    assert_eq!(
        entity.properties()["demo:count"].default,
        Some(PropertyDefault::Int(3))
    );
    assert_eq!(entity.components.len(), 2);
    assert_eq!(
        entity
            .component_group("demo:baby")
            .unwrap()
            .components()
            .len(),
        1
    );
    let born = &entity.events["minecraft:entity_born"];
    assert_eq!(born.name(), "minecraft:entity_born");
    assert_eq!(
        born.node,
        json(r#"{ "add": { "component_groups": ["demo:baby"] } }"#)
    );
}

#[test]
fn null_events_read_as_no_events() {
    let payload =
        r#"{ "description": { "identifier": "demo:x" }, "components": {}, "events": null }"#;
    let (entity, diagnostics) = stable(&doc("1.26.50", payload), &cx());
    assert!(entity.events.is_empty());
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
}

// An object given to an identifier is a wrong type at the member, and no panic.
#[test]
fn an_identifier_that_is_an_object_is_refused_as_a_wrong_type() {
    let rejected = parse(&doc(
        "1.26.50",
        r#"{"description": {"identifier": {}}, "components": {}}"#,
    ))
    .expect_err("the document is rejected");
    let found: Vec<_> = rejected
        .diagnostics
        .iter()
        .filter(|f| f.code.id() == "core/invalid_type")
        .collect();
    assert_eq!(found.len(), 1, "{:#?}", rejected.diagnostics);
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!(
        found[0].location.json_path.to_string(),
        "minecraft:entity/description/identifier"
    );
}

/// The game reads an entity so that a member written as `null` is absent, also at the typed
/// version: a bare strict member keeps its default.
#[test]
fn a_null_member_of_a_typed_component_takes_its_default() {
    let payload = r#"{ "description": { "identifier": "demo:x" }, "components": { "minecraft:insomnia": { "days_until_insomnia": null } } }"#;
    let (entity, diagnostics) = stable(&doc("1.26.50", payload), &cx());
    // The game says nothing; the crate writes the default back where the file has `null`, so
    // the place carries an information.
    let told: Vec<String> = diagnostics
        .iter()
        .map(|f| format!("{:?} {} {}", f.severity, f.code.id(), f.location.json_path))
        .collect();
    assert_eq!(
        told,
        [
            "Info core/value_rewritten minecraft:entity/components/minecraft:insomnia/days_until_insomnia"
        ],
        "{diagnostics:#?}"
    );
    let insomnia = entity
        .components
        .get::<bedrock_addon_family_entity_server::component::Insomnia>()
        .expect("the component is kept");
    assert_eq!(insomnia.days_until_insomnia, 3.0);
}

/// A member the type deprecates is `member "…" is deprecated`, an
/// error in both masks: the entity is not loaded.
#[test]
fn a_deprecated_member_of_a_typed_component_refuses_the_entity() {
    let payload = r#"{ "description": { "identifier": "demo:x" }, "components": { "minecraft:wither_target_highest_damage": { "must_see": true } } }"#;
    let outcome = crate::common::outcome(&doc("1.26.50", payload), &cx());
    assert!(outcome.value.is_none(), "{:#?}", outcome.diagnostics);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|f| f.severity == Severity::Error
                && f.code.id() == "core/member_deprecated"
                && f.location.json_path.to_string()
                    == "minecraft:entity/components/minecraft:wither_target_highest_damage/must_see"),
        "{:#?}",
        outcome.diagnostics
    );
}

/// Below 1.21.89 an unknown member is a warning and is not kept: the conversion to the newest
/// struct does not carry it, so the write-back reads back.
#[test]
fn the_unknown_members_of_a_1_21_80_entity_are_not_kept() {
    let payload = r#"{
      "description": { "identifier": "demo:x", "demo_note": 1 },
      "components": {},
      "demo_root": true
    }"#;
    let (entity, diagnostics) = stable(&doc("1.21.80", payload), &cx());
    let payload = bedrock_addon_json::JsonPath::of_keys(["minecraft:entity"]);
    assert!(diagnostics.unknown().get(&payload, "demo_root").is_none());
    assert!(
        diagnostics
            .unknown()
            .get(&payload.child("description"), "demo_note")
            .is_none()
    );
    assert_eq!(reparse(&entity), entity);
}

/// Below 1.21.89 an unknown component is a warning and is not kept.
#[test]
fn the_unknown_component_of_a_1_21_80_entity_is_not_kept() {
    let payload = r#"{ "description": { "identifier": "demo:x" }, "components": { "demo:thing": { "a": 1 } } }"#;
    let (entity, _) = stable(&doc("1.21.80", payload), &cx());
    assert!(
        entity
            .components
            .iter()
            .all(|entry| !matches!(entry, ComponentRef::Unknown { .. }))
    );
    assert_eq!(reparse(&entity), entity);
}

#[test]
fn a_new_entity_s_default_path_is_its_identifier_below_entities() {
    let entity = Entity::new(EntityId::parse("demo:wolf"));
    assert_eq!(entity.default_path().as_str(), "entities/demo/wolf.json");
}

#[test]
fn a_new_entity_is_not_spawnable() {
    assert!(!Entity::new(EntityId::parse("demo:wolf")).is_spawnable());
}

#[test]
fn a_new_event_holds_its_name() {
    let event = Event::new("demo:go", json("{}"));
    assert_eq!(event.name(), "demo:go");
}
