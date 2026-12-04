//! Reading the enchantment members of `specific_enchants` and `enchant_book_for_trading`.

use crate::common::{findings, functions, load, with_functions};
use bedrock_addon_core::shared::{IntRange, RangeForm};
use bedrock_addon_family_loot::{EnchantOption, FunctionKind, SpecificEnchant};
use bedrock_addon_json::UnknownMembers;

/// The enchantment names of `enchants` as one `specific_enchants` function keeps them.
fn kept_enchants(enchants: &str) -> Vec<SpecificEnchant> {
    let table = load(&with_functions(&format!(
        r#"{{"function": "specific_enchants", "enchants": {enchants}}}"#
    )));
    let FunctionKind::SpecificEnchants { enchants } = &functions(&table)[0].kind else {
        panic!("not specific_enchants")
    };
    enchants.clone().unwrap()
}

#[test]
fn an_enchantment_is_named_without_a_namespace() {
    let ids: Vec<String> = kept_enchants(
        r#"["sharpness", "infinity", "bow_infinity", "minecraft:sharpness", "Sharpness", ""]"#,
    )
    .into_iter()
    .map(|e| e.id)
    .collect();
    assert_eq!(ids, ["sharpness", "infinity", "bow_infinity"]);
}

#[test]
fn specific_enchants_take_a_single_name_in_place_of_a_list() {
    assert_eq!(
        kept_enchants(r#""mending""#),
        [SpecificEnchant::new("mending")]
    );
}

#[test]
fn specific_enchants_take_a_single_object_with_a_level_and_keep_its_other_members() {
    let enchants = kept_enchants(r#"{"id": "mending", "level": 2, "note": "x"}"#);
    assert_eq!(enchants.len(), 1);
    assert_eq!(enchants[0].levels(), (2, 2));
    assert!(enchants[0].extra.get("note").is_some());
}

#[test]
fn specific_enchants_in_a_list_keep_the_objects_that_have_an_id() {
    let enchants = kept_enchants(
        r#"[{"id": "mending"}, {"level": 1}, {"id": 4}, 4, {"id": "mending", "level": "high"}]"#,
    );
    assert_eq!(
        enchants,
        [
            SpecificEnchant::new("mending"),
            SpecificEnchant::new("mending")
        ]
    );
}

#[test]
fn a_specific_enchant_without_a_level_spans_level_one() {
    assert_eq!(SpecificEnchant::new("unbreaking").levels(), (1, 1));
}

#[test]
fn a_specific_enchant_with_a_range_spans_its_ends() {
    let leveled = SpecificEnchant {
        level: Some(IntRange::new(1, 3, RangeForm::Array)),
        ..SpecificEnchant::new("unbreaking")
    };
    assert_eq!(leveled.levels(), (1, 3));
}

/// The `enchantments` of an `enchant_book_for_trading` function: two options are kept, and the
/// third, fourth and fifth name no enchantment.
const BOOK_OPTIONS: &str = r#"{"function": "enchant_book_for_trading", "enchantments": [
            {"name": "infinity", "min": 2, "max": 3.0, "weight": 1},
            {"name": "bow_infinity", "min": "2", "max": 2.5},
            {"name": "minecraft:sharpness"}, {"min": 1}, 9]}"#;

/// The options the `BOOK_OPTIONS` function keeps.
fn kept_options() -> Vec<EnchantOption> {
    let table = load(&with_functions(BOOK_OPTIONS));
    let FunctionKind::EnchantBookForTrading { enchantments, .. } = &functions(&table)[0].kind
    else {
        panic!("not enchant_book_for_trading")
    };
    enchantments.clone().unwrap()
}

#[test]
fn enchant_book_options_drop_the_entries_that_name_no_enchantment() {
    assert_eq!(kept_options().len(), 2);
}

#[test]
fn enchant_book_option_levels_are_whole_numbers() {
    let options = kept_options();
    assert_eq!((options[0].min, options[0].max), (Some(2), Some(3)));
}

#[test]
fn enchant_book_option_levels_of_the_wrong_type_read_as_absent() {
    assert_eq!(
        kept_options()[1],
        EnchantOption {
            name: "bow_infinity".to_owned(),
            min: None,
            max: None,
            extra: UnknownMembers::default()
        }
    );
}

#[test]
fn enchant_book_options_keep_their_other_members() {
    assert!(kept_options()[0].extra.get("weight").is_some());
}

/// An `enchant_book_for_trading` function whose `enchantments` is `null`.
const NULL_ENCHANTMENTS: &str =
    r#"{"function": "enchant_book_for_trading", "base_cost": 4, "enchantments": null}"#;

#[test]
fn a_null_enchantments_member_reads_as_no_options_without_a_finding() {
    // Vanilla tests `enchantments` for null itself and logs nothing.
    let table = load(&with_functions(NULL_ENCHANTMENTS));
    assert!(findings(&table).is_empty(), "{:?}", findings(&table));
    assert_eq!(
        functions(&table)[0].kind,
        FunctionKind::EnchantBookForTrading {
            base_cost: Some(4),
            per_level_cost: None,
            base_random_cost: None,
            per_level_random_cost: None,
            enchantments: None,
        }
    );
}
