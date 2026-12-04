//! Writing a tick list back: the Value level, its other members, and where it is placed.

use bedrock_addon_core::document::{Content, Placed};
use bedrock_addon_core::id::FunctionPath;
use bedrock_addon_family_function::{TickFunction, TickList};
use bedrock_addon_json::Value;

use crate::common::parse_tick;

#[test]
fn a_vanilla_tick_list_is_written_in_the_default_style() {
    // `functions/tick.json` of the GDK test asset pack `ArchivedPackLoadingUnbakedAssets/BP`.
    let parsed = parse_tick("{ \"values\": [\"scriptevent/tick\"] }\n");
    assert_eq!(
        parsed.to_json().unwrap(),
        "{\n  \"values\": [\n    \"scriptevent/tick\"\n  ]\n}\n"
    );
}

#[test]
fn a_tick_list_round_trips_with_its_other_members() {
    // Vanilla reads `values` only; the other members are kept, a member named `extra` too.
    let text = r#"{
        // comments are read
        "note": { "by": "someone" },
        "values": ["a", "b/c", "a"],
        "extra": [1, 2]
    }"#;
    let list = parse_tick(text);
    let names: Vec<&str> = list.values.iter().map(|e| e.function.as_str()).collect();
    assert_eq!(names, ["a", "b/c", "a"]);
    let kept: Vec<&str> = list.extra.iter().map(|(key, _)| key).collect();
    assert_eq!(kept, ["note", "extra"]);
    assert!(list.extra.get("extra").is_some_and(Value::is_array));
    // Unknown members are written after `values`.
    let written = list.to_json().unwrap();
    let expected = "{\n  \"values\": [\n    \"a\",\n    \"b/c\",\n    \"a\"\n  ],\n  \"note\": {\n    \"by\": \"someone\"\n  },\n  \"extra\": [\n    1,\n    2\n  ]\n}\n";
    assert_eq!(written, expected);
    let again = parse_tick(&written);
    assert_eq!(again, list);
    assert_eq!(again.to_json().unwrap(), written);
}

#[test]
fn an_empty_tick_list_keeps_its_empty_array() {
    let list = parse_tick("{\"values\": []}");
    assert_eq!(list, TickList::default());
    assert_eq!(list.to_json().unwrap(), "{\n  \"values\": []\n}\n");
}

#[test]
fn values_is_written_once_whatever_the_other_members_hold() {
    let mut list = TickList {
        values: vec![TickFunction::new(FunctionPath::parse("a"))],
        ..TickList::default()
    };
    list.extra
        .insert("values".to_owned(), Value::from("shadow"));
    list.extra.insert("note".to_owned(), Value::from("kept"));
    assert_eq!(
        list.to_json().unwrap(),
        "{\n  \"values\": [\n    \"a\"\n  ],\n  \"note\": \"kept\"\n}\n"
    );
}

#[test]
fn a_tick_list_is_placed_at_functions_tick_json() {
    assert_eq!(
        TickList::default().default_path().as_str(),
        "functions/tick.json"
    );
}
