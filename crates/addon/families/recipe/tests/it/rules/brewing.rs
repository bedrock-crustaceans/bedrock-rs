//! The findings of brewing recipes.

use crate::common::*;
use bedrock_addon_core::diagnostic::Severity;

#[test]
fn a_reagent_that_is_a_tag_raises_the_ingredients_own_error() {
    let rejected = rejected("brewing_container_reagent_tag.json", &cx());
    one(
        &rejected.diagnostics,
        "Recipe ingredient is invalid: Must contain a valid item name",
        Severity::Error,
    );
}

#[test]
fn a_reagent_that_is_a_tag_makes_the_container_recipe_invalid_at_the_reagent() {
    let rejected = rejected("brewing_container_reagent_tag.json", &cx());
    let site = one(
        &rejected.diagnostics,
        "Brewing Container Recipe: {} has an invalid reagent item",
        Severity::Error,
    );
    assert_eq!(args(site), ["demo:reagent_tag"]);
}

/// A brewing container recipe with `members` after its tags.
fn container_rejects(members: &str) -> bedrock_addon_core::diagnostic::Diagnostics {
    rejects(
        &payload(
            "brewing_container",
            &format!(r#""tags": ["brewing_stand"], {members}"#),
        ),
        &cx(),
    )
}

#[test]
fn an_input_that_is_a_tag_is_an_invalid_input_item() {
    let diagnostics = container_rejects(
        r#""input": {"tag": 1}, "reagent": "minecraft:gunpowder", "output": "minecraft:splash_potion""#,
    );
    one(
        &diagnostics,
        "Brewing Container Recipe: {} has an invalid input item",
        Severity::Error,
    );
}

#[test]
fn an_output_that_is_a_tag_is_an_invalid_output_item() {
    let diagnostics = container_rejects(
        r#""input": "minecraft:potion", "reagent": "minecraft:gunpowder", "output": {"tag": "x"}"#,
    );
    one(
        &diagnostics,
        "Brewing Container Recipe: {} has an invalid output item",
        Severity::Error,
    );
}

#[test]
fn a_count_on_the_input_of_a_modern_pack_is_an_invalid_input_item() {
    let diagnostics = container_rejects(
        r#""input": {"item": "minecraft:potion", "count": 2}, "reagent": "minecraft:gunpowder", "output": "minecraft:splash_potion""#,
    );
    one(
        &diagnostics,
        "Brewing Container Recipe: {} has an invalid input item",
        Severity::Error,
    );
}

#[test]
fn a_brewing_mix_part_that_is_no_item_logs_only_the_ingredients_message() {
    let diagnostics = rejects(
        &payload(
            "brewing_mix",
            r#""tags": ["brewing_stand"], "input": "minecraft:potion_type:awkward", "reagent": {"tag": "x"}, "output": "minecraft:potion_type:swiftness""#,
        ),
        &cx(),
    );
    one(
        &diagnostics,
        "Recipe ingredient is invalid: Must contain a valid item name",
        Severity::Error,
    );
    assert_eq!(
        diagnostics.at_least(Severity::Error).count(),
        1,
        "{diagnostics:#?}"
    );
}
