//! Shaped recipes: the symmetry flag, result lists, pattern symbols.

use crate::common::*;
use bedrock_addon_core::diagnostic::{Severity, codes};
use bedrock_addon_family_recipe::{Output, Recipe};

#[test]
fn a_shaped_recipe_assumes_symmetry_by_default() {
    let document = loaded("shaped_assume_symmetry_default.json", &cx());
    assert!(shaped(&document).assumes_symmetry());
}

#[test]
fn a_shaped_recipe_can_turn_symmetry_off() {
    let document = loaded("shaped_assume_symmetry_false.json", &cx());
    assert!(!shaped(&document).assumes_symmetry());
    clean(document.diagnostics());
}

#[test]
fn an_assume_symmetry_that_is_a_string_is_ignored_and_assumes_symmetry() {
    let document = loaded("shaped_assume_symmetry_string.json", &cx());
    assert!(shaped(&document).assumes_symmetry());
    clean(document.diagnostics());
}

/// The game ignores the value silently: ours is an information.
#[test]
fn an_assume_symmetry_that_is_a_string_is_an_information_at_the_member() {
    let document = loaded("shaped_assume_symmetry_string.json", &cx());
    let infos: Vec<_> = document
        .diagnostics()
        .iter()
        .filter(|d| d.code.is(&codes::INVALID_TYPE))
        .collect();
    assert_eq!(infos.len(), 1, "{:#?}", document.diagnostics());
    assert_eq!(infos[0].severity, Severity::Info);
    assert_eq!(
        infos[0].location.json_path.to_string(),
        "minecraft:recipe_shaped/assume_symmetry"
    );
}

#[test]
fn an_assume_symmetry_that_is_a_string_is_kept_for_write_back() {
    let document = loaded("shaped_assume_symmetry_string.json", &cx());
    assert!(kept(&document, &["minecraft:recipe_shaped"], "assume_symmetry").is_some());
}

#[test]
fn a_result_array_holds_several_outputs() {
    let document = loaded("shaped_result_array.json", &cx());
    clean(document.diagnostics());
    let Output::Many(items) = &shaped(&document).result else {
        panic!("{:?}", shaped(&document).result);
    };
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].count(), 4);
}

#[test]
fn a_symbol_is_the_first_byte_of_its_key() {
    let document = load_text(
        &shaped_with(r##""pattern": ["#"], "key": {"#ignored": "minecraft:stick"}, "result": "minecraft:torch""##),
        &cx(),
    )
    .unwrap();
    clean(document.diagnostics());
}

#[test]
fn null_entries_of_a_result_list_are_skipped() {
    let document = load_text(
        &shaped_with(r##""pattern": ["#"], "key": {"#": "minecraft:stick"}, "result": [null, "minecraft:torch"]"##),
        &cx(),
    )
    .unwrap();
    let Recipe::Shaped(recipe) = document.value() else {
        panic!()
    };
    assert_eq!(recipe.result.as_slice().len(), 1);
}
