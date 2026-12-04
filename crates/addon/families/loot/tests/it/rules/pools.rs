//! The findings of pools and entries: their code, severity and path.

use crate::common::{findings, load, load_fixture, path, summary, text, texts};
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::id::ItemId;
use bedrock_addon_family_loot::{EntryKind, Pool, RandomValueBounds};

#[test]
fn an_entry_of_an_unknown_type_is_dropped_and_the_others_are_kept() {
    let table = load_fixture("entry_types.json");
    let entries = table.pools.as_deref().unwrap()[0].entries();
    assert_eq!(entries.len(), 3);
    assert!(matches!(
        entries[0].kind,
        EntryKind::Item { name: None, .. }
    ));
    assert!(matches!(
        entries[1].kind,
        EntryKind::LootTable { name: None }
    ));
    assert!(matches!(entries[2].kind, EntryKind::Empty));
}

#[test]
fn an_entry_of_an_unknown_type_is_a_kept_error_with_the_game_s_text() {
    // An error in vanilla's log; a kept error, the table loads.
    let table = load_fixture("entry_types.json");
    let found = findings(&table);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].code.id() == "loot/entry_type" && found[0].code.vanilla().is_some());
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!(path(found[0]), "pools/0/entries/0");
    assert_eq!(
        text(&found[0].code),
        "Every entry of \"entries\" must specify a type of either \"item\", \"loot_table\", or \"empty\". Given: test"
    );
}

#[test]
fn a_pool_without_entries_is_kept_empty() {
    let table = load_fixture("entries_missing.json");
    let pools = table.pools.as_deref().unwrap();
    assert_eq!(pools.len(), 1);
    assert_eq!(pools[0].entries, None);
}

#[test]
fn a_pool_without_entries_is_a_kept_error_with_the_game_s_text() {
    // The game logs the text at error level and keeps the pool, empty, and the table.
    let table = load_fixture("entries_missing.json");
    let found = findings(&table);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].code.id() == "loot/entries_missing" && found[0].code.vanilla().is_some());
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!(path(found[0]), "pools/0");
    assert!(found[0].kept, "{found:?}");
    assert_eq!(
        text(&found[0].code),
        "There must be an \"entries\" array inside the loot table pool."
    );
}

#[test]
fn an_item_name_that_is_not_an_item_is_kept_without_a_load_finding() {
    // The name resolves against the item registry and the built-ins in the link pass: the load
    // keeps the entry and the name as written and reports nothing. The finding itself is
    // `an_unknown_item_name_is_a_kept_error_with_the_game_s_text`, in `bedrock_addon`'s
    // `loot` link tests.
    let table = load_fixture("bad_item.json");
    let entries = table.pools.as_deref().unwrap()[0].entries();
    assert_eq!(entries.len(), 2);
    assert_eq!(
        entries[0].kind,
        EntryKind::Item {
            name: Some(ItemId::parse("minecraft:not_an_item")),
            functions: None,
        }
    );
    assert!(findings(&table).is_empty(), "{:?}", findings(&table));
}

/// A table whose `pools` hold four things that are not pools beside one pool.
const POOLS_THAT_ARE_NOT_OBJECTS: &str =
    r#"{"pools": [5, {"rolls": 1, "entries": []}, "x", null]}"#;

#[test]
fn a_pool_that_is_not_an_object_is_dropped() {
    // Vanilla appends an empty pool (0 rolls, no entries) and says nothing; we drop the
    // element, so nothing is invented on write-back.
    let table = load(POOLS_THAT_ARE_NOT_OBJECTS);
    let pools = table.pools.as_deref().unwrap();
    assert_eq!(pools.len(), 1);
    assert_eq!(
        pools[0],
        Pool {
            rolls: Some(RandomValueBounds::Exact(1.0)),
            entries: Some(Vec::new()),
            ..Pool::default()
        }
    );
}

#[test]
fn a_pool_that_is_not_an_object_is_told_at_information_at_its_own_index() {
    let table = load(POOLS_THAT_ARE_NOT_OBJECTS);
    let found = findings(&table);
    assert_eq!(found.len(), 3, "{found:?}");
    assert!(
        found
            .iter()
            .all(|d| d.severity == Severity::Info && d.is(&core_codes::INVALID_TYPE))
    );
    let paths: Vec<String> = found.iter().map(|d| path(d)).collect();
    assert_eq!(paths, ["pools/0", "pools/2", "pools/3"]);
}

#[test]
fn dropping_a_pool_that_is_not_an_object_leaves_a_table_that_writes_back_clean() {
    // The rewrite invents no `{}` and raises nothing the document did not.
    let table = load(POOLS_THAT_ARE_NOT_OBJECTS);
    let written = table.to_json().unwrap();
    assert!(!written.contains("{}"), "{written}");
    let again = load(&written);
    assert!(findings(&again).is_empty(), "{:?}", findings(&again));
    assert_eq!(again.value(), table.value());
    assert_eq!(again.to_json().unwrap(), written);
}

