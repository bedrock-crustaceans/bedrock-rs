//! The findings of loot conditions: their code, severity and path.

use crate::common::{
    at_least, conditions, findings, functions, load, load_fixture, path, text, texts,
    with_conditions,
};
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_family_loot::{ConditionKind, FunctionKind, LootCondition};

#[test]
fn a_condition_name_with_a_namespace_is_unknown_and_dropped_with_information() {
    let table = load_fixture("condition_namespace.json");
    let conditions = table.pools.as_deref().unwrap()[0]
        .conditions
        .as_deref()
        .unwrap();
    assert_eq!(
        conditions,
        [LootCondition::new(ConditionKind::RandomChance {
            chance: Some(0.5)
        })]
    );
    let found = findings(&table);
    assert_eq!(found.len(), 1, "{found:?}");
    // Vanilla drops it with a developer-log line only: an information with that line.
    assert_eq!(found[0].code.id(), "loot/unknown_condition");
    assert_eq!(found[0].severity, Severity::Info);
    assert_eq!(path(found[0]), "pools/0/conditions/0");
}

#[test]
fn an_entity_properties_condition_on_a_function_is_dropped_and_the_function_kept() {
    let table = load_fixture("entity_properties_condition.json");
    let functions = functions(&table);
    assert_eq!(functions.len(), 1);
    assert_eq!(functions[0].kind, FunctionKind::FurnaceSmelt);
    assert_eq!(functions[0].conditions.as_deref(), Some(&[][..]));
}

#[test]
fn an_entity_properties_condition_on_a_function_is_told_at_information_only() {
    let table = load_fixture("entity_properties_condition.json");
    let found = findings(&table);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].code.id(), "loot/unknown_condition");
    assert_eq!(found[0].severity, Severity::Info);
    assert_eq!(path(found[0]), "pools/0/entries/0/functions/0/conditions/0");
    assert!(at_least(&table, Severity::Error).is_empty());
}

/// A table whose one pool has a `true` condition and an `is_baby` condition.
const CONDITION_THAT_IS_A_BOOL: &str =
    r#"{"pools": [{"rolls": 1, "conditions": [true, {"condition": "is_baby"}], "entries": []}]}"#;

#[test]
fn a_condition_that_is_not_an_object_is_skipped() {
    let table = load(CONDITION_THAT_IS_A_BOOL);
    let pool = &table.pools.as_deref().unwrap()[0];
    assert_eq!(pool.conditions.as_deref().unwrap().len(), 1);
}

#[test]
fn a_condition_that_is_not_an_object_is_an_error_with_the_game_s_text() {
    let table = load(CONDITION_THAT_IS_A_BOOL);
    let found = findings(&table);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].code.id() == "loot/condition_object" && found[0].code.vanilla().is_some());
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!(path(found[0]), "pools/0/conditions/0");
    assert_eq!(
        text(&found[0].code),
        "Error loading loot table \"conditions\" as it is not a valid Json object. \"conditions\" must be key: value pairs"
    );
}

/// A `match_tool` condition whose `count` is a `{min, max}` object and whose `durability` is
/// swapped.
const MIN_MAX_COUNT: &str = r#"{"pools": [{"rolls": 1, "conditions": [{"condition": "match_tool", "count": {"min": 1, "max": 2}, "durability": [5, 1]}], "entries": []}]}"#;

#[test]
fn a_min_max_object_on_an_int_range_member_is_warned_as_the_wrong_type() {
    // The game's integer range reader reads `range_min` / `range_max`; a `{min, max}` object on
    // such a member is the family's `InvalidType` information, the value kept.
    let table = load(MIN_MAX_COUNT);
    let found = findings(&table);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found[0].is(&core_codes::INVALID_TYPE));
    assert_eq!(found[0].severity, Severity::Info);
    assert_eq!(path(found[0]), "pools/0/conditions/0/count");
}

#[test]
fn a_swapped_int_range_is_told_as_an_invalid_value() {
    let table = load(MIN_MAX_COUNT);
    let found = findings(&table);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found[1].is(&core_codes::INVALID_VALUE));
    assert_eq!(found[1].severity, Severity::Info);
    assert_eq!(path(found[1]), "pools/0/conditions/0/durability");
}

#[test]
fn a_min_max_object_and_a_swapped_range_are_kept_as_read() {
    let table = load(MIN_MAX_COUNT);
    let ConditionKind::MatchTool {
        count, durability, ..
    } = &table.pools.as_deref().unwrap()[0]
        .conditions
        .as_deref()
        .unwrap()[0]
        .kind
    else {
        panic!("not match_tool");
    };
    assert_eq!(count.map(|c| (c.min, c.max)), Some((1, 2)));
    assert_eq!(
        durability.map(|d| d.resolve(i32::MIN, i32::MAX)),
        Some((1, 5))
    );
}

#[test]
fn a_condition_name_is_matched_exactly() {
    let table = load(&with_conditions(
        r#"{"condition": "is_baby"}, {"condition": "Is_Baby"}, {"condition": "minecraft:is_baby"},
           {}, {"condition": 3}"#,
    ));
    assert_eq!(conditions(&table), [ConditionKind::IsBaby]);
    assert_eq!(
        texts(&findings(&table)),
        [
            "There is unknown or supressed condition[Is_Baby]",
            "There is unknown or supressed condition[minecraft:is_baby]",
            "There is unknown or supressed condition[]",
            "There is unknown or supressed condition[3]",
        ]
    );
}

#[test]
fn an_unknown_condition_is_told_at_information_where_vanilla_logs_for_developers_only() {
    // drops it, with an information carrying the game's developer-log line
    // (the game's developer log).
    let table = load(
        r#"{"pools": [{"rolls": 1, "conditions": [{"condition": "entity_properties", "entity": "this"}], "entries": []}]}"#,
    );
    assert_eq!(
        table.pools.as_deref().unwrap()[0].conditions.as_deref(),
        Some(&[][..])
    );
    let found = findings(&table);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].severity, Severity::Info);
    assert_eq!(
        found[0].code.to_string(),
        "There is unknown or supressed condition[entity_properties]"
    );
}
