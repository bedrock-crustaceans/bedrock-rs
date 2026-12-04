//! Material reduction recipes.

use crate::common::*;
use bedrock_addon_family_recipe::Recipe;

/// A copy of retail 1.26.45 `chemistry_1.26.40/recipes/reducer_sulfur.json`.
#[test]
fn a_material_reduction_at_1_26_0_reads_its_tags_as_a_string() {
    let document = loaded("material_reduction_1_26_0.json", &cx_base_game());
    silent(document.diagnostics());
    assert_eq!(document.tags(), ["material_reducer"]);
}

#[test]
fn a_material_reduction_at_1_26_0_reads_its_outputs() {
    let document = loaded("material_reduction_1_26_0.json", &cx_base_game());
    let Recipe::MaterialReduction(recipe) = document.value() else {
        panic!()
    };
    assert_eq!(recipe.output.as_ref().unwrap().as_slice().len(), 2);
}

/// A copy of retail 1.26.45 `chemistry/recipes/reducer_quartz_gem.json`, `//` comment included.
#[test]
fn a_material_reduction_with_line_comments_loads() {
    let document = loaded("material_reduction_line_comments.json", &cx_base_game());
    silent(document.diagnostics());
    assert_eq!(document.identifier().as_str(), "minecraft:quartz");
}

/// A material reduction whose `output` is an item text, which is not a list of outputs.
fn with_an_output_that_is_no_list() -> bedrock_addon_core::document::Document<Recipe> {
    load_text(
        &payload(
            "material_reduction",
            r#""tags": "material_reducer", "input": "minecraft:stone", "output": "minecraft:element_1""#,
        ),
        &cx(),
    )
    .unwrap()
}

#[test]
fn an_output_of_another_type_gives_no_outputs() {
    let document = with_an_output_that_is_no_list();
    let Recipe::MaterialReduction(recipe) = document.value() else {
        panic!()
    };
    assert!(recipe.output.is_none());
}

#[test]
fn an_output_of_another_type_is_kept_for_write_back_without_a_finding() {
    let document = with_an_output_that_is_no_list();
    assert!(
        kept(
            &document,
            &["minecraft:recipe_material_reduction"],
            "output"
        )
        .is_some()
    );
    clean(document.diagnostics());
}
