//! The envelope of a tree: `minecraft:behavior_tree`, its `minecraft:name` and its
//! `minecraft:root`.

use bedrock_addon_core::diagnostic::{Severity, codes};

use super::super::common::*;

/// Vanilla skips a file without a usable name without a word; ours refuses it with one error.
#[test]
fn a_file_without_a_usable_name_is_refused() {
    for file in ["empty_name.json", "no_name.json", "number_name.json"] {
        let rejected = rejected_fixture("name_missing", file);
        let finding = one(
            &rejected.diagnostics,
            "core/missing_required_field",
            Severity::Error,
            "minecraft:behavior_tree/minecraft:name",
        );
        assert!(finding.is(&codes::MISSING_REQUIRED_FIELD), "{file}");
        assert_eq!(rejected.diagnostics.len(), 1, "{file}");
    }
}

/// A payload or a document that is not an object has no name.
#[test]
fn a_payload_or_root_that_is_not_an_object_has_no_name() {
    for file in ["array_root.json", "string_payload.json"] {
        let rejected = rejected_fixture("non_object_envelope", file);
        one(
            &rejected.diagnostics,
            "core/missing_required_field",
            Severity::Error,
            "minecraft:behavior_tree/minecraft:name",
        );
        assert_eq!(rejected.diagnostics.len(), 1, "{file}");
    }
}

/// A document that parses to `null`, a number or a string has no name.
#[test]
fn a_document_that_is_no_object_has_no_name() {
    for text in ["null", "5", "\"text\""] {
        let rejected = rejected(text);
        one(
            &rejected.diagnostics,
            "core/missing_required_field",
            Severity::Error,
            "minecraft:behavior_tree/minecraft:name",
        );
        assert_eq!(rejected.diagnostics.len(), 1, "{text}");
    }
}

#[test]
fn the_root_is_an_object_with_exactly_one_member() {
    for root in ["null", "[]", "{}", r#""minecraft:wait""#, "5"] {
        let rejected = rejected(&tree_text("r", root));
        one(
            &rejected.diagnostics,
            "core/invalid_root",
            Severity::Error,
            "minecraft:behavior_tree/minecraft:root",
        );
        assert_eq!(rejected.diagnostics.len(), 1, "{root}");
    }
    let rejected = rejected(r#"{"minecraft:behavior_tree": {"minecraft:name": "r"}}"#);
    assert_eq!(kinds(&rejected.diagnostics), ["core/invalid_root"]);
}

#[test]
fn a_root_with_two_members_is_refused() {
    let rejected = rejected_fixture("root_two_members", "two.json");
    one(
        &rejected.diagnostics,
        "core/invalid_root",
        Severity::Error,
        "minecraft:behavior_tree/minecraft:root",
    );
    assert_eq!(rejected.diagnostics.len(), 1);
}

/// The game registers a tree whose root type it does not know with a null root and never
/// sends it; we refuse the file, with the game's text (without its trailing line feed).
#[test]
fn an_unknown_root_type_is_refused_with_the_game_s_text() {
    let rejected = rejected_fixture("unknown_root", "craft.json");
    let finding = one(
        &rejected.diagnostics,
        "core/unknown_node",
        Severity::Error,
        "minecraft:behavior_tree/minecraft:root/minecraft:craft_item",
    );
    assert_eq!(
        finding.code,
        codes::UNKNOWN_NODE.with(["minecraft:craft_item"])
    );
    assert_eq!(
        finding.code.to_string(),
        "Unknown behavior minecraft:craft_item"
    );
}

/// The node types of older headers are unknown today: a root of one of them is refused.
#[test]
fn a_root_of_an_unknown_type_is_refused() {
    let rejected = rejected(&tree_text("r", r#"{"minecraft:dance": {}}"#));
    one(
        &rejected.diagnostics,
        "core/unknown_node",
        Severity::Error,
        &format!("{ROOT}/minecraft:dance"),
    );
    for kind in ["minecraft:set_variable", "minecraft:have_item", "sequence"] {
        let rejected =
            super::super::common::rejected(&tree_text("r", &format!(r#"{{"{kind}": {{}}}}"#)));
        assert_eq!(
            kinds(&rejected.diagnostics),
            ["core/unknown_node"],
            "{kind}"
        );
    }
}

/// Below the root, an unknown type is the same error, kept: the tree loads without the node.
#[test]
fn an_unknown_type_below_the_root_is_a_kept_error() {
    let (_, findings) = root_of(
        r#"{"minecraft:inverter": {"child": {"minecraft:sequence": {"children": [{"minecraft:dance": 1}]}}}}"#,
    );
    let finding = one(
        &findings,
        "core/unknown_node",
        Severity::Error,
        &format!("{ROOT}/minecraft:inverter/child/minecraft:sequence/children/0/minecraft:dance"),
    );
    assert!(finding.kept);
}
