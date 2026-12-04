//! The custom component list of 1.20.80 to 1.21.50 through the steps: each name becomes an
//! entry of 1.21.60 (`custom_component_names_to_entries`), and the list moves to our side-car
//! key `custom_components_v1` at 1.26.30 (`custom_components_list_to_side_car`).

use bedrock_addon_core::document::ComponentRef;
use bedrock_addon_json::Value;

use crate::item::common::*;

/// Each listed name gets `data: {}`. What the game gives it was not recovered; this is our
/// choice.
#[test]
fn a_listed_custom_component_name_gets_empty_data() {
    let json = item(
        "1.21.50",
        "demo:x",
        r#""minecraft:custom_components": ["demo:shake"]"#,
    );
    let document = loads(&json, &third_party());
    let list = document.deprecated.custom_components_v1.clone().unwrap();
    assert_eq!(
        list,
        bedrock_addon_json::from_str_jsonc(r#"[{"name": "demo:shake", "data": {}}]"#).unwrap()
    );
}

/// A listed custom component name that is no string: a number is the text the typed reader
/// made of it (`1.0` is `1`, `1e2` is `100`) and a `null` is the empty name, each told as an
/// information. What the game reads there was not recovered; this is our choice.
#[test]
fn a_listed_custom_component_name_that_is_no_string_reads_as_the_typed_reader_made_it() {
    let json = item(
        "1.21.50",
        "demo:x",
        r#""minecraft:custom_components": ["demo:a", 7, 1.5, 1.0, 1e2, null]"#,
    );
    let document = loads(&json, &third_party());
    let names: Vec<String> = document
        .deprecated
        .custom_components_v1
        .as_ref()
        .and_then(Value::as_array)
        .unwrap()
        .iter()
        .map(|entry| {
            let name = entry.as_object().unwrap().get("name").unwrap();
            name.as_str().unwrap().to_owned()
        })
        .collect();
    assert_eq!(names, ["demo:a", "7", "1.5", "1", "100", ""]);
    let told = document
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() == "core/invalid_type")
        .map(|f| f.location.json_path.to_string())
        .collect::<Vec<_>>();
    let at = |i: usize| format!("minecraft:item/components/minecraft:custom_components/{i}");
    assert_eq!(told, [at(1), at(2), at(3), at(4), at(5)]);
}

/// A bool or a list in the list is a type error that refuses the item.
#[test]
fn a_listed_custom_component_that_is_a_bool_or_a_list_refuses_the_item() {
    for element in ["true", "[1]"] {
        let json = item(
            "1.21.50",
            "demo:x",
            &format!(r#""minecraft:custom_components": ["demo:a", {element}]"#),
        );
        let d = rejects(&json, &third_party());
        assert!(
            error_at(
                &d,
                "core/invalid_type",
                "minecraft:item/components/minecraft:custom_components/1"
            ),
            "{element}: {d:#?}"
        );
    }
}

/// The list moves to our side-car key `custom_components_v1`, and each name becomes a keyed
/// custom component made from the list.
#[test]
fn the_custom_component_list_moves_to_custom_components_v1() {
    let document = listed_custom_component();
    assert!(!document.components.iter().any(
        |e| matches!(e, ComponentRef::Unknown { name, .. } if name == "minecraft:custom_components")
    ));
    assert_eq!(
        document.deprecated.custom_components_v1,
        Some(
            bedrock_addon_json::from_str_jsonc(r#"[{"name": "demo:shake", "data": {}}]"#).unwrap()
        )
    );
    assert!(
        document.components.iter().any(
            |e| matches!(e, ComponentRef::Custom(c) if c.name == "demo:shake" && c.from_v1_list)
        )
    );
}
