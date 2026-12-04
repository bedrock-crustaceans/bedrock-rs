//! Smithing recipes.

use crate::common::*;
use bedrock_addon_family_recipe::Recipe;

#[test]
fn a_smithing_transform_addition_with_a_modded_item_loads() {
    let document = loaded("smithing_transform_tagged_addition.json", &cx());
    clean(document.diagnostics());
    let Recipe::SmithingTransform(recipe) = document.value() else {
        panic!()
    };
    assert_eq!(
        recipe.addition.item_name().unwrap().id(),
        "demo:mythril_ingot"
    );
}

#[test]
fn a_smithing_transform_reads_its_template() {
    let document = loaded("smithing_transform_tagged_addition.json", &cx());
    let Recipe::SmithingTransform(recipe) = document.value() else {
        panic!()
    };
    assert!(recipe.template.is_some());
}
