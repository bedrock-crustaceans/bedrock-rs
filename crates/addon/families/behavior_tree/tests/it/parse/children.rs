//! A composite's `children` and a decorator's `child`.

use bedrock_addon_core::diagnostic::{Severity, codes};
use bedrock_addon_family_behavior_tree::Node;

use super::super::common::*;

const COMPOSITES: [&str; 2] = ["minecraft:sequence", "minecraft:selector"];
const DECORATORS: [&str; 3] = [
    "minecraft:inverter",
    "minecraft:repeat_until_failure",
    "minecraft:repeat_until_success",
];

/// The child of the decorator `kind` with the body `body`, and its findings as
/// `code severity path`.
fn child_of(kind: &str, body: &str) -> (Option<Box<Node>>, Vec<String>) {
    let (node, findings) = root_of(&format!(r#"{{"{kind}": {body}}}"#));
    let (Node::Inverter { child, .. }
    | Node::RepeatUntilFailure { child, .. }
    | Node::RepeatUntilSuccess { child, .. }) = &node
    else {
        panic!()
    };
    let found: Vec<String> = findings
        .iter()
        .map(|d| format!("{} {} {}", d.code.id(), d.severity, d.location.json_path))
        .collect();
    (child.clone(), found)
}

#[test]
fn children_absent_null_or_no_array_is_none_with_an_information() {
    for kind in COMPOSITES {
        for body in ["{}", r#"{"children": null}"#, r#"{"children": "x"}"#, "7"] {
            let (node, findings) = &root_of(&format!(r#"{{"{kind}": {body}}}"#));
            let (Node::Sequence { children, .. } | Node::Selector { children, .. }) = node else {
                panic!()
            };
            assert_eq!(*children, None, "{kind} {body}");
            one(
                findings,
                "core/invalid_type",
                Severity::Info,
                &format!("{ROOT}/{kind}/children"),
            );
            // A body that is no object is told as well (ours), at the body.
            if body == "7" {
                one(
                    findings,
                    "core/invalid_type",
                    Severity::Info,
                    &format!("{ROOT}/{kind}"),
                );
            }
            assert_eq!(findings.len(), 1 + usize::from(body == "7"));
        }
    }
}

#[test]
fn children_that_is_an_object_is_none_with_an_information() {
    let (Node::Sequence { children, .. }, findings) =
        &fixture_root("bad_children", "object_children.json")
    else {
        panic!()
    };
    assert_eq!(*children, None);
    let finding = one(
        findings,
        "core/invalid_type",
        Severity::Info,
        &format!("{ROOT}/minecraft:sequence/children"),
    );
    assert!(finding.is(&codes::INVALID_TYPE));
    assert_eq!(findings.len(), 1);
}

#[test]
fn an_empty_children_array_is_read_without_a_finding() {
    for kind in COMPOSITES {
        let (node, findings) = &root_of(&format!(r#"{{"{kind}": {{"children": []}}}}"#));
        let (Node::Sequence { children, .. } | Node::Selector { children, .. }) = node else {
            panic!()
        };
        assert_eq!(*children, Some(Vec::new()), "{kind}");
        silent(findings);
    }
}

#[test]
fn an_element_of_children_is_a_one_member_object() {
    let (Node::Sequence { children, .. }, findings) = &root_of(
        r#"{"minecraft:sequence": {"children": [{}, null, "minecraft:wait", [], {"minecraft:wait": {}}]}}"#,
    ) else {
        panic!()
    };
    assert_eq!(children.as_ref().unwrap().len(), 1);
    assert_eq!(kinds(findings), ["core/invalid_node"; 4]);
    let paths: Vec<String> = findings
        .iter()
        .map(|d| d.location.json_path.to_string())
        .collect();
    let at = |index: usize| format!("{ROOT}/minecraft:sequence/children/{index}");
    assert_eq!(paths, [at(0), at(1), at(2), at(3)]);
    assert!(findings.iter().all(|d| d.severity == Severity::Info));
}

/// A number and an object of two members are no nodes: each is dropped with an information,
/// and the node after them is read.
#[test]
fn children_that_are_no_nodes_are_dropped_with_an_information() {
    let (Node::Selector { children, .. }, findings) =
        &fixture_root("bad_children", "mixed_children.json")
    else {
        panic!()
    };
    let Some([Node::Attack { ticks, .. }]) = children.as_deref() else {
        panic!("{children:?}")
    };
    assert_eq!(ticks, &param(0, "target_num_of_ticks"));
    for index in [0, 1] {
        one(
            findings,
            "core/invalid_node",
            Severity::Info,
            &format!("{ROOT}/minecraft:selector/children/{index}"),
        );
    }
    assert_eq!(findings.len(), 2);
}

/// Vanilla's level-3 text, and the tree loads without the child, the order of the others
/// kept: a kept error.
#[test]
fn an_unknown_child_is_dropped_and_the_rest_loads() {
    let (Node::Sequence { children, .. }, findings) = &fixture_root("unknown_child", "dance.json")
    else {
        panic!()
    };
    let Some([Node::Wait { seconds, .. }, Node::WaitTicks { ticks, .. }]) = children.as_deref()
    else {
        panic!("{children:?}")
    };
    assert_eq!((seconds, ticks), (&param(1, ""), &param(3, "")));
    let finding = one(
        findings,
        "core/unknown_node",
        Severity::Error,
        &format!("{ROOT}/minecraft:sequence/children/1/minecraft:dance"),
    );
    assert!(finding.kept);
    assert_eq!(finding.code.to_string(), "Unknown behavior minecraft:dance");
    assert_eq!(findings.len(), 1);
}

#[test]
fn a_child_that_is_no_one_member_object_is_none_with_an_information() {
    for kind in DECORATORS {
        let invalid = vec![format!("core/invalid_node info {ROOT}/{kind}/child")];
        for body in [
            "{}",
            r#"{"child": null}"#,
            r#"{"child": []}"#,
            r#"{"child": {}}"#,
            r#"{"child": {"minecraft:wait": {}, "minecraft:attack": {}}}"#,
        ] {
            assert_eq!(
                child_of(kind, body),
                (None, invalid.clone()),
                "{kind} {body}"
            );
        }
    }
}

/// An unknown child is vanilla's own message, once, and the tree still loads: a kept error.
#[test]
fn an_unknown_child_of_a_decorator_is_none_with_a_kept_error() {
    for kind in DECORATORS {
        let (_, findings) = root_of(&format!(
            r#"{{"{kind}": {{"child": {{"minecraft:dance": {{}}}}}}}}"#
        ));
        let finding = one(
            &findings,
            "core/unknown_node",
            Severity::Error,
            &format!("{ROOT}/{kind}/child/minecraft:dance"),
        );
        assert!(finding.kept, "{kind}");
        assert_eq!(
            child_of(kind, r#"{"child": {"minecraft:dance": {}}}"#),
            (
                None,
                vec![format!(
                    "core/unknown_node error {ROOT}/{kind}/child/minecraft:dance"
                )]
            ),
            "{kind}"
        );
    }
}

#[test]
fn a_child_of_a_known_type_is_read() {
    for kind in DECORATORS {
        let (child, found) = child_of(kind, r#"{"child": {"minecraft:consume_item": {}}}"#);
        assert!(
            matches!(child.as_deref(), Some(Node::ConsumeItem { .. })),
            "{kind}"
        );
        assert!(found.is_empty(), "{kind}");
    }
}
