//! The findings of loot functions: their code, severity and path.

use crate::common::{
    F0, cx_at, findings, functions, load, load_fixture, load_in, path, summary, text, texts,
    with_functions,
};
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_loot::{FunctionKind, ItemDataKind};

#[test]
fn an_unsupported_function_name_is_an_error_with_the_game_s_text() {
    let table = load_fixture("function_namespace.json");
    let found = findings(&table);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].code.id() == "loot/unsupported_function" && found[0].code.vanilla().is_some());
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!(path(found[0]), "pools/0/entries/0/functions/3");
    assert_eq!(
        text(&found[0].code),
        "Unsupported looting function: set_counts"
    );
}

#[test]
fn trader_material_type_is_not_a_loot_function() {
    let table = load_fixture("trader_material_in_loot.json");
    assert!(functions(&table).is_empty());
    let found = findings(&table);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].code.id() == "loot/unsupported_function" && found[0].code.vanilla().is_some());
    assert_eq!(
        text(&found[0].code),
        "Unsupported looting function: trader_material_type"
    );
}

#[test]
fn set_data_without_data_or_values_is_kept_as_an_unset_range() {
    let table = load_fixture("set_data_no_key.json");
    let functions = functions(&table);
    assert_eq!(functions.len(), 1);
    let FunctionKind::SetData(data) = &functions[0].kind else {
        panic!("not set_data: {:?}", functions[0].kind);
    };
    assert_eq!(data.kind(), ItemDataKind::Unset);
    assert_eq!((data.range().min(), data.range().max()), (0.0, 0.0));
}

#[test]
fn set_data_without_data_or_values_is_a_warning_with_the_game_s_text() {
    let table = load_fixture("set_data_no_key.json");
    let found = findings(&table);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].code.id() == "loot/set_data_key" && found[0].code.vanilla().is_some());
    assert_eq!(found[0].severity, Severity::Warning);
    assert_eq!(path(found[0]), "pools/0/entries/0/functions/0");
    assert_eq!(
        text(&found[0].code),
        "Invalid json keyname for specifying the data range for set_data function. Only 'data' and 'values' are supported."
    );
}

/// A table whose one entry has a string function and a `furnace_smelt` function.
const FUNCTION_THAT_IS_A_STRING: &str = r#"{"pools": [{"rolls": 1, "entries": [{"type": "item", "name": "minecraft:stick",
            "functions": ["set_count", {"function": "furnace_smelt"}]}]}]}"#;

#[test]
fn a_function_that_is_not_an_object_is_skipped() {
    let table = load(FUNCTION_THAT_IS_A_STRING);
    assert_eq!(functions(&table).len(), 1);
}

#[test]
fn a_function_that_is_not_an_object_is_an_error_with_the_game_s_text() {
    let table = load(FUNCTION_THAT_IS_A_STRING);
    let found = findings(&table);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].code.id() == "loot/function_object" && found[0].code.vanilla().is_some());
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!(path(found[0]), "pools/0/entries/0/functions/0");
    assert_eq!(
        text(&found[0].code),
        "Error loading loot table \"functions\" as it is not a valid Json object. \"functions\" must be key: value pairs"
    );
}

#[test]
fn a_functions_conditions_are_read_before_its_name_is_looked_up() {
    let table = load(&with_functions(
        r#"{"function": "nope", "conditions": [{"condition": "nope"}]}"#,
    ));
    assert_eq!(
        summary(&table),
        [
            (
                "loot/unknown_condition",
                Severity::Info,
                format!("{F0}/conditions/0")
            ),
            ("loot/unsupported_function", Severity::Error, F0.to_owned()),
        ]
    );
}

#[test]
fn a_single_value_form_is_reported_at_the_members_own_path() {
    // `enchants`, `patterns` and `effects` take one value in place of an array: a finding
    // about that value is at the member, not at an index the document does not have.
    let table = load(&with_functions(
        r#"{"function": "specific_enchants", "enchants": 5},
           {"function": "specific_enchants", "enchants": "nope"},
           {"function": "set_banner_details", "patterns": 7},
           {"function": "set_banner_details", "patterns": {"pattern": "bo", "color": "plaid"}},
           {"function": "set_stew_effect", "effects": 3},
           {"function": "set_stew_effect", "effects": {"id": "x"}}"#,
    ));
    let at = |index: usize, rest: &str| format!("pools/0/entries/0/functions/{index}/{rest}");
    assert_eq!(
        summary(&table)
            .into_iter()
            .map(|(name, _, at)| (name, at))
            .collect::<Vec<_>>(),
        [
            ("core/invalid_type", at(0, "enchants")),
            ("core/unresolved_reference", at(1, "enchants")),
            ("loot/banner_pattern", at(2, "patterns")),
            ("loot/banner_pattern_color", at(3, "patterns/color")),
            ("core/invalid_type", at(4, "effects")),
            ("core/invalid_type", at(5, "effects/id")),
        ]
    );
}

