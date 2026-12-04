//! Shared helpers of the entity tests: loading a document, its findings by code, fixtures.
#![allow(dead_code)]

pub mod component;
pub mod engine;
pub mod goal;
pub mod step;
pub mod told;

use std::path::PathBuf;

use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_core::document::{ComponentRef, Content, Document};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::versioning::{LoadOutcome, Loaded, load};
use bedrock_addon_family_entity_server::Entity;
use bedrock_addon_json::{JsonSlice, Value};

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use bedrock_addon_test_support::{json, with_code};

/// The fixtures of the entity family.
pub fn fixtures() -> PathBuf {
    bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR"))
}

/// A fixture's text.
pub fn fixture(name: &str) -> String {
    let path = fixtures().join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A vanilla file copied for a test (`tests/fixtures/vanilla/<name>`, from
/// `vanilla_unpacked/behavior_packs/vanilla_<version>/entities/`).
pub fn vanilla(name: &str) -> String {
    let path = fixtures().join("vanilla").join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A load context of a pack outside any stack.
pub fn cx() -> LoadContext {
    LoadContext::detached()
}

/// Loads `text` through the whole chain.
pub fn outcome(text: &str, cx: &LoadContext) -> LoadOutcome<Entity> {
    load::<Entity>(JsonSlice::new(text), cx)
}

/// The newest struct `text` loads to, with its findings; panics when it is rejected.
pub fn stable(text: &str, cx: &LoadContext) -> (Entity, Diagnostics) {
    let outcome = outcome(text, cx);
    match outcome.value {
        Some(Loaded::Stable(entity)) => (entity, outcome.diagnostics),
        other => panic!(
            "expected a stable entity, got {other:?} with {:#?}",
            outcome.diagnostics
        ),
    }
}

/// `Content::parse` of `text`.
pub fn parse(text: &str) -> Result<Document<Entity>, bedrock_addon_core::document::Rejected> {
    Entity::parse(
        &PackPath::new("entities/test.json").unwrap(),
        text.as_bytes(),
        &cx(),
    )
}

/// The names of the codes of `diagnostics` at `severity` or above, in order.
pub fn codes(diagnostics: &Diagnostics, severity: Severity) -> Vec<&'static str> {
    diagnostics
        .iter()
        .filter(|d| d.severity >= severity)
        .map(|d| d.code.id())
        .collect()
}

/// A 1.26.50 document whose payload is `payload` (JSON text of the `minecraft:entity` object).
pub fn doc(version: &str, payload: &str) -> String {
    format!(r#"{{"format_version": "{version}", "minecraft:entity": {payload}}}"#)
}

/// Writes `entity` and reads it back.
pub fn reparse(entity: &Entity) -> Entity {
    let text = entity.to_json().expect("the entity writes");
    stable(&text, &cx()).0
}

/// `components` (a JSON object) as the newest struct reads and writes it: the shape the last
/// step (1.26.40 → 1.26.50, the typed conversion) produces, with the typed defaults written.
pub fn latest_components(components: &str) -> Value {
    let text = doc(
        "1.26.50",
        &format!(r#"{{"description": {{"identifier": "demo:x"}}, "components": {components}}}"#),
    );
    let (entity, found) = stable(&text, &cx());
    assert!(
        codes(&found, Severity::Warning).is_empty(),
        "{components}: {found:#?}"
    );
    json(&entity.to_json().expect("the entity writes"))
        .as_object()
        .and_then(|d| d.get("minecraft:entity"))
        .and_then(Value::as_object)
        .and_then(|p| p.get("components"))
        .cloned()
        .expect("components")
}

/// The payload of a cow with every member of a document: description, properties, scripts,
/// components, a group and an event.
pub const COW: &str = r#"{
  "description": {
    "identifier": "demo:cow",
    "is_spawnable": true,
    "is_summonable": true,
    "is_experimental": false,
    "spawn_category": "creature",
    "properties": {
      "demo:mood": { "type": "enum", "values": ["calm", "angry"], "default": "calm", "client_sync": true },
      "demo:size": { "type": "float", "range": [0.5, 2.0], "default": "query.had_component_group('demo:baby') ? 0.5 : 1.0" },
      "demo:count": { "type": "int", "range": [0, 9], "default": 3 }
    },
    "animations": { "look": "controller.animation.demo.look" },
    "scripts": { "animate": ["look", { "walk": "query.is_moving" }] }
  },
  "components": {
    "minecraft:health": { "value": 10, "max": 10 },
    "minecraft:type_family": { "family": ["cow", "mob"] }
  },
  "component_groups": {
    "demo:baby": { "minecraft:is_baby": {} }
  },
  "events": {
    "minecraft:entity_born": { "add": { "component_groups": ["demo:baby"] } }
  }
}"#;

/// A component snippet of the game's component definition server tests
/// (`tests/fixtures/engine/`): the snippet `name` as component `key` of `test:mob` at `version`.
pub fn engine_component(version: &str, key: &str, name: &str) -> String {
    let snippet = fixture(&format!("engine/{name}"));
    format!(
        "{{\n\t\"format_version\": \"{version}\",\n\t\"minecraft:entity\": {{\n\t\t\"description\": {{\n\t\t\t\"identifier\": \"test:mob\"\n\t\t}},\n\t\t\"components\": {{\n\t\t\t\"{key}\": {snippet}\n\t\t}}\n\t}}\n}}"
    )
}

/// The file `text` through `Content::parse`: its findings as `<severity> <code> <path>`, the
/// texts of its errors, and whether it loaded.
pub fn parse_findings(text: &str) -> (Vec<String>, Vec<String>, bool) {
    let (found, loaded) = match parse(text) {
        Ok(document) => (document.diagnostics().clone(), true),
        Err(rejected) => (rejected.diagnostics, false),
    };
    let told = found
        .iter()
        .map(|f| format!("{:?} {} {}", f.severity, f.code.id(), f.location.json_path))
        .collect();
    let texts = found
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .map(|f| f.code.to_string())
        .collect();
    (told, texts, loaded)
}

/// The production line of a refused entity, as the game's tests assert its start.
pub const FAILED_TO_LOAD: &str = "ERROR: Entity 'test:mob' failed to load from JSON: ";

/// The second `{}` of the production line starts with the failed phase's prefix, inserted
/// before the first log entry's message: one prefix for parse, one for validate.
pub const PARSE_ERRORS: &str = "parse errors occurred: ";
/// The prefix of the validate phase (see [`PARSE_ERRORS`]).
pub const VALIDATE_ERRORS: &str = "validate errors occurred: ";

/// A payload with `identifier` and the members in `rest` (JSON members, without braces).
pub fn payload_with(identifier: &str, rest: &str) -> String {
    let rest = if rest.is_empty() {
        String::new()
    } else {
        format!(", {rest}")
    };
    format!(r#"{{ "description": {{ "identifier": "{identifier}" }}, "components": {{}}{rest} }}"#)
}

/// The codes at error level of the refusal of a document of `version` with `payload`;
/// panics when the document loads.
pub fn refusing_codes(version: &str, payload: &str, cx: &LoadContext) -> Vec<&'static str> {
    let outcome = outcome(&doc(version, payload), cx);
    assert!(outcome.value.is_none(), "expected a rejection");
    codes(&outcome.diagnostics, Severity::Error)
}

/// The component keys of `entity`, in order.
pub fn component_keys(entity: &Entity) -> Vec<String> {
    entity
        .components
        .iter()
        .map(|entry| match entry {
            ComponentRef::Typed { name, .. }
            | ComponentRef::Dynamic { name, .. }
            | ComponentRef::Unknown { name, .. } => name.to_owned(),
            ComponentRef::Custom(custom) => custom.name.clone(),
            _ => String::new(),
        })
        .collect()
}

/// A document of `version` whose `components` are `components` (JSON members, without braces).
pub fn with_components(version: &str, components: &str) -> String {
    doc(
        version,
        &format!(r#"{{"description": {{"identifier": "x:a"}}, "components": {{{components}}}}}"#),
    )
}
