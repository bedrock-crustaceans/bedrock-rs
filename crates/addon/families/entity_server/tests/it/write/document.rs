//! Writing an entity document back: round trips, and the members written.

use bedrock_addon_core::document::Content;
use bedrock_addon_core::id::EntityId;
use bedrock_addon_core::versioning::{VersionChain, parse_as_written};
use bedrock_addon_family_entity_server::{Entity, history};
use bedrock_addon_json::JsonSlice;

use crate::common::{COW, cx, doc, json, parse, reparse, stable};

const MINIMAL: &str = r#"{ "description": { "identifier": "demo:x" }, "components": {} }"#;

#[test]
fn every_struct_of_the_chain_round_trips_its_own_version() {
    for version in <history::EntityHistory as VersionChain<Entity>>::VERSIONS {
        let text = doc(&version.to_string(), MINIMAL);
        let parsed = parse_as_written::<Entity>(JsonSlice::new(&text), &cx());
        let any = parsed
            .value
            .unwrap_or_else(|| panic!("{version}: {:?}", parsed.diagnostics));
        assert_eq!(any.parsed_version(), *version);
        let written = any.to_json().unwrap();
        let again = parse_as_written::<Entity>(JsonSlice::new(&written), &cx());
        assert_eq!(again.value.as_ref(), Some(&any), "{version}: {written}");
    }
}

#[test]
fn a_1_26_50_entity_reads_back_equal_after_a_write() {
    let (entity, _) = stable(&doc("1.26.50", COW), &cx());
    assert_eq!(reparse(&entity), entity);
}

/// An empty member keeps the author's presence, and an absent one is not
/// written: `components`, `component_groups`, `events` and `scripts.animate`.
#[test]
fn empty_members_keep_the_authors_presence() {
    let payload_of = |text: &str| -> bedrock_addon_json::Value {
        let entity = crate::common::stable(text, &crate::common::cx()).0;
        let written = json(&entity.to_json().unwrap());
        written
            .as_object()
            .and_then(|d| d.get("minecraft:entity"))
            .cloned()
            .unwrap()
    };
    // (A member `scripts` does not read is an unknown member, refused from 1.21.89.)
    let bare = r#"{"format_version": "1.26.50", "minecraft:entity": {"description": {"identifier": "x:a", "scripts": {}}}}"#;
    assert_eq!(
        payload_of(bare),
        json(r#"{"description": {"identifier": "x:a", "scripts": {}}}"#)
    );
    let empty = r#"{"format_version": "1.26.50", "minecraft:entity": {"description": {"identifier": "x:a", "scripts": {"animate": []}}, "components": {}, "component_groups": {}, "events": {}}}"#;
    assert_eq!(
        payload_of(empty),
        json(
            r#"{"description": {"identifier": "x:a", "scripts": {"animate": []}}, "components": {}, "component_groups": {}, "events": {}}"#
        )
    );
    // A value built in code writes its `components`.
    let built = bedrock_addon_family_entity_server::Entity::new(
        bedrock_addon_core::id::EntityId::parse("x:a"),
    );
    assert!(built.to_json().unwrap().contains("\"components\""));
}

/// Vanilla's `is_experimental` is kept as written, whatever it holds (vanilla reads nothing
/// from it), and the document writes it back: a number where vanilla writes a bool too, and
/// through the upgrade of an older file. It lives in the document's unknown members, so the
/// document writes it and the bare value does not.
#[test]
fn is_experimental_holding_a_number_is_written_back_as_read() {
    let payload = r#"{ "description": { "identifier": "demo:x", "is_experimental": 7 },
        "components": {} }"#;
    for version in ["1.26.30", "1.26.60"] {
        let document = parse(&doc(version, payload)).unwrap();
        let written = json(&document.to_json().unwrap());
        let held = written
            .as_object()
            .and_then(|root| root.get("minecraft:entity"))
            .and_then(bedrock_addon_json::Value::as_object)
            .and_then(|payload| payload.get("description"))
            .and_then(bedrock_addon_json::Value::as_object)
            .and_then(|description| description.get("is_experimental"))
            .cloned();
        assert_eq!(held, Some(json("7")), "{version}: {written:?}");
    }
}

#[test]
fn a_new_entity_writes_the_newest_format_version_first() {
    let text = Entity::new(EntityId::parse("demo:wolf")).to_json().unwrap();
    assert!(
        text.starts_with("{\n  \"format_version\": \"1.26.70\""),
        "{text}"
    );
}

#[test]
fn a_new_entity_reads_back_equal_after_a_write() {
    let entity = Entity::new(EntityId::parse("demo:wolf"));
    assert_eq!(reparse(&entity), entity);
}

/// Only a `"beta"` document reads `clear_behaviors_on_component_changes`, and any other refuses
/// the entity for it: a stable entity built with the member is written without it.
#[test]
fn a_stable_entity_is_written_without_clear_behaviors_on_component_changes() {
    let mut entity = Entity::new(EntityId::parse("demo:wolf"));
    entity.description.clear_behaviors_on_component_changes = Some(false);
    let text = entity.to_json().unwrap();
    assert!(
        !text.contains("clear_behaviors_on_component_changes"),
        "{text}"
    );
    assert_eq!(
        reparse(&entity)
            .description
            .clear_behaviors_on_component_changes,
        None
    );
}
