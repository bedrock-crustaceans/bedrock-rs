//! Shapeless recipes: how their ingredients become slots.

use crate::common::*;
use bedrock_addon_family_recipe::Recipe;

#[test]
fn an_ingredient_with_count_zero_contributes_no_slot() {
    let document = loaded("shapeless_count_zero.json", &cx());
    clean(document.diagnostics());
    let Recipe::Shapeless(recipe) = document.value() else {
        panic!()
    };
    let slots: Vec<_> = recipe
        .slots()
        .map(|i| i.item_name().unwrap().id())
        .collect();
    assert_eq!(slots, ["minecraft:coal"]);
}

#[test]
fn an_ingredient_count_expands_to_that_many_slots() {
    let document = loaded("shapeless_count_expands.json", &cx());
    silent(document.diagnostics());
    let Recipe::Shapeless(recipe) = document.value() else {
        panic!()
    };
    assert_eq!(recipe.slots().count(), 3);
}

#[test]
fn a_tag_is_accepted_as_an_ingredient() {
    let document = loaded("shapeless_tag_ingredient.json", &cx());
    clean(document.diagnostics());
    let Recipe::Shapeless(recipe) = document.value() else {
        panic!()
    };
    assert_eq!(recipe.ingredients[0].tag(), Some("minecraft:planks"));
}
