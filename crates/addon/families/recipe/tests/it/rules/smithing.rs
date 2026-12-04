//! The findings of smithing recipes.

use crate::common::*;
use bedrock_addon_core::diagnostic::Severity;

#[test]
fn a_smithing_transform_with_a_tag_other_than_smithing_table_names_the_tag() {
    let rejected = rejected("smithing_transform_bad_tag.json", &cx());
    let finding = one(&rejected.diagnostics, TRANSFORM_TAG, Severity::Error);
    assert_eq!(args(finding), ["demo:bad_tag", "smithing_table"]);
}

#[test]
fn a_smithing_transform_with_two_tags_is_refused() {
    let rejected = rejected("smithing_transform_two_tags.json", &cx());
    one(&rejected.diagnostics, TRANSFORM_TAG, Severity::Error);
}

#[test]
fn each_smithing_transform_part_that_is_no_item_has_its_own_message() {
    for (part, text) in [
        (
            "template",
            "Smithing Transform Recipe: {} has an invalid template item.",
        ),
        (
            "base",
            "Smithing Transform Recipe: {} has an invalid base item.",
        ),
        (
            "addition",
            "Smithing Transform Recipe: {} has an invalid addition item.",
        ),
        (
            "result",
            "Smithing Transform Recipe: {} has an invalid result item.",
        ),
    ] {
        let members = TRANSFORM.replace(
            &format!(r#""{part}": "#),
            &format!(r#""{part}": {{"tag": "x"}}, "{part}_was": "#),
        );
        let diagnostics = rejects(&payload("smithing_transform", &members), &cx());
        one(&diagnostics, text, Severity::Error);
    }
}

#[test]
fn a_smithing_transform_result_with_a_count_is_an_invalid_result_item() {
    let members = TRANSFORM.replace(
        r#""result": "minecraft:netherite_axe""#,
        r#""result": {"item": "minecraft:netherite_axe", "count": 3}"#,
    );
    let diagnostics = rejects(&payload("smithing_transform", &members), &cx());
    one(
        &diagnostics,
        "Smithing Transform Recipe: {} has an invalid result item.",
        Severity::Error,
    );
}

#[test]
fn a_smithing_trim_with_a_tag_other_than_smithing_table_names_the_recipe_and_the_tag() {
    let text = payload(
        "smithing_trim",
        r#""tags": ["crafting_table"], "template": {"tag": "minecraft:trim_templates"}, "base": {"tag": "minecraft:trimmable_armors"}, "addition": {"tag": "minecraft:trim_materials"}"#,
    );
    let diagnostics = rejects(&text, &cx());
    let finding = one(
        &diagnostics,
        "Smithing Trim Recipe: {} has an invalid tag. They only supported one is {}.",
        Severity::Error,
    );
    assert_eq!(args(finding), ["demo:r", "smithing_table"]);
}
