//! The two version gates of the legacy parser: the trader material expansion below 1.18.20 and
//! the biomes filter below 1.20.30.

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_family_trade::{ItemList, Quantity, TradeItem, TradeTable};
use bedrock_addon_json::Value;
use bedrock_addon_test_support::json::strict as json;

use crate::common::*;

/// A one-trade table whose `wants` entry is `entry` (JSON).
fn table_with(version: Option<&str>, entry: &str) -> String {
    doc(
        version,
        &format!(
            r#"[{{"trades": [{{"wants": [{entry}], "gives": [{{"item": "minecraft:emerald"}}]}}]}}]"#
        ),
    )
}

/// The items of the first `wants` entry.
fn wanted(table: &TradeTable) -> &[TradeItem] {
    trade(table, 0, 0, 0).wants[0].items()
}

/// `{"any_of": [is_mark_variant tests of values]}`.
fn mark_variants(values: &[i32]) -> Value {
    let tests: Vec<String> = values
        .iter()
        .map(|v| {
            format!(
                r#"{{"test": "is_mark_variant", "subject": "self", "operator": "=", "value": {v}}}"#
            )
        })
        .collect();
    bedrock_addon_json::from_str_jsonc(&format!(r#"{{"any_of": [{}]}}"#, tests.join(","))).unwrap()
}

/// Whether `finding` is the information that a legacy blob is written under its deprecated
/// name (see `write.rs`): not what these tests are about.
fn announcement(finding: &Diagnostic) -> bool {
    finding.code.id() == "core/value_rewritten" && finding.severity == Severity::Info
}

/// A `wants` entry that asks for the trader's material.
const MATERIAL: &str = r#"{"item": "minecraft:boat", "quantity": 2, "price_multiplier": 0.05,
    "filters": {"test": "is_daytime"},
    "functions": [{"function": "trader_material_type"}, {"function": "set_data", "data": 1}]}"#;

/// The five choices of an expansion: the aux suffix and the mark variants of its biomes.
const EXPANSION: [(&str, &[i32]); 5] = [
    ("minecraft:boat:0", &[0]),
    ("minecraft:boat:1", &[6, 4]),
    ("minecraft:boat:3", &[1, 2]),
    ("minecraft:boat:4", &[3]),
    ("minecraft:boat:5", &[5]),
];

#[test]
fn biomes_become_an_any_of_of_mark_variant_tests_below_1_20_30() {
    let document = loads(&table_with(
        Some("1.20.20"),
        r#"{"item": "minecraft:boat", "biomes": ["desert", "snow"]}"#,
    ));
    assert!(
        document.diagnostics().iter().all(announcement),
        "{:#?}",
        document.diagnostics()
    );
    let item = &wanted(document.value())[0];
    // The converted filter is a legacy one: it moves to `__DEP_fltrs` with the rest.
    assert_eq!(item.legacy_filters, Some(mark_variants(&[1, 4])));
    assert_eq!(item.filters, None);
}

#[test]
fn the_biomes_gate_is_below_1_20_30_exactly() {
    // The last version below the gate still converts; the gate version itself does not.
    for (version, converted) in [
        ("1.20.21", true),
        ("1.20.29", true),
        ("1.20.30", false),
        ("1.20.31", false),
    ] {
        let document = loads(&table_with(
            Some(version),
            r#"{"item": "minecraft:boat", "biomes": ["desert"]}"#,
        ));
        let expected = converted.then(|| mark_variants(&[1]));
        assert_eq!(
            wanted(document.value())[0].legacy_filters,
            expected,
            "{version}"
        );
    }
}

#[test]
fn biomes_are_not_converted_from_1_20_30_and_leave_the_filters_alone() {
    let document = loads(&table_with(
        Some("1.20.30"),
        r#"{"item": "minecraft:boat", "biomes": ["desert"], "filters": {"test": "is_daytime"}}"#,
    ));
    let item = &wanted(document.value())[0];
    assert_eq!(item.legacy_filters, Some(json(r#"{"test": "is_daytime"}"#)));
}

#[test]
fn converted_biomes_replace_existing_filters() {
    let document = loads(&table_with(
        Some("1.20.0"),
        r#"{"item": "minecraft:boat", "biomes": "taiga", "filters": {"test": "is_daytime"}}"#,
    ));
    let item = &wanted(document.value())[0];
    assert_eq!(item.legacy_filters, Some(mark_variants(&[6])));
}

#[test]
fn a_biome_name_the_gate_does_not_know_adds_no_test() {
    let document = loads(&table_with(
        Some("1.20.0"),
        r#"{"item": "minecraft:boat", "biomes": ["mesa", "plains", "ocean"]}"#,
    ));
    assert_eq!(
        wanted(document.value())[0].legacy_filters,
        Some(mark_variants(&[0]))
    );
}

#[test]
fn only_unknown_biome_names_leave_the_filters_alone() {
    let document = loads(&table_with(
        Some("1.20.0"),
        r#"{"item": "minecraft:boat", "biomes": ["ocean"], "filters": {"test": "is_daytime"}}"#,
    ));
    assert_eq!(
        wanted(document.value())[0].legacy_filters,
        Some(json(r#"{"test": "is_daytime"}"#))
    );
}

#[test]
fn every_biome_name_maps_to_its_mark_variant() {
    let document = loads(&table_with(
        None,
        r#"{"choice": [{"item": "minecraft:boat", "biomes": ["plains", "desert", "jungle", "savannah", "snow", "swamp", "taiga"]}]}"#,
    ));
    assert_eq!(
        wanted(document.value())[0].legacy_filters,
        Some(mark_variants(&[0, 1, 2, 3, 4, 5, 6]))
    );
}

#[test]
fn the_expansion_tells_the_filters_it_does_not_copy() {
    let document = loads(&table_with(Some("1.18.10"), MATERIAL));
    // The source's `filters` is not copied into the choices: the member dropped is told, and
    // nothing else is.
    let told: Vec<String> = document
        .diagnostics()
        .iter()
        .filter(|f| !announcement(f))
        .map(|f| format!("{} at {}", f.code.id(), f.location.json_path))
        .collect();
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(
        told[0].starts_with("core/dropped_field at ") && told[0].ends_with("/wants/0/filters"),
        "{told:?}"
    );
}

#[test]
fn the_trader_material_function_expands_into_five_biome_filtered_choices() {
    let document = loads(&table_with(Some("1.18.10"), MATERIAL));
    let entry = &trade(document.value(), 0, 0, 0).wants[0];
    assert!(matches!(entry, ItemList::Choice { .. }), "{entry:?}");
    let items = entry.items();
    assert_eq!(items.len(), 5);
    for (item, (id, variants)) in items.iter().zip(EXPANSION) {
        assert_eq!(item.item.as_str(), id);
        assert_eq!(item.price_multiplier, Some(0.05));
        // The function is removed, the others stay, and the biomes of the choice become the
        // filter (the 1.20.30 gate runs second).
        assert_eq!(
            item.legacy_functions,
            Some(json(r#"[{"function": "set_data", "data": 1}]"#))
        );
        assert_eq!(item.legacy_filters, Some(mark_variants(variants)));
    }
}

#[test]
fn the_expanded_choices_keep_the_quantity_the_game_loses() {
    // The game copies the misspelt key `quanitity`, so its choices lose the quantity; this
    // crate copies `quantity`.
    let document = loads(&table_with(Some("1.18.10"), MATERIAL));
    assert_eq!(wanted(document.value()).len(), 5);
    for item in wanted(document.value()) {
        assert_eq!(item.quantity, Some(Quantity::Exact(2)));
    }
}

#[test]
fn the_misspelt_quantity_key_is_an_unknown_member_and_gives_no_quantity() {
    let document = loads(&table_with(
        Some("1.18.10"),
        r#"{"item": "minecraft:boat", "quanitity": 3, "functions": [{"function": "trader_material_type"}]}"#,
    ));
    for item in wanted(document.value()) {
        assert_eq!(item.quantity, None);
    }
    found_at(
        document.diagnostics(),
        "core/unrecognized_field",
        Severity::Info,
        "tiers/0/trades/0/wants/0/quanitity",
    );
}

#[test]
fn an_unstamped_material_entry_expands_and_its_emptied_functions_go() {
    let document = loads(&table_with(
        None,
        r#"{"item": "minecraft:boat", "functions": [{"function": "trader_material_type"}]}"#,
    ));
    let items = wanted(document.value());
    assert_eq!(items.len(), 5);
    for (item, (id, variants)) in items.iter().zip(EXPANSION) {
        assert_eq!(item.item.as_str(), id);
        assert_eq!(item.legacy_functions, None);
        assert_eq!(item.legacy_filters, Some(mark_variants(variants)));
        assert_eq!(item.quantity, None);
    }
}

#[test]
fn the_material_gate_is_below_1_18_20_exactly() {
    // The last version below the gate still expands; the gate version itself does not.
    for (version, expanded) in [
        ("1.18.11", true),
        ("1.18.19", true),
        ("1.18.20", false),
        ("1.18.21", false),
    ] {
        let document = loads(&table_with(Some(version), MATERIAL));
        let items = wanted(document.value());
        assert_eq!(items.len(), if expanded { 5 } else { 1 }, "{version}");
        assert_eq!(
            matches!(
                trade(document.value(), 0, 0, 0).wants[0],
                ItemList::Choice { .. }
            ),
            expanded,
            "{version}"
        );
    }
}

#[test]
fn nothing_expands_at_1_18_20_and_biomes_still_convert() {
    let document = loads(&doc(
        Some("1.18.20"),
        &format!(
            r#"[{{"trades": [{{"wants": [{MATERIAL}, {{"item": "minecraft:bed", "biomes": ["desert", "snow"]}}],
                "gives": [{{"item": "minecraft:emerald"}}]}}]}}]"#
        ),
    ));
    let wants = &trade(document.value(), 0, 0, 0).wants;
    assert!(matches!(wants[0], ItemList::Item(_)), "{:?}", wants[0]);
    let kept = &wants[0].items()[0];
    assert_eq!(kept.item.as_str(), "minecraft:boat");
    assert_eq!(
        kept.legacy_functions,
        Some(json(
            r#"[{"function": "trader_material_type"}, {"function": "set_data", "data": 1}]"#
        ))
    );
    assert_eq!(kept.legacy_filters, Some(json(r#"{"test": "is_daytime"}"#)));
    assert_eq!(
        wants[1].items()[0].legacy_filters,
        Some(mark_variants(&[1, 4]))
    );
}

#[test]
fn both_gates_run_for_a_document_whose_version_is_a_number() {
    let document = loads(
        r#"{"format_version": 1.18, "tiers": [{"trades": [{"wants": [
            {"item": "minecraft:boat", "functions": [{"function": "trader_material_type"}]}],
            "gives": [{"item": "minecraft:emerald", "biomes": "jungle"}]}]}]}"#,
    );
    let traded = trade(document.value(), 0, 0, 0);
    assert_eq!(traded.wants[0].items().len(), 5);
    assert_eq!(
        traded.gives[0].items()[0].legacy_filters,
        Some(mark_variants(&[2]))
    );
}

