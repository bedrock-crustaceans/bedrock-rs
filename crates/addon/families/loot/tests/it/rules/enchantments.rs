//! The findings of the enchantment members of `specific_enchants` and `enchant_book_for_trading`.

use crate::common::{
    F0, cx, findings, functions, load, load_fixture, load_in, path, paths_of, paths_of_kind,
    summary, text, with_functions,
};
use bedrock_addon_core::diagnostic::Kind;
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_family_loot::{EnchantOption, FunctionKind, LootFunction};
use bedrock_addon_json::UnknownMembers;

/// The options of an `enchant_book_for_trading` function.
fn book_options(function: &LootFunction) -> Option<Vec<EnchantOption>> {
    match &function.kind {
        FunctionKind::EnchantBookForTrading { enchantments, .. } => enchantments.clone(),
        other => panic!("not enchant_book_for_trading: {other:?}"),
    }
}

#[test]
fn an_enchant_book_option_that_names_no_enchantment_is_dropped() {
    let table = load_fixture("enchant_book_options.json");
    // One option left: sharpness, its levels the enchantment's own (left out).
    assert_eq!(
        book_options(&functions(&table)[0]).unwrap(),
        [EnchantOption {
            name: "sharpness".to_owned(),
            min: None,
            max: None,
            extra: UnknownMembers::default(),
        }]
    );
}

#[test]
fn an_enchant_book_option_that_names_no_enchantment_is_an_error_with_the_game_s_text() {
    let table = load_fixture("enchant_book_options.json");
    let found = findings(&table);
    let names: Vec<_> = found
        .iter()
        .filter(|d| path(d).starts_with("pools/0/entries/0/functions/0/"))
        .collect();
    assert_eq!(names.len(), 2, "{names:?}");
    for (finding, (at, shown)) in names.iter().zip([("1", "nope"), ("2", "5")]) {
        assert!(finding.code.id() == "loot/enchant_name" && finding.code.vanilla().is_some());
        // An error in vanilla's log; the function and the table load.
        assert_eq!(finding.severity, Severity::Error);
        assert_eq!(
            path(finding),
            format!("pools/0/entries/0/functions/0/enchantments/{at}")
        );
        assert_eq!(
            text(&finding.code),
            format!(
                "Error loading \"enchant_book_for_trading\" function, \"name\": {shown} is not a valid enchantment name"
            )
        );
    }
}

#[test]
fn enchant_book_enchantments_that_are_no_array_are_an_error_and_read_as_no_options() {
    let table = load_fixture("enchant_book_options.json");
    assert_eq!(book_options(&functions(&table)[1]), None);
    let found = findings(&table);
    let array: Vec<_> = found
        .iter()
        .filter(|d| path(d).starts_with("pools/0/entries/0/functions/1"))
        .collect();
    assert_eq!(array.len(), 1, "{array:?}");
    assert!(array[0].code.id() == "loot/enchant_array" && array[0].code.vanilla().is_some());
    assert_eq!(path(array[0]), "pools/0/entries/0/functions/1/enchantments");
    assert_eq!(
        text(&array[0].code),
        "Error loading \"enchant_book_for_trading\" function, \"enchantments\": should be type array"
    );
}

#[test]
fn null_enchant_book_enchantments_read_as_no_options_without_a_finding() {
    let table = load_fixture("enchant_book_options.json");
    assert_eq!(book_options(&functions(&table)[2]), None);
    assert_eq!(findings(&table).len(), 3, "{:?}", findings(&table));
}

#[test]
fn an_unknown_specific_enchant_is_dropped_with_an_information_of_ours() {
    // Vanilla drops `nope` without a word; the information is ours.
    let table = load_fixture("specific_enchants_shapes.json");
    let found = findings(&table);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].is(&core_codes::UNRESOLVED_REFERENCE));
    assert_eq!(found[0].severity, Severity::Info);
    assert_eq!(path(found[0]), "pools/0/entries/0/functions/0/enchants/2");
}

#[test]
fn the_known_specific_enchants_are_kept_when_an_unknown_one_is_dropped() {
    let table = load_fixture("specific_enchants_shapes.json");
    let FunctionKind::SpecificEnchants { enchants } = &functions(&table)[0].kind else {
        panic!("not specific_enchants")
    };
    let ids: Vec<&str> = enchants
        .as_deref()
        .unwrap()
        .iter()
        .map(|e| e.id.as_str())
        .collect();
    assert_eq!(ids, ["sharpness", "unbreaking"]);
}

#[test]
fn a_namespaced_or_miscased_enchantment_name_is_unresolved() {
    let table = load(&with_functions(
        r#"{"function": "specific_enchants", "enchants": ["sharpness", "infinity", "bow_infinity", "minecraft:sharpness", "Sharpness", ""]}"#,
    ));
    assert_eq!(
        paths_of(&table, "core/unresolved_reference"),
        [
            format!("{F0}/enchants/3"),
            format!("{F0}/enchants/4"),
            format!("{F0}/enchants/5")
        ]
    );
}

