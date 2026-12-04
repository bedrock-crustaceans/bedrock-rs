//! The findings of an ingredient: its item id, and the item or tag it must name.

use crate::common::*;
use bedrock_addon_core::diagnostic::Severity;

/// The game's item parser logs these at level 3 and goes on: each is a kept error.
#[test]
fn an_item_id_with_aux_above_the_range_is_a_kept_error_naming_the_id() {
    let document = loaded("ingredient_item_id_aux_300.json", &cx());
    let finding = one(
        document.diagnostics(),
        "Invalid aux value in item ID \"{}\"",
        Severity::Error,
    );
    assert!(finding.kept);
    assert!(finding.is(&bedrock_addon_family_recipe::codes::INVALID_AUX));
    assert_eq!(args(finding), ["minecraft:wool:300"]);
}

#[test]
fn an_item_id_with_aux_above_the_range_keeps_the_item_without_aux() {
    let document = loaded("ingredient_item_id_aux_300.json", &cx());
    let name = shaped(&document).key["#"].item_name().unwrap();
    assert_eq!((name.id().as_str(), name.aux), ("minecraft:wool", None));
}

#[test]
fn an_item_id_with_four_tokens_is_a_kept_error_naming_the_id() {
    let document = loaded("ingredient_item_id_four_tokens.json", &cx());
    let finding = one(
        document.diagnostics(),
        "Excessive number of tokens in item ID \"{}\"",
        Severity::Error,
    );
    assert!(finding.kept);
    assert_eq!(args(finding), ["minecraft:wool:1:2"]);
}

#[test]
fn an_item_id_with_four_tokens_uses_the_first_three() {
    let document = loaded("ingredient_item_id_four_tokens.json", &cx());
    let ingredient = &shaped(&document).key["#"];
    assert_eq!(ingredient.item_name().unwrap().id(), "minecraft:wool");
    assert_eq!(ingredient.aux(), 1);
}

#[test]
fn an_item_id_with_an_empty_namespace_is_a_kept_error_naming_the_id() {
    let document = loaded("ingredient_item_id_empty_namespace.json", &cx());
    let finding = one(
        document.diagnostics(),
        "Empty namespace in item ID \"{}\"",
        Severity::Error,
    );
    assert!(finding.kept);
    assert_eq!(args(finding), [":stick"]);
}

/// A host whose provider knows no potion: `minecraft:potion_type:awkward` is then an ordinary
/// item text to the reader, and the game's item parser logs its third token as an aux value.
struct NoPotions;

impl bedrock_addon_core::load::BuiltIns for NoPotions {
    fn contains(&self, _kind: &'static str, _id: &str) -> bool {
        false
    }
    fn potion(&self, _name: &str) -> Option<&str> {
        None
    }
}

#[test]
fn a_potion_the_provider_does_not_know_is_an_item_text_with_an_aux_finding() {
    let mut cx = cx_base_game();
    cx.set_built_ins(Some(std::sync::Arc::new(NoPotions)));
    let hosted = loaded("brewing_mix_potion_type.json", &cx);
    let findings = with_text(hosted.diagnostics(), "Invalid aux value in item ID \"{}\"");
    let texts: Vec<Vec<String>> = findings.iter().map(|finding| args(finding)).collect();
    assert_eq!(
        texts,
        [
            ["minecraft:potion_type:awkward"],
            ["minecraft:potion_type:weakness"]
        ]
    );
    assert!(findings.iter().all(|finding| finding.kept));
}

#[test]
fn a_result_without_an_item_needs_a_valid_item_name() {
    let diagnostics = rejects(
        &shaped_with(
            r##""pattern": ["#"], "key": {"#": "minecraft:stick"}, "result": {"count": 2}"##,
        ),
        &cx(),
    );
    one(
        &diagnostics,
        "Recipe ingredient is invalid: Must contain a valid item name",
        Severity::Error,
    );
}

#[test]
fn a_key_with_neither_item_nor_tag_needs_an_item_name_or_tag() {
    let diagnostics = rejects(
        &shaped_with(
            r##""pattern": ["#"], "key": {"#": {"tag": 5}}, "result": "minecraft:torch""##,
        ),
        &cx(),
    );
    one(
        &diagnostics,
        "Recipe ingredient is invalid: Must contain either a valid item name or item tag",
        Severity::Error,
    );
}

#[test]
fn a_number_as_an_ingredient_is_an_item_with_an_empty_name() {
    let diagnostics = rejects(
        &shaped_with(r##""pattern": ["#"], "key": {"#": 5}, "result": "minecraft:torch""##),
        &cx(),
    );
    one(
        &diagnostics,
        "The Item: {} is missing or invalid, can't make the recipe",
        Severity::Error,
    );
}
