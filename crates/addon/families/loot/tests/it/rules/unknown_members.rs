//! Members the game does not read: kept, and reported at information level.

use crate::common::{findings, load, load_fixture, path};
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_family_loot::{EntryKind, LootFunction, LootTable, Pool};
use bedrock_addon_json::UnknownMembers;

/// `table` with every `extra` emptied.
fn without_extra(mut table: LootTable) -> LootTable {
    fn functions(functions: &mut [LootFunction]) {
        for function in functions {
            function.extra = UnknownMembers::default();
        }
    }
    fn pools(pools: &mut [Pool]) {
        for pool in pools {
            pool.extra = UnknownMembers::default();
            for entry in pool.entries.iter_mut().flatten() {
                entry.extra = UnknownMembers::default();
                if let EntryKind::Item {
                    functions: Some(list),
                    ..
                } = &mut entry.kind
                {
                    functions(list);
                }
            }
        }
    }
    table.extra = UnknownMembers::default();
    pools(table.pools.as_deref_mut().unwrap_or_default());
    table
}

#[test]
fn members_vanilla_does_not_read_are_kept() {
    let table = load_fixture("vanilla_extra_keys.json");
    let plain = load(
        r#"{"pools": [{"rolls": 1, "entries": [{"type": "item", "name": "minecraft:wool",
            "functions": [{"function": "looting_enchant", "count": {"min": 0, "max": 1}},
                          {"function": "set_count", "count": {"min": 1, "max": 3}}]}]}]}"#,
    );
    assert_eq!(without_extra(table.value().clone()), *plain.value());
    assert_eq!(
        table.extra.get("type").and_then(|v| v.as_str()),
        Some("minecraft:chest")
    );
}

#[test]
fn members_vanilla_does_not_read_are_reported_at_information() {
    let table = load_fixture("vanilla_extra_keys.json");
    let found = findings(&table);
    assert!(
        found
            .iter()
            .all(|d| d.severity == Severity::Info && d.is(&core_codes::UNRECOGNIZED_FIELD))
    );
    let paths: Vec<String> = found.iter().map(|d| path(d)).collect();
    assert_eq!(
        paths,
        [
            "pools/0/entries/0/functions/0/limit",
            "pools/0/entries/0/functions/1/add",
            "pools/0/entries/0/aux_val",
            "pools/0/entries/0/count",
            "type",
        ]
    );
}

#[test]
fn unknown_members_of_a_bounds_object_are_reported_and_not_kept() {
    // `RandomValueBounds` has no `extra` (as `IntRange`); vanilla ignores the
    // member, we report it at info and do not write it back.
    let table = load(r#"{"pools": [{"rolls": {"min": 1, "max": 2, "step": 1}, "entries": []}]}"#);
    let found = findings(&table);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].is(&core_codes::UNRECOGNIZED_FIELD));
    assert_eq!(found[0].severity, Severity::Info);
    assert_eq!(path(found[0]), "pools/0/rolls/step");
    assert!(!table.to_json().unwrap().contains("step"));
}
