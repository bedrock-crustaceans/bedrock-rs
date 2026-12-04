//! `minecraft:subtree`: the tree it names and its data items.

use bedrock_addon_core::diagnostic::{Severity, codes};
use bedrock_addon_family_behavior_tree::Node;

use super::super::common::*;

/// The subtree id, data items and findings (`code severity path`, the path below the body) of
/// the root `{"minecraft:subtree": <body>}`.
fn subtree(body: &str) -> (String, Vec<(String, String)>, Vec<String>) {
    let (
        Node::Subtree {
            subtree_id,
            data_items,
            ..
        },
        findings,
    ) = &root_of(&format!(r#"{{"minecraft:subtree": {body}}}"#))
    else {
        panic!()
    };
    let found = findings
        .iter()
        .map(|d| {
            format!(
                "{} {} {}",
                d.code.id(),
                d.severity,
                d.location
                    .json_path
                    .to_string()
                    .trim_start_matches(&format!("{ROOT}/minecraft:subtree/"))
            )
        })
        .collect();
    (subtree_id.as_str().to_owned(), data_items.clone(), found)
}

fn pair(from: &str, to: &str) -> (String, String) {
    (from.to_owned(), to.to_owned())
}

#[test]
fn data_items_absent_null_or_empty_is_no_item() {
    let none: Vec<String> = Vec::new();
    assert_eq!(subtree("{}"), (String::new(), vec![], none.clone()));
    assert_eq!(subtree(r#"{"data_items": null}"#).2, none);
    assert_eq!(subtree(r#"{"data_items": []}"#).2, none);
}

#[test]
fn one_data_item_is_read_as_an_array_of_one() {
    assert_eq!(subtree(r#"{"data_items": "a"}"#).1, [pair("a", "a")]);
    assert_eq!(
        subtree(r#"{"data_items": {"from": "a", "to": "b"}}"#),
        (String::new(), vec![pair("a", "b")], Vec::new())
    );
}

/// One item that is no item is reported at the member; an array inside the array is no item.
#[test]
fn a_data_item_that_is_no_item_is_dropped_with_an_information() {
    for item in ["7", "true", r#"{"from": "a"}"#, r#"{"to": "b"}"#, "{}"] {
        assert_eq!(
            subtree(&format!(r#"{{"data_items": {item}}}"#)),
            (
                String::new(),
                vec![],
                vec!["core/invalid_type info data_items".to_owned()]
            ),
            "{item}"
        );
    }
    assert_eq!(
        subtree(r#"{"data_items": [["a"], "b"]}"#),
        (
            String::new(),
            vec![pair("b", "b")],
            vec!["core/invalid_type info data_items/0".to_owned()]
        )
    );
}

/// `from` and `to` are read as text: a bool is its word, a number is empty, null is empty.
#[test]
fn from_and_to_are_read_as_text() {
    assert_eq!(
        subtree(r#"{"data_items": [{"from": true, "to": 5}, {"from": null, "to": "t"}]}"#).1,
        [pair("true", ""), pair("", "t")]
    );
}

/// The fixture's subtree: its id, its two items, and an information at each of the two
/// elements that are no item.
#[test]
fn a_subtree_s_items_are_read_and_the_items_that_are_none_dropped() {
    let (
        Node::Subtree {
            subtree_id,
            data_items,
            ..
        },
        findings,
    ) = &fixture_root("subtree", "sub.json")
    else {
        panic!()
    };
    assert_eq!(*subtree_id, id("move"));
    assert_eq!(*data_items, [pair("a", "a"), pair("b", "c")]);
    for index in [2, 3] {
        let finding = one(
            findings,
            "core/invalid_type",
            Severity::Info,
            &format!("{ROOT}/minecraft:subtree/data_items/{index}"),
        );
        assert!(finding.code.is(&codes::INVALID_TYPE));
    }
    assert_eq!(findings.len(), 2);
}

#[test]
fn subtree_id_is_read_as_text() {
    assert_eq!(subtree(r#"{"subtree_id": "other"}"#).0, "other");
    assert_eq!(subtree(r#"{"subtree_id": null}"#).0, "");
    assert_eq!(subtree(r#"{"subtree_id": true}"#).0, "true");
    assert_eq!(subtree(r#"{"subtree_id": 5}"#).0, "");
}

/// There is no `subtree_id_id`: it is an unknown key.
#[test]
fn subtree_id_has_no_key_member() {
    assert_eq!(
        subtree(r#"{"subtree_id_id": "k"}"#).2,
        ["core/unrecognized_field info subtree_id_id"]
    );
}
