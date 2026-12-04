//! Members the schema does not know: reported in a node's body, kept everywhere.

use bedrock_addon_core::diagnostic::{Severity, codes};
use bedrock_addon_core::document::Document;
use bedrock_addon_family_behavior_tree::{BehaviorTree, Node};
use bedrock_addon_json::{JsonPath, Value};

use super::super::common::*;

/// The path of the root node's body of type `kind`.
fn root_body(kind: &str) -> JsonPath {
    JsonPath::of_keys(["minecraft:behavior_tree", "minecraft:root", kind])
}

/// A sequence with unknown keys in its body and in its child's body.
fn sequence_with_unknown_keys() -> Document<BehaviorTree> {
    loaded(&tree_text(
        "t",
        r#"{"minecraft:sequence": {"zeta": 1, "children": [{"minecraft:use_entity": {"who": "me"}}], "alpha": [2]}}"#,
    ))
}

#[test]
fn every_unknown_key_of_a_body_is_reported_as_an_information() {
    let document = sequence_with_unknown_keys();
    let mut paths: Vec<String> = document
        .diagnostics()
        .iter()
        .map(|d| {
            assert_eq!(
                (d.code.id(), d.severity),
                ("core/unrecognized_field", Severity::Info)
            );
            d.location.json_path.to_string()
        })
        .collect();
    paths.sort();
    assert_eq!(
        paths,
        [
            format!("{ROOT}/minecraft:sequence/alpha"),
            format!("{ROOT}/minecraft:sequence/children/0/minecraft:use_entity/who"),
            format!("{ROOT}/minecraft:sequence/zeta"),
        ]
    );
}

#[test]
fn every_unknown_key_of_a_body_is_kept_in_order() {
    let document = sequence_with_unknown_keys();
    let Node::Sequence { children } = &document.root else {
        panic!()
    };
    let body = root_body("minecraft:sequence");
    assert_eq!(
        document
            .unknown()
            .members_at(&body)
            .map(|(key, _)| key)
            .collect::<Vec<_>>(),
        ["zeta", "alpha"]
    );
    let Some([Node::UseEntity {}]) = children.as_deref() else {
        panic!()
    };
    let mut inner = body.child("children");
    inner.push_index(0);
    inner.push("minecraft:use_entity");
    assert_eq!(
        document
            .unknown()
            .members_at(&inner)
            .map(|(key, _)| key)
            .collect::<Vec<_>>(),
        ["who"]
    );
}

/// The payload's and the document's other members are kept without a word.
#[test]
fn other_members_of_the_payload_and_the_document_are_kept_without_a_finding() {
    let document = loaded(
        r#"{"extra": 1, "minecraft:behavior_tree": {"minecraft:name": "t", "note": "n", "minecraft:root": {"minecraft:wait": {}}}}"#,
    );
    silent(document.diagnostics());
    let (root, payload) = (
        JsonPath::new(),
        JsonPath::of_keys(["minecraft:behavior_tree"]),
    );
    assert!(document.unknown().get(&root, "extra").is_some());
    assert!(document.unknown().get(&payload, "note").is_some());
    assert!(document.unknown().get(&payload, "minecraft:name").is_none());
    assert!(
        document
            .unknown()
            .get(&root, "minecraft:behavior_tree")
            .is_none()
    );
}

/// An unknown key beside a known one of a leaf: the known one is read, the unknown one
/// reported and kept with its value.
#[test]
fn an_unknown_body_key_is_reported_and_kept() {
    let tree = loaded_fixture("unknown_body_key", "ticks.json");
    let Node::WaitTicks { ticks } = &tree.root else {
        panic!()
    };
    assert_eq!(ticks, &param(2, ""));
    let findings = tree.diagnostics();
    let finding = one(
        findings,
        "core/unrecognized_field",
        Severity::Info,
        &format!("{ROOT}/minecraft:wait_ticks/ticks"),
    );
    assert!(finding.code.is(&codes::UNRECOGNIZED_FIELD));
    assert_eq!(findings.len(), 1);
    let body = root_body("minecraft:wait_ticks");
    assert_eq!(
        tree.unknown().get(&body, "ticks").and_then(Value::as_i64),
        Some(3)
    );
    assert_eq!(tree.unknown().members_at(&body).count(), 1);
}
