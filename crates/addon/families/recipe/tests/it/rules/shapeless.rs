//! The findings of a shapeless recipe: its ingredients and its result.

use crate::common::*;
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_recipe::Recipe;

#[test]
fn a_shapeless_result_list_of_two_kinds_is_a_kept_error() {
    let document = loaded("shapeless_result_array_two.json", &cx());
    one_kept(
        document.diagnostics(),
        "unsupported multiple output types for result list in shapeless",
    );
}

#[test]
fn a_shapeless_result_list_of_two_kinds_loads_with_the_first_result() {
    let document = loaded("shapeless_result_array_two.json", &cx());
    let Recipe::Shapeless(recipe) = document.value() else {
        panic!()
    };
    let first = recipe.result_item().unwrap();
    assert_eq!(first.item_name().unwrap().id(), "minecraft:torch");
}

/// The game drops the recipe silently, so the finding carries no text of the game's.
#[test]
fn ingredients_that_are_no_list_drop_the_recipe_at_that_member() {
    let text = br#"{"format_version": "1.12", "minecraft:recipe_shapeless": {"description": {"identifier": "demo:r"}, "tags": ["crafting_table"], "ingredients": "minecraft:stick", "result": "minecraft:torch"}}"#;
    let diagnostics = rejects(text, &cx());
    let errors: Vec<_> = diagnostics.at_least(Severity::Error).collect();
    assert_eq!(errors.len(), 1, "{errors:#?}");
    assert_eq!(errors[0].code.id(), "core/invalid_type");
    assert_eq!(
        errors[0].location.json_path.to_string(),
        "minecraft:recipe_shapeless/ingredients"
    );
    assert!(template(errors[0]).is_none());
}

#[test]
fn an_ingredient_that_is_a_number_is_a_malformed_result() {
    let text = br#"{"format_version": "1.12", "minecraft:recipe_shapeless": {"description": {"identifier": "demo:r"}, "tags": ["crafting_table"], "ingredients": [5], "result": "minecraft:torch"}}"#;
    let diagnostics = rejects(text, &cx());
    one(&diagnostics, "Recipe result malformed", Severity::Error);
}
