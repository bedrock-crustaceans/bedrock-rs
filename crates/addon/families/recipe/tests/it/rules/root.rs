//! The findings about a recipe file as a whole: its syntax, its root, its payload key and its identifier.

use crate::common::*;
use bedrock_addon_core::diagnostic::Severity;

#[test]
fn a_file_without_a_payload_key_is_skipped_for_having_no_identifier() {
    let rejected = rejected("no_payload_key.json", &cx());
    let finding = one(
        &rejected.diagnostics,
        "JSON: {} has no identifier",
        Severity::Error,
    );
    assert!(matches!(finding.code.id(), "recipe/no_identifier"));
    assert_eq!(args(finding), ["recipes/no_payload_key.json"]);
}

#[test]
fn a_root_that_is_not_an_object_is_skipped_with_the_games_error() {
    let diagnostics = rejects(b"[1, 2]", &cx());
    let finding = one(
        &diagnostics,
        "JSON: {} root value is not a object",
        Severity::Error,
    );
    assert!(matches!(finding.code.id(), "recipe/root_not_object"));
}

#[test]
fn a_syntax_error_is_skipped_with_the_games_error() {
    let diagnostics = rejects(b"{\"format_version\": ", &cx());
    let finding = one(
        &diagnostics,
        "JSON: {} has an error: \n {}",
        Severity::Error,
    );
    assert!(matches!(finding.code.id(), "recipe/json_error"));
}

#[test]
fn a_missing_empty_or_mistyped_identifier_is_skipped_for_having_no_identifier() {
    for description in [
        r#""description": {}"#,
        r#""description": {"identifier": ""}"#,
        r#""description": {"identifier": 7}"#,
    ] {
        let text = format!(
            r#"{{"format_version": "1.12", "minecraft:recipe_shaped": {{{description}, "tags": ["crafting_table"], {PATTERN_KEY_RESULT}}}}}"#
        );
        let diagnostics = rejects(text.as_bytes(), &cx());
        let finding = one(&diagnostics, "JSON: {} has no identifier", Severity::Error);
        assert!(matches!(finding.code.id(), "recipe/no_identifier"));
    }
}

/// The game's `_isRecipeValidToAdd` compares every recipe with the ones already registered,
/// hard-coded recipes included, by their item instances. This crate does not run that check,
/// because neither the registry nor the hard-coded recipes are known at load.
#[test]
fn two_recipes_with_the_same_ingredients_and_different_results_both_load() {
    let first = shaped_with(PATTERN_KEY_RESULT);
    let second = String::from_utf8(shaped_with(
        r##""pattern": ["#"], "key": {"#": "minecraft:stick"}, "result": "minecraft:coal""##,
    ))
    .unwrap()
    .replace("demo:r", "demo:s");
    for text in [first, second.into_bytes()] {
        let document = load_text(&text, &cx()).unwrap();
        clean(document.diagnostics());
    }
}