#[test]
fn a_specific_enchant_object_without_an_id_is_unresolved_and_a_wrong_type_is_warned() {
    let table = load(&with_functions(
        r#"{"function": "specific_enchants", "enchants": [{"id": "mending"}, {"level": 1}, {"id": 4}, 4, {"id": "mending", "level": "high"}]}"#,
    ));
    assert_eq!(
        summary(&table),
        [
            (
                "core/unresolved_reference",
                Severity::Info,
                format!("{F0}/enchants/1")
            ),
            (
                "core/invalid_type",
                Severity::Info,
                format!("{F0}/enchants/2/id")
            ),
            (
                "core/invalid_type",
                Severity::Info,
                format!("{F0}/enchants/3")
            ),
            (
                "core/invalid_type",
                Severity::Info,
                format!("{F0}/enchants/4/level")
            ),
        ]
    );
}

#[test]
fn an_unknown_member_of_a_specific_enchant_object_is_reported_at_information() {
    let table = load(&with_functions(
        r#"{"function": "specific_enchants", "enchants": {"id": "mending", "level": 2, "note": "x"}}"#,
    ));
    assert_eq!(
        summary(&table),
        [(
            "core/unrecognized_field",
            Severity::Info,
            format!("{F0}/enchants/note")
        )]
    );
}

#[test]
fn an_enchant_book_option_reports_what_it_drops_and_what_it_does_not_read() {
    let table = load(&with_functions(
        r#"{"function": "enchant_book_for_trading", "enchantments": [
            {"name": "infinity", "min": 2, "max": 3.0, "weight": 1},
            {"name": "bow_infinity", "min": "2", "max": 2.5},
            {"name": "minecraft:sharpness"}, {"min": 1}, 9]}"#,
    ));
    assert_eq!(
        summary(&table),
        [
            (
                "core/unrecognized_field",
                Severity::Info,
                format!("{F0}/enchantments/0/weight")
            ),
            (
                "core/invalid_type",
                Severity::Info,
                format!("{F0}/enchantments/1/min")
            ),
            (
                "core/invalid_type",
                Severity::Info,
                format!("{F0}/enchantments/1/max")
            ),
            (
                "loot/enchant_name",
                Severity::Error,
                format!("{F0}/enchantments/2")
            ),
            (
                "loot/enchant_name",
                Severity::Error,
                format!("{F0}/enchantments/3")
            ),
            (
                "loot/enchant_name",
                Severity::Error,
                format!("{F0}/enchantments/4")
            ),
        ]
    );
}

#[test]
fn an_enchant_book_option_without_a_usable_name_is_told_with_the_name_as_written() {
    let table = load(&with_functions(
        r#"{"function": "enchant_book_for_trading", "enchantments": [
            {"name": "minecraft:sharpness"}, {"min": 1}, 9]}"#,
    ));
    let names: Vec<String> = findings(&table)
        .into_iter()
        .filter(|d| d.code.id() == "loot/enchant_name")
        .map(|d| text(&d.code))
        .collect();
    assert_eq!(
        names,
        [
            "Error loading \"enchant_book_for_trading\" function, \"name\": minecraft:sharpness is not a valid enchantment name",
            "Error loading \"enchant_book_for_trading\" function, \"name\":  is not a valid enchantment name",
            "Error loading \"enchant_book_for_trading\" function, \"name\":  is not a valid enchantment name",
        ]
    );
}

/// A host whose provider knows `sharpness` alone: the reader asks it, so the game's other
/// enchantments are told and dropped as a name no enchantment has.
struct SharpnessOnly;

impl bedrock_addon_core::load::BuiltIns for SharpnessOnly {
    fn contains(&self, _kind: &'static str, _id: &str) -> bool {
        false
    }
    fn is_enchantment(&self, name: &str) -> bool {
        name == "sharpness"
    }
}

/// The table of two functions that name `sharpness` and `infinity`, read with a provider that
/// knows `sharpness` alone.
fn table_read_by_a_provider_that_knows_sharpness_alone()
-> bedrock_addon_core::document::Document<bedrock_addon_family_loot::LootTable> {
    let mut cx = cx();
    cx.set_built_ins(Some(std::sync::Arc::new(SharpnessOnly)));
    load_in(
        &with_functions(
            r#"{"function": "specific_enchants", "enchants": ["sharpness", "infinity"]}, {"function": "enchant_book_for_trading", "enchantments": [{"name": "sharpness"}, {"name": "infinity"}]}"#,
        ),
        &cx,
    )
    .unwrap()
}

#[test]
fn an_enchantment_the_provider_does_not_know_is_dropped_from_both_functions() {
    let table = table_read_by_a_provider_that_knows_sharpness_alone();
    let FunctionKind::SpecificEnchants { enchants } = &functions(&table)[0].kind else {
        panic!("not specific_enchants")
    };
    let ids: Vec<&str> = enchants
        .as_deref()
        .unwrap()
        .iter()
        .map(|e| e.id.as_str())
        .collect();
    assert_eq!(ids, ["sharpness"]);
    let options = book_options(&functions(&table)[1]).unwrap();
    let names: Vec<&str> = options.iter().map(|option| option.name.as_str()).collect();
    assert_eq!(names, ["sharpness"]);
}

#[test]
fn an_enchantment_the_provider_does_not_know_is_told_as_an_unresolved_reference() {
    let table = table_read_by_a_provider_that_knows_sharpness_alone();
    assert_eq!(
        paths_of_kind(&table, Kind::UnresolvedReference),
        [
            format!("{F0}/enchants/1"),
            "pools/0/entries/0/functions/1/enchantments/1".to_owned()
        ]
    );
}
