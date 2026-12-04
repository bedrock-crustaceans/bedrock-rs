//! Ingredients: item ids, `data` and the aux value they resolve to.

use crate::common::*;
use bedrock_addon_family_recipe::Ingredient;

#[test]
fn a_result_wildcard_aux_reads_as_zero() {
    let ingredient = Ingredient::Name("minecraft:torch".to_owned());
    assert_eq!(ingredient.aux(), 32767);
    assert_eq!(ingredient.result_aux(), 0);
}

#[test]
fn an_item_id_resolves_to_the_minecraft_namespace_in_any_case() {
    let document = loaded("ingredient_item_id_case.json", &cx());
    silent(document.diagnostics());
    let key = &shaped(&document).key;
    for symbol in ["#", "$"] {
        assert_eq!(
            key[symbol].item_name().unwrap().id(),
            "minecraft:stick",
            "{symbol}"
        );
    }
}

#[test]
fn an_inline_aux_overrides_data() {
    let document = loaded("ingredient_inline_aux_overrides_data.json", &cx());
    clean(document.diagnostics());
    assert_eq!(shaped(&document).key["#"].aux(), 3);
}

#[cfg(feature = "molang")]
#[test]
fn a_float_data_is_truncated_after_evaluation_with_the_compile_check() {
    let document = loaded("ingredient_data_float.json", &cx_molang());
    clean(document.diagnostics());
    let key = &shaped(&document).key;
    assert_eq!(key["#"].aux(), 2);
    assert_eq!(key["$"].aux(), 3);
}

#[test]
fn a_float_data_number_is_truncated_without_the_compile_check() {
    let document = loaded("ingredient_data_float.json", &cx());
    assert_eq!(shaped(&document).key["#"].aux(), 2);
}

/// The files whose item or tag only the link pass can judge: the parse stage has nothing to say
/// about them.
#[test]
fn fixtures_whose_items_only_the_registry_can_judge_load_without_a_finding() {
    for (name, cx) in [
        ("shaped_key_unknown_item.json", cx()),
        ("shaped_result_no_item.json", cx()),
        ("smithing_transform_diamond_addition.json", cx_world(1, 21)),
        ("shapeless_tag_count_over_stack.json", cx()),
    ] {
        let document = loaded(name, &cx);
        clean(document.diagnostics());
    }
}