#[test]
fn an_expanding_choice_element_is_flattened_into_its_choice() {
    let document = loads(&table_with(
        Some("1.18.10"),
        r#"{"choice": [
            {"item": "minecraft:bed"},
            {"item": "minecraft:boat", "functions": [{"function": "trader_material_type"}]},
            {"item": "minecraft:door"}]}"#,
    ));
    let ids: Vec<&str> = wanted(document.value())
        .iter()
        .map(|i| i.item.as_str())
        .collect();
    assert_eq!(
        ids,
        [
            "minecraft:bed",
            "minecraft:boat:0",
            "minecraft:boat:1",
            "minecraft:boat:3",
            "minecraft:boat:4",
            "minecraft:boat:5",
            "minecraft:door"
        ]
    );
}

#[test]
fn an_entry_without_the_material_function_does_not_expand() {
    let document = loads(&table_with(
        Some("1.18.10"),
        r#"{"item": "minecraft:boat", "functions": [{"function": "set_data", "data": 1}]}"#,
    ));
    let wants = &trade(document.value(), 0, 0, 0).wants;
    assert!(matches!(wants[0], ItemList::Item(_)));
    assert_eq!(
        wants[0].items()[0].legacy_functions,
        Some(json(r#"[{"function": "set_data", "data": 1}]"#))
    );
}

/// What the two gates and the reader take from an entry, told at the member the file has it
/// at (the findings that are not the write-back announcement), with the code.
fn told(version: Option<&str>, entry: &str) -> Vec<String> {
    loads(&table_with(version, entry))
        .diagnostics()
        .iter()
        .filter(|f| !announcement(f))
        .map(|f| {
            let path = f.location.json_path.to_string();
            let member = path.split("/wants/0/").nth(1).unwrap_or(&path).to_owned();
            format!("{} at {member}", f.code.id())
        })
        .collect()
}

#[test]
fn biomes_beside_filters_tell_the_replaced_filters_and_the_names_that_are_no_biome() {
    // The filters are replaced; an element that is no name and a name the gate does not know
    // add nothing.
    assert_eq!(
        told(
            None,
            r#"{"item": "minecraft:emerald", "biomes": ["plains", 7, "mushroom"], "filters": {"test": "is_daytime"}}"#
        ),
        [
            "core/invalid_type at biomes/1",
            "core/invalid_value at biomes/2",
            "core/dropped_field at filters"
        ]
    );
}

#[test]
fn biomes_that_are_no_name_or_list_are_told_as_a_wrong_type() {
    assert_eq!(
        told(None, r#"{"item": "minecraft:emerald", "biomes": 7}"#),
        ["core/invalid_type at biomes"]
    );
}

#[test]
fn a_biome_name_the_gate_does_not_know_is_told_as_an_invalid_value() {
    assert_eq!(
        told(
            None,
            r#"{"item": "minecraft:emerald", "biomes": "mushroom"}"#
        ),
        ["core/invalid_value at biomes"]
    );
}

#[test]
fn biomes_from_1_20_30_are_told_as_dropped() {
    // No gate reads `biomes` from 1.20.30 on.
    assert_eq!(
        told(
            Some("1.20.30"),
            r#"{"item": "minecraft:emerald", "biomes": ["plains"]}"#
        ),
        ["core/dropped_field at biomes"]
    );
}

/// Below 1.20.30 `biomes` becomes the item's filter; an empty list makes none and goes:
/// noted at the member.
#[test]
fn an_empty_trade_biomes_list_is_dropped_and_noted_at_the_member() {
    let (found, written) = one_trade_table(
        r#"{"item":"minecraft:emerald","quantity":1,"biomes":[]}"#,
        "",
    );
    assert_eq!(
        found,
        ["core/dropped_field Info at tiers/0/trades/0/wants/0/biomes"]
    );
    assert!(!written.contains("__DEP_fltrs"), "{written}");
}

/// A `biomes` list with names is converted into the item's filter, one test per name, and
/// the conversion is noted at `biomes`.
#[test]
fn a_trade_biomes_list_with_names_is_converted_and_noted_at_the_member() {
    let (found, written) = one_trade_table(
        r#"{"item":"minecraft:emerald","quantity":1,"biomes":["plains","plains"]}"#,
        "",
    );
    assert_eq!(
        found,
        ["core/value_rewritten Info at tiers/0/trades/0/wants/0/biomes"]
    );
    assert_eq!(written.matches("is_mark_variant").count(), 2, "{written}");
}
