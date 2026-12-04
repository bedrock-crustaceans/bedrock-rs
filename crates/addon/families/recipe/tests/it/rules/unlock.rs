//! The findings of the `unlock` member: a malformed context, an empty list, an object without a
//! context and an ingredient that is not one.

use crate::common::*;
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Document;
use bedrock_addon_family_recipe::{Recipe, UnlockContext};

#[test]
fn an_unknown_unlock_context_is_a_kept_error_naming_the_recipe() {
    let document = loaded("shaped_1_20_10_unlock_bad_context.json", &cx());
    let finding = one_kept(document.diagnostics(), MALFORMED_CONTEXT);
    assert_eq!(args(finding), ["demo:bad_context"]);
}

#[test]
fn an_unknown_unlock_context_reads_as_context_none_without_ingredients() {
    let document = loaded("shaped_1_20_10_unlock_bad_context.json", &cx());
    let requirement = document.unlock_requirement(false).unwrap();
    assert_eq!(requirement.context, UnlockContext::None);
    assert!(requirement.ingredients.is_empty());
}

#[test]
fn an_empty_unlock_list_is_a_kept_error() {
    let document = loaded("shaped_1_20_10_unlock_empty_array.json", &cx());
    one_kept(document.diagnostics(), EMPTY_UNLOCK_ARRAY);
}

#[test]
fn an_empty_unlock_list_reads_as_context_none_without_ingredients() {
    let document = loaded("shaped_1_20_10_unlock_empty_array.json", &cx());
    let requirement = document.unlock_requirement(false).unwrap();
    assert_eq!(requirement.context, UnlockContext::None);
    assert!(requirement.ingredients.is_empty());
}

#[test]
fn an_unlock_object_without_context_is_a_kept_error_before_1_20() {
    let document = loaded("shaped_1_16_unlock_object_no_context.json", &cx());
    one_kept(document.diagnostics(), NO_LIST_OR_CONTEXT);
}

#[test]
fn an_unlock_object_without_context_needs_no_unlock_data_before_1_20() {
    let document = loaded("shaped_1_16_unlock_object_no_context.json", &cx());
    assert!(with_text(document.diagnostics(), UNLOCK_REQUIRED).is_empty());
}

#[test]
fn an_unlock_object_without_context_is_a_kept_error_at_1_20_10() {
    let rejected = rejected("shaped_1_20_10_unlock_object_no_context.json", &cx());
    one_kept(&rejected.diagnostics, NO_LIST_OR_CONTEXT);
}

#[test]
fn an_unlock_object_without_context_counts_as_absent_at_1_20_10() {
    let rejected = rejected("shaped_1_20_10_unlock_object_no_context.json", &cx());
    one(&rejected.diagnostics, UNLOCK_REQUIRED, Severity::Error);
}

#[test]
fn the_missing_context_is_reported_before_the_missing_unlock() {
    let rejected = rejected("shaped_1_20_10_unlock_object_no_context.json", &cx());
    let order: Vec<_> = rejected
        .diagnostics
        .iter()
        .filter_map(template)
        .filter(|t| *t == NO_LIST_OR_CONTEXT || *t == UNLOCK_REQUIRED)
        .collect();
    assert_eq!(order, [NO_LIST_OR_CONTEXT, UNLOCK_REQUIRED]);
}

/// A shaped recipe whose `unlock` holds one ingredient that is no ingredient.
fn with_an_invalid_unlock_ingredient() -> Document<Recipe> {
    let text = shaped_with(&format!(
        r#"{PATTERN_KEY_RESULT}, "unlock": [{{"count": 1}}]"#
    ));
    load_text(&text, &cx()).unwrap()
}

#[test]
fn an_invalid_unlock_ingredient_is_a_kept_error_naming_the_recipe() {
    let document = with_an_invalid_unlock_ingredient();
    let finding = one_kept(
        document.diagnostics(),
        "Recipe: {} has an invalid unlock ingredient",
    );
    assert_eq!(args(finding), ["demo:r"]);
}

/// The ingredient's own message is the same level-3 line of `_loadIngredientFromJson`, so it
/// is a kept error too.
#[test]
fn an_invalid_unlock_ingredient_also_raises_the_ingredients_own_kept_error() {
    let document = with_an_invalid_unlock_ingredient();
    one_kept(
        document.diagnostics(),
        "Recipe ingredient is invalid: Must contain either a valid item name or item tag",
    );
}

#[test]
fn a_recipe_with_an_invalid_unlock_ingredient_loads_with_context_none() {
    let document = with_an_invalid_unlock_ingredient();
    assert!(!document.diagnostics().has_errors());
    let requirement = document.unlock_requirement(false).unwrap();
    assert_eq!(requirement.context, UnlockContext::None);
    assert!(requirement.ingredients.is_empty());
}
