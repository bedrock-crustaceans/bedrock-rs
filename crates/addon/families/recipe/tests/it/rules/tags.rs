//! The findings about a recipe's `tags`.

use crate::common::*;

#[test]
fn empty_tags_are_a_kept_error() {
    let document = loaded("tags_empty.json", &cx());
    let finding = one_kept(document.diagnostics(), "No tags specified");
    assert!(matches!(finding.code.id(), "recipe/no_tags"));
}

#[test]
fn a_recipe_with_empty_tags_still_loads_and_registers_no_tag() {
    let document = loaded("tags_empty.json", &cx());
    assert!(document.tags().is_empty());
}

#[test]
fn the_smithing_table_tag_on_a_shaped_recipe_is_a_kept_error() {
    let document = loaded("smithing_table_tag_on_shaped.json", &cx());
    one_kept(
        document.diagnostics(),
        "smithing_table tag is only supported by recipes of type recipe_smithing_transform and of type recipe_smithing_trim",
    );
}

#[test]
fn the_smithing_table_tag_on_a_shaped_recipe_is_still_read() {
    let document = loaded("smithing_table_tag_on_shaped.json", &cx());
    assert_eq!(document.tags(), ["smithing_table"]);
}

#[test]
fn a_recipe_without_tags_is_a_kept_error() {
    let document = loaded("tags_missing_shaped.json", &cx());
    one_kept(document.diagnostics(), "No tags specified");
}

/// The game registers one recipe object per tag: none here.
#[test]
fn a_recipe_without_tags_registers_no_tag() {
    let document = loaded("tags_missing_shaped.json", &cx());
    assert!(document.tags().is_empty());
}