#[test]
fn a_list_form_is_reported_at_the_index_of_the_element() {
    let at = |index: usize, rest: &str| format!("pools/0/entries/0/functions/{index}/{rest}");
    let array = load(&with_functions(
        r#"{"function": "specific_enchants", "enchants": [5]},
           {"function": "set_banner_details", "patterns": [7]},
           {"function": "set_stew_effect", "effects": [3]}"#,
    ));
    assert_eq!(
        summary(&array)
            .into_iter()
            .map(|(_, _, at)| at)
            .collect::<Vec<_>>(),
        [at(0, "enchants/0"), at(1, "patterns/0"), at(2, "effects/0")]
    );
}

#[test]
fn a_function_name_that_names_no_function_is_told_as_written() {
    let table = load(&with_functions(
        r#"{"function": "a:b:furnace_smelt"}, {"function": ":furnace_smelt"},
           {"function": "furnace_smelt:"}, {"function": "foo:set_counts"},
           {}, {"function": 7}, {"function": "Furnace_Smelt"}"#,
    ));
    let found = findings(&table);
    assert!(
        found
            .iter()
            .all(|d| d.code.id() == "loot/unsupported_function"
                && d.code.vanilla().is_some()
                && d.severity == Severity::Error)
    );
    assert_eq!(
        texts(&found),
        [
            "Unsupported looting function: furnace_smelt:",
            "Unsupported looting function: foo:set_counts",
            "Unsupported looting function: ",
            "Unsupported looting function: 7",
            "Unsupported looting function: Furnace_Smelt",
        ]
    );
}

#[test]
fn a_set_data_key_of_the_wrong_type_is_warned_as_the_wrong_type() {
    // Ours: the key is written, so vanilla's missing-key warning does not apply.
    let table = load(&with_functions(r#"{"function": "set_data", "data": "x"}"#));
    assert_eq!(
        summary(&table),
        [(
            "core/invalid_type",
            Severity::Info,
            "pools/0/entries/0/functions/0/data".to_owned()
        )]
    );
}

#[test]
fn a_random_aux_value_without_data_or_values_is_warned_like_set_data() {
    let table = load(&with_functions(r#"{"function": "random_aux_value"}"#));
    assert_eq!(
        summary(&table),
        [(
            "loot/set_data_key",
            Severity::Warning,
            "pools/0/entries/0/functions/0".to_owned()
        )]
    );
}

#[test]
fn a_dynamic_properties_that_is_no_bool_is_an_error_with_the_game_s_text() {
    let table = load_in(
        &with_functions(
            r#"{"function": "carry_over_block_entity_data", "dynamic_properties": "yes"}"#,
        ),
        &cx_at(1, 26, 50, true),
    )
    .unwrap();
    let found = findings(&table);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].code.id() == "loot/dynamic_properties" && found[0].code.vanilla().is_some());
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!(
        path(found[0]),
        "pools/0/entries/0/functions/0/dynamic_properties"
    );
    assert_eq!(
        text(&found[0].code),
        "Error loading loot table \"carry_over_block_entity_data\" dynamic_properties as it is not a bool"
    );
}

/// The game reads `dynamic_properties` first, then `entity_storage`, and tells each wrong member.
#[test]
fn the_two_carry_over_flags_are_told_in_the_order_the_game_reads_them() {
    let table = load_in(
        &with_functions(
            r#"{"function": "carry_over_block_entity_data", "entity_storage": 1, "dynamic_properties": 1}"#,
        ),
        &cx_at(1, 26, 70, true),
    )
    .unwrap();
    let found: Vec<_> = findings(&table)
        .iter()
        .map(|f| (f.code.id(), path(f)))
        .collect();
    assert_eq!(
        found,
        [
            (
                "loot/dynamic_properties",
                "pools/0/entries/0/functions/0/dynamic_properties".to_owned()
            ),
            (
                "loot/entity_storage",
                "pools/0/entries/0/functions/0/entity_storage".to_owned()
            ),
        ]
    );
}