#[test]
fn a_pool_that_is_not_an_object_in_an_inline_sub_table_is_dropped_and_told() {
    let nested = load(r#"{"pools": [{"rolls": 1, "entries": [{"type": "empty", "pools": [7]}]}]}"#);
    let entry = &nested.pools.as_deref().unwrap()[0].entries()[0];
    assert_eq!(entry.pools, Some(Vec::new()));
    let found = findings(&nested);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(path(found[0]), "pools/0/entries/0/pools/0");
}

/// A table whose one pool has an `entries` that is an object.
const ENTRIES_AS_AN_OBJECT: &str = r#"{"pools": [{"rolls": 1, "entries": {"type": "empty"}}]}"#;

#[test]
fn entries_that_are_not_an_array_leave_the_pool_empty() {
    let table = load(ENTRIES_AS_AN_OBJECT);
    assert!(table.pools.as_deref().unwrap()[0].entries().is_empty());
}

#[test]
fn entries_that_are_not_an_array_are_a_kept_error_with_the_game_s_text() {
    // The same text as a missing `entries`: an error, the pool kept empty with the table.
    let table = load(ENTRIES_AS_AN_OBJECT);
    let found = findings(&table);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].code.id() == "loot/entries_array" && found[0].code.vanilla().is_some());
    assert_eq!(found[0].severity, Severity::Error);
    assert!(found[0].kept, "{found:?}");
    assert_eq!(path(found[0]), "pools/0/entries");
    assert_eq!(
        text(&found[0].code),
        "There must be an \"entries\" array inside the loot table pool."
    );
}

/// A table whose one pool has a string entry and an `empty` entry.
const ENTRY_THAT_IS_A_STRING: &str =
    r#"{"pools": [{"rolls": 1, "entries": ["item", {"type": "empty"}]}]}"#;

#[test]
fn an_entry_that_is_not_an_object_is_skipped() {
    let table = load(ENTRY_THAT_IS_A_STRING);
    let entries = table.pools.as_deref().unwrap()[0].entries();
    assert_eq!(entries.len(), 1);
    assert!(matches!(entries[0].kind, EntryKind::Empty));
}

#[test]
fn an_entry_that_is_not_an_object_is_an_error_with_the_game_s_text() {
    let table = load(ENTRY_THAT_IS_A_STRING);
    let found = findings(&table);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].code.id() == "loot/entry_object" && found[0].code.vanilla().is_some());
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!(path(found[0]), "pools/0/entries/0");
    assert_eq!(
        text(&found[0].code),
        "Every entry of \"entries\" must be a JSON object - it has to start with an \"{\" and end with a \"}\""
    );
}

/// Weights, qualities, chances, bounds order, potion ids, trims, destinations, block states,
/// biome tags, property names and paths are accepted as read: the table loads without a
/// finding.
#[test]
fn values_the_game_does_not_check_are_accepted_as_read() {
    let table = load(
        r#"{"pools": [{"rolls": {"min": 5, "max": -1}, "conditions": [{"condition": "random_chance", "chance": 7.5},
                {"condition": "biome_has_tag", "tag": "demo_no_tag"}, {"condition": "has_property", "domain": "demo:no_property"}, {"condition": "enum_property", "domain": "demo:no_property", "value": "x"}],
            "entries": [{"type": "item", "name": "minecraft:potion", "weight": 0, "quality": -3, "functions": [
                {"function": "set_potion", "id": "no_such_potion"},
                {"function": "set_armor_trim", "material": "cheese", "pattern": "none"},
                {"function": "exploration_map", "destination": "nowhere"},
                {"function": "random_block_state", "block_state": "demo:no_state", "values": {"min": 0, "max": 1}},
                {"function": "fill_container", "loot_table": "loot_tables/missing.json"},
                {"function": "set_stew_effect", "effects": {"id": 99}}]},
             {"type": "loot_table", "name": "nowhere.json", "weight": -1}]}]}"#,
    );
    assert!(findings(&table).is_empty(), "{:?}", findings(&table));
}

#[test]
fn an_entry_type_is_matched_exactly_and_printed_as_written() {
    let table = load(
        r#"{"pools": [{"rolls": 1, "entries": [
            {"type": "Item"}, {"type": "items"}, {"type": "loot_tables"}, {"type": " empty"},
            {}, {"type": 5}, {"type": null}, {"type": ["item"]}]}]}"#,
    );
    assert!(table.pools.as_deref().unwrap()[0].entries().is_empty());
    let found = findings(&table);
    assert!(found.iter().all(|d| d.code.id() == "loot/entry_type"
        && d.code.vanilla().is_some()
        && d.severity == Severity::Error));
    let given: Vec<String> = texts(&found)
        .into_iter()
        .map(|t| t.rsplit_once("Given: ").unwrap().1.to_owned())
        .collect();
    assert_eq!(
        given,
        [
            "Item",
            "items",
            "loot_tables",
            " empty",
            "",
            "5",
            "",
            "[\"item\"]"
        ]
    );
}

#[test]
fn an_entrys_conditions_are_read_before_its_type_is_checked() {
    // `LootPoolEntry::deserialize` reads `conditions` first, so a dropped entry still reports
    // them.
    let table =
        load(r#"{"pools": [{"rolls": 1, "entries": [{"type": "nothing", "conditions": [1]}]}]}"#);
    assert_eq!(
        summary(&table),
        [
            (
                "loot/condition_object",
                Severity::Error,
                "pools/0/entries/0/conditions/0".to_owned()
            ),
            (
                "loot/entry_type",
                Severity::Error,
                "pools/0/entries/0".to_owned()
            ),
        ]
    );
}

#[test]
fn functions_on_an_entry_that_is_not_an_item_are_unrecognized() {
    let table = load(
        r#"{"pools": [{"rolls": 1, "entries": [{"type": "loot_table", "name": "a.json", "functions": []}]}]}"#,
    );
    assert_eq!(
        summary(&table),
        [(
            "core/unrecognized_field",
            Severity::Info,
            "pools/0/entries/0/functions".to_owned()
        )]
    );
}

#[test]
fn an_inline_sub_table_that_is_not_an_array_is_warned_and_read_as_absent() {
    let table = load(r#"{"pools": [{"rolls": 1, "entries": [{"type": "item", "pools": 3}]}]}"#);
    assert_eq!(
        summary(&table),
        [(
            "core/invalid_type",
            Severity::Info,
            "pools/0/entries/0/pools".to_owned()
        )]
    );
}
