//! Furnace recipes.

use crate::common::*;
use bedrock_addon_family_recipe::Recipe;

#[test]
fn a_furnace_input_without_count_has_stack_size_one() {
    let document = loaded("furnace_input_no_count.json", &cx());
    clean(document.diagnostics());
    let Recipe::Furnace(recipe) = document.value() else {
        panic!()
    };
    assert_eq!(recipe.input.count(), 1);
}

#[test]
fn two_furnace_tags_are_one_recipe_object_per_tag() {
    let document = loaded("furnace_two_tags.json", &cx());
    clean(document.diagnostics());
    assert_eq!(document.tags(), ["furnace", "smoker"]);
}
