//! `json_schema`: the JSON Schema of derived types, a golden value for each kind of type.
#![allow(dead_code, reason = "the types exist to be described, never built")]

use bedrock_addon_json::descriptor::json_schema;
use bedrock_addon_json::{Json, Value, descriptor_of, json};
use indexmap::IndexMap;

/// The `$defs` entry of the type named `name` in the schema of `T`, after the schema is checked to
/// be a draft 2020-12 one whose root refers to that entry.
fn definition<T: bedrock_addon_json::Described>(name: &str) -> Value {
    let schema = json_schema(descriptor_of::<T>());
    assert_eq!(
        schema["$schema"].as_str(),
        Some("https://json-schema.org/draft/2020-12/schema")
    );
    // A type is named by its path: the module of this file, then its name.
    let name = format!("{}::{name}", module_path!());
    let pointer = format!("#/$defs/{name}");
    assert_eq!(
        schema["$ref"].as_str(),
        Some(pointer.as_str()),
        "{schema:?}"
    );
    schema["$defs"][name.as_str()].clone()
}

#[derive(Json)]
struct Leaf {
    #[schema(default = 3, min = 0, max = 10)]
    size: i32,
}

#[derive(Json)]
#[schema(rename_all = "camelCase")]
struct Doc {
    name: String,
    #[schema(min_len = 1)]
    tag_list: Vec<String>,
    #[schema(min_len = 2, max_len = 8)]
    title: Option<String>,
    leaf: Option<Leaf>,
    by_name: IndexMap<String, Leaf>,
    #[schema(skip)]
    hidden: u8,
}

#[test]
fn a_struct_is_an_object_of_its_members_with_their_constraints() {
    let leaf = json!({"$ref": "#/$defs/it::json_schema::Leaf"});
    let schema = json_schema(descriptor_of::<Doc>());
    assert_eq!(
        schema["$defs"]["it::json_schema::Doc"],
        json!({
            "type": "object",
            "properties": {
                "name": {"type": "string"},
                "tagList": {"type": "array", "items": {"type": "string"}, "minItems": 1},
                "title": {
                    "anyOf": [{"type": "string", "minLength": 2, "maxLength": 8}, {"type": "null"}]
                },
                "leaf": {"anyOf": [leaf.clone(), {"type": "null"}]},
                "byName": {"type": "object", "additionalProperties": leaf},
            },
            "required": ["name", "tagList", "byName"],
        })
    );
    assert_eq!(
        schema["$defs"]["it::json_schema::Leaf"],
        json!({
            "type": "object",
            "properties": {
                "size": {"type": "integer", "minimum": 0, "maximum": 10, "default": 3}
            },
        })
    );
    assert_eq!(
        schema["$ref"].as_str(),
        Some("#/$defs/it::json_schema::Doc")
    );
}

#[derive(Json)]
#[schema(tag = "kind", rename_all = "snake_case")]
#[repr(u8)]
enum Shape {
    Unit,
    Circle { radius: f32 },
}

#[derive(Json)]
enum Event {
    Start,
    Stop(Leaf),
}

#[derive(Json)]
enum Color {
    Red,
    Green,
}

#[test]
fn an_enum_is_told_by_its_tagging() {
    assert_eq!(
        definition::<Shape>("Shape"),
        json!({"oneOf": [
            {"type": "object", "properties": {"kind": {"const": "unit"}}, "required": ["kind"]},
            {"allOf": [
                {"type": "object", "properties": {"kind": {"const": "circle"}}, "required": ["kind"]},
                {"type": "object", "properties": {"radius": {"type": "number"}}, "required": ["radius"]},
            ]},
        ]})
    );
    assert_eq!(
        definition::<Event>("Event"),
        json!({"oneOf": [
            {"const": "Start"},
            {
                "type": "object",
                "properties": {"Stop": {"$ref": "#/$defs/it::json_schema::Leaf"}},
                "required": ["Stop"],
                "additionalProperties": false,
            },
        ]})
    );
    assert_eq!(
        definition::<Color>("Color"),
        json!({"enum": ["Red", "Green"]})
    );
}

#[derive(Json)]
struct Tree {
    children: Vec<Tree>,
}

#[test]
fn a_type_that_holds_itself_refers_to_its_definition() {
    assert_eq!(
        definition::<Tree>("Tree"),
        json!({
            "type": "object",
            "properties": {
                "children": {"type": "array", "items": {"$ref": "#/$defs/it::json_schema::Tree"}}
            },
            "required": ["children"],
        })
    );
}

#[derive(Json)]
#[schema(transparent)]
struct Name(String);

#[derive(Json)]
struct Named {
    #[schema(min_len = 2, max_len = 8)]
    name: Name,
}

#[test]
fn length_keywords_on_a_transparent_string_are_the_strings() {
    assert_eq!(
        definition::<Named>("Named")["properties"]["name"],
        json!({"type": "string", "minLength": 2, "maxLength": 8})
    );
}

#[derive(Json)]
struct Wrap<T> {
    inner: T,
}

#[derive(Json)]
struct Holder {
    a: Wrap<Vec<u8>>,
    b: Wrap<Vec<String>>,
}

#[test]
fn two_instances_of_a_generic_struct_keep_their_own_definitions() {
    let schema = json_schema(descriptor_of::<Holder>());
    let a = schema["$defs"]["it::json_schema::Holder"]["properties"]["a"]["$ref"].clone();
    let b = schema["$defs"]["it::json_schema::Holder"]["properties"]["b"]["$ref"].clone();
    assert_ne!(a, b, "{schema:?}");
    let pointer = |reference: &Value| {
        let text = reference
            .as_str()
            .unwrap()
            .strip_prefix("#/$defs/")
            .unwrap()
            .to_owned();
        schema["$defs"][text.as_str()].clone()
    };
    assert_eq!(
        pointer(&a)["properties"]["inner"]["items"],
        json!({"type": "integer"})
    );
    assert_eq!(
        pointer(&b)["properties"]["inner"]["items"],
        json!({"type": "string"})
    );
}

#[derive(Json)]
struct Scripted {
    value: molang::json::MolangValueRepr,
}

#[test]
fn a_molang_value_may_be_the_object_form() {
    let object = json!({
        "type": "object",
        "properties": {"expression": {"type": "string"}, "version": {"type": "integer"}},
        "required": ["expression"],
    });
    assert_eq!(
        definition::<Scripted>("Scripted")["properties"]["value"],
        json!({"anyOf": [{"type": ["number", "boolean", "string"]}, object]})
    );
}
