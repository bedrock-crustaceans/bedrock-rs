//! `json_schema` of a family's document type: the fog settings, whose descriptor the `Schema`
//! derive emits, name their members and which of them a document must have.
#![cfg(feature = "fog")]

use bedrock_addon::families::fog::{FogDistanceSetting, FogSettings};
use bedrock_addon::json::descriptor::{Described, json_schema};
use bedrock_addon::json::{Value, json};

/// The definition of the type named `name` (its last path segment) in `schema`.
fn definition<'a>(schema: &'a Value, name: &str) -> &'a Value {
    let defs = schema["$defs"]
        .as_object()
        .expect("a schema of a struct has definitions");
    defs.iter()
        .find_map(|(key, value)| key.ends_with(&format!("::{name}")).then_some(value))
        .unwrap_or_else(|| panic!("no definition of {name} in {schema:?}"))
}

#[test]
fn the_fog_settings_schema_names_the_members_a_document_may_carry() {
    let schema = json_schema(FogSettings::DESCRIPTOR);
    assert_eq!(
        schema["$schema"].as_str(),
        Some("https://json-schema.org/draft/2020-12/schema")
    );
    let settings = definition(&schema, "FogSettings");
    let members: Vec<&str> = settings["properties"]
        .as_object()
        .expect("an object of members")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(members, ["description", "distance", "volumetric"]);
    assert_eq!(settings["required"], json!(["description"]));
    let distance = &settings["properties"]["distance"]["anyOf"];
    assert_eq!(
        distance[1],
        json!({"type": "null"}),
        "a member that may be left out is nullable"
    );
    let target = distance[0]["$ref"]
        .as_str()
        .expect("a reference to the collection");
    assert!(target.ends_with("::FogDistanceCollection"), "{target}");
    assert!(
        definition(&schema, "FogDistanceCollection")["properties"]["air"].is_object(),
        "the nested definitions are made too"
    );
}

#[test]
fn a_distance_setting_holds_numbers_and_names_its_distance_types() {
    let schema = json_schema(FogDistanceSetting::DESCRIPTOR);
    let setting = definition(&schema, "FogDistanceSetting");
    assert_eq!(
        setting["properties"]["fog_start"],
        json!({"anyOf": [{"type": "number"}, {"type": "null"}]})
    );
    assert_eq!(
        setting["properties"]["extra"],
        Value::Null,
        "unknown members are no member"
    );
}
