//! The text of a tree file: its encoding, comments, what is no JSON, and the nesting limit.

use std::fmt::Write as _;
use std::time::{Duration, Instant};

use bedrock_addon_core::diagnostic::{Phase, Severity, codes};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_behavior_tree::codes as bt_codes;
use bedrock_addon_family_behavior_tree::{BehaviorTree, Node};

use super::super::common::*;

fn parse_bytes(bytes: &[u8]) -> Result<Document<BehaviorTree>, Rejected> {
    let path = PackPath::from_static("behavior_trees/test.json");
    BehaviorTree::parse(&path, bytes, &LoadContext::detached())
}

#[test]
fn a_byte_order_mark_is_skipped_and_stays_in_the_raw_text() {
    let text = format!("\u{feff}{}", tree_text("bom", r#"{"minecraft:wait": {}}"#));
    let document = loaded(&text);
    assert_eq!(document.name, id("bom"));
    assert_eq!(document.raw, text);
    silent(document.diagnostics());
}

#[test]
fn text_that_is_not_utf8_is_malformed() {
    let mut bytes = tree_text("x", r#"{"minecraft:wait": {}}"#).into_bytes();
    bytes.push(0xff);
    let rejected = parse_bytes(&bytes).unwrap_err();
    let finding = one(&rejected.diagnostics, "core/syntax", Severity::Error, "");
    // not a text of vanilla's: its reader does not check the encoding
    assert!(finding.is(&codes::SYNTAX));
    assert_eq!(finding.vanilla(), None);
}

#[test]
fn comments_are_accepted() {
    let document = loaded(
        "// a line comment\n{ /* a block */ \"minecraft:behavior_tree\": {\"minecraft:name\": \"c\", \"minecraft:root\": {\"minecraft:wait\": {}}}}",
    );
    assert_eq!(document.name, id("c"));
    silent(document.diagnostics());
}

/// A file cut short is refused with vanilla's `parse error:\n%s`, the reader's message filled in.
#[test]
fn a_syntax_error_is_refused_with_the_game_s_parse_error_text() {
    let rejected = rejected_fixture("parse_error", "truncated.json");
    assert_eq!(
        rejected.origin.path.as_str(),
        "behavior_trees/truncated.json"
    );
    let finding = one(
        &rejected.diagnostics,
        "behavior_tree/parse_error",
        Severity::Error,
        "",
    );
    assert!(finding.is(&bt_codes::PARSE_ERROR));
    let message = finding.syntax_message().expect("the reader's message");
    assert!(!message.is_empty());
    assert_eq!(
        finding.code.args_of(&bt_codes::PARSE_ERROR),
        Some(&[message.to_owned()][..])
    );
    assert_eq!(finding.code.to_string(), format!("parse error:\n{message}"));
    assert_eq!(finding.phase, Phase::Parse);
}

/// White space is text that is not JSON: vanilla logs its parse error.
#[test]
fn white_space_alone_is_a_parse_error() {
    let rejected = rejected("  \n");
    let finding = one(
        &rejected.diagnostics,
        "behavior_tree/parse_error",
        Severity::Error,
        "",
    );
    assert!(finding.is(&bt_codes::PARSE_ERROR));
    assert_eq!(rejected.diagnostics.len(), 1);
}

/// An information only (vanilla is silent): nothing here is an error, and the file is still
/// not a tree.
#[test]
fn an_empty_file_is_refused_with_an_information() {
    let rejected = rejected_fixture("empty_file", "empty.json");
    let finding = one(
        &rejected.diagnostics,
        "core/empty_document",
        Severity::Info,
        "",
    );
    assert!(finding.is(&codes::EMPTY_DOCUMENT));
    assert!(!rejected.diagnostics.has_errors());
    assert_eq!(rejected.diagnostics.len(), 1);
}

/// `depth` inverters around a leaf whose body is `leaf_body`.
fn nested(depth: usize, leaf_body: &str) -> String {
    let mut root = String::new();
    for _ in 0..depth {
        root.push_str(r#"{"minecraft:inverter": {"child": "#);
    }
    write!(root, r#"{{"minecraft:consume_item": {leaf_body}}}"#).unwrap();
    for _ in 0..depth {
        root.push_str("}}");
    }
    tree_text("deep", &root)
}

/// The root, the payload, two levels per inverter, the leaf and its body: 2 + 2n + 2 levels,
/// 128 (the JSON depth limit) for 62 inverters.
#[test]
fn a_tree_at_the_nesting_limit_loads() {
    let at_the_limit = loaded(&nested(62, "{}"));
    let mut node = &at_the_limit.root;
    let mut inverters = 0;
    while let Node::Inverter { child, .. } = node {
        node = child.as_deref().expect("every inverter has its child");
        inverters += 1;
    }
    assert_eq!(inverters, 62);
}

/// One level more than the limit (the leaf's body an array: 2 + 2n + 1 for n = 63) is refused
/// before it is parsed, as malformed text.
#[test]
fn a_tree_one_level_past_the_nesting_limit_is_malformed() {
    let just_over = nested(63, "5").replace(": 5}", ": []}");
    let rejected = rejected(&just_over);
    let finding = one(&rejected.diagnostics, "core/syntax", Severity::Error, "");
    assert!(finding.is(&codes::SYNTAX));
    assert_eq!(finding.vanilla(), None);
    assert_eq!(rejected.diagnostics.len(), 1);
}

/// However deep a tree is nested, it is refused quickly: only brackets are counted, nothing
/// recurses.
#[test]
fn a_tree_far_past_the_nesting_limit_is_refused_quickly() {
    let started = Instant::now();
    let huge = nested(200_000, "{}");
    let rejected = rejected(&huge);
    one(&rejected.diagnostics, "core/syntax", Severity::Error, "");
    let unbalanced = "{".repeat(1_000_000);
    let rejected = super::super::common::rejected(&unbalanced);
    one(&rejected.diagnostics, "core/syntax", Severity::Error, "");
    // A guard against a hang, not a cost bound: 23 ms measured in the dev profile,
    // 200 times under the bound.
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "{:?}",
        started.elapsed()
    );
}
