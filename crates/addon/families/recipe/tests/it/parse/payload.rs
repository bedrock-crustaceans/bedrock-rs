//! Which payload of a recipe file is read, and the members that are not the family's.

use crate::common::*;
use bedrock_addon_core::diagnostic::{Severity, codes};
use bedrock_addon_family_recipe::Recipe;

#[test]
fn the_first_payload_key_in_the_family_order_picks_the_recipe_kind() {
    let document = loaded("payload_key_order.json", &cx());
    assert!(matches!(document.value(), Recipe::Shaped(_)));
    clean(document.diagnostics());
}

#[test]
fn a_second_payload_is_not_read_and_kept_for_write_back() {
    let document = loaded("payload_key_order.json", &cx());
    assert!(kept(&document, &[], "minecraft:recipe_shapeless").is_some());
}

#[test]
fn a_second_payload_is_an_information() {
    let document = loaded("payload_key_order.json", &cx());
    assert!(
        document
            .diagnostics()
            .iter()
            .any(|d| matches!(d.code.id(), "core/ignored_payload") && d.severity == Severity::Info)
    );
}

#[test]
fn a_payload_that_is_null_is_skipped_for_the_next_key() {
    let document = loaded("payload_key_null.json", &cx());
    assert!(matches!(document.value(), Recipe::Shapeless(_)));
    assert_eq!(document.identifier().as_str(), "demo:after_null");
    clean(document.diagnostics());
}

/// A shaped recipe with `group` and a `format_version` inside its payload.
fn with_unknown_members() -> bedrock_addon_core::document::Document<Recipe> {
    load_text(
        &shaped_with(&format!(
            r#"{PATTERN_KEY_RESULT}, "group": "wool", "format_version": "1.12""#
        )),
        &cx(),
    )
    .unwrap()
}

#[test]
fn unknown_members_are_kept_for_write_back() {
    let document = with_unknown_members();
    assert!(kept(&document, &["minecraft:recipe_shaped"], "group").is_some());
    assert!(kept(&document, &["minecraft:recipe_shaped"], "format_version").is_some());
}

#[test]
fn each_unknown_member_is_an_information() {
    let document = with_unknown_members();
    let unknown: Vec<_> = document
        .diagnostics()
        .iter()
        .filter(|d| d.code.is(&codes::UNRECOGNIZED_FIELD))
        .collect();
    assert_eq!(unknown.len(), 2, "{:#?}", document.diagnostics());
    assert!(unknown.iter().all(|d| d.severity == Severity::Info));
}
