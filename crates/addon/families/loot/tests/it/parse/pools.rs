//! Reading pools and entries: rolls, tiers, weights, inline sub-tables and table references.

use crate::common::{at_least, findings, item, load, load_fixture};
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::id::LootTablePath;
use bedrock_addon_family_loot::{Entry, EntryKind, LootTable, Pool, RandomValueBounds, Tiers};
use bedrock_addon_json::UnknownMembers;

/// The pools of `rolls_shapes.json`: one per shape of `rolls`, `bonus_rolls` and `tiers`.
fn rolls_shapes() -> Vec<Pool> {
    load_fixture("rolls_shapes.json").pools.clone().unwrap()
}

#[test]
fn every_shape_of_rolls_bonus_rolls_and_tiers_loads_without_findings() {
    let table = load_fixture("rolls_shapes.json");
    assert!(findings(&table).is_empty(), "{:?}", findings(&table));
}

#[test]
fn rolls_take_a_number_or_a_min_max_range() {
    let pools = rolls_shapes();
    assert_eq!(pools[0].rolls, Some(RandomValueBounds::Exact(2.0)));
    assert_eq!(pools[1].rolls, Some(RandomValueBounds::Exact(1.5)));
    assert_eq!(pools[2].rolls, Some(RandomValueBounds::new(1.0, 3.0)));
}

#[test]
fn a_pool_without_rolls_rolls_zero_times() {
    let pools = rolls_shapes();
    assert_eq!(pools[3].rolls, None);
    assert_eq!((pools[3].rolls().min(), pools[3].rolls().max()), (0.0, 0.0));
}

#[test]
fn bonus_rolls_take_a_number_or_a_min_max_range() {
    let pools = rolls_shapes();
    assert_eq!(pools[4].bonus_rolls, Some(RandomValueBounds::Exact(2.0)));
    assert_eq!(pools[5].bonus_rolls, Some(RandomValueBounds::new(0.5, 1.5)));
}

#[test]
fn tiers_read_their_initial_range_bonus_rolls_and_bonus_chance() {
    let pools = rolls_shapes();
    let tiers = pools[6].tiers.as_ref().unwrap();
    assert_eq!(
        (
            tiers.initial_range(),
            tiers.bonus_rolls(),
            tiers.bonus_chance()
        ),
        (2, 3, 0.095)
    );
}

#[test]
fn empty_tiers_default_to_zero() {
    let pools = rolls_shapes();
    let defaults = pools[7].tiers.as_ref().unwrap();
    assert_eq!(
        (
            defaults.initial_range(),
            defaults.bonus_rolls(),
            defaults.bonus_chance()
        ),
        (0, 0, 0.0)
    );
}

#[test]
fn an_entry_without_weight_or_quality_gets_1_and_0() {
    let table = load_fixture("weight_defaults.json");
    let entry = &table.pools.as_deref().unwrap()[0].entries()[0];
    assert_eq!((entry.weight, entry.quality), (None, None));
    assert_eq!((entry.weight(), entry.quality()), (1, 0));
    assert!(matches!(entry.kind, EntryKind::Item { .. }));
}

#[test]
fn an_entry_with_pools_carries_a_sub_table() {
    let table = load_fixture("inline_pools.json");
    assert!(findings(&table).is_empty(), "{:?}", findings(&table));
    let entry = &table.pools.as_deref().unwrap()[0].entries()[0];
    assert_eq!(entry.weight, Some(2));
    let sub = entry.pools.as_deref().unwrap();
    assert_eq!(sub.len(), 1);
    let EntryKind::Item { name, .. } = &sub[0].entries()[0].kind else {
        panic!("an item entry");
    };
    assert_eq!(*name, Some(item("minecraft:apple")));
}

#[test]
fn a_loot_table_reference_keeps_its_name_as_written() {
    let table = load_fixture("loot_table_ref_namespace.json");
    let entry = &table.pools.as_deref().unwrap()[0].entries()[0];
    assert_eq!(
        entry.kind,
        EntryKind::LootTable {
            name: Some(LootTablePath::parse("minecraft:loot_tables/chests/x.json")),
        }
    );
}

#[test]
fn a_loot_table_reference_resolves_without_its_namespace() {
    let table = load_fixture("loot_table_ref_namespace.json");
    let entry = &table.pools.as_deref().unwrap()[0].entries()[0];
    assert_eq!(entry.table().unwrap().as_str(), "loot_tables/chests/x.json");
}

/// A table whose pool has every member `tiers`, `bonus_rolls` and an entry's `weight` and
/// `quality` can take.
fn pool_with_every_member() -> Pool {
    let table = load(
        r#"{"pools": [{"rolls": 1, "bonus_rolls": 2, "tiers": {"initial_range": 2, "bonus_rolls": 3, "bonus_chance": 0.095},
            "entries": [{"type": "loot_table", "name": "loot_tables/chests/x.json", "weight": 5, "quality": -1}]}]}"#,
    );
    assert!(
        at_least(&table, Severity::Info).is_empty(),
        "{:?}",
        table.diagnostics()
    );
    table.pools.as_deref().unwrap()[0].clone()
}

#[test]
fn a_pool_reads_bonus_rolls_and_tiers() {
    let pool = pool_with_every_member();
    assert_eq!(pool.bonus_rolls, Some(RandomValueBounds::Exact(2.0)));
    assert_eq!(
        pool.tiers,
        Some(Tiers {
            initial_range: Some(2),
            bonus_rolls: Some(3),
            bonus_chance: Some(0.095),
            extra: UnknownMembers::default(),
        })
    );
}

#[test]
fn an_entry_reads_a_negative_quality_and_its_weight() {
    let pool = pool_with_every_member();
    let entry = &pool.entries()[0];
    assert_eq!((entry.weight, entry.quality), (Some(5), Some(-1)));
}

#[test]
fn a_loot_table_entry_reads_the_table_it_names() {
    let pool = pool_with_every_member();
    assert_eq!(
        pool.entries()[0].kind,
        EntryKind::LootTable {
            name: Some(LootTablePath::new("loot_tables/chests/x.json").unwrap()),
        }
    );
}

/// The entries of a table with one pool of `entries`.
fn entries_of(entries: &str) -> Vec<Entry> {
    let table: LootTable = load(&format!(
        r#"{{"pools": [{{"rolls": 1, "entries": [{entries}]}}]}}"#
    ))
    .value()
    .clone();
    table.pools.unwrap()[0].entries().to_vec()
}

#[test]
fn an_entry_of_every_type_may_hold_an_inline_sub_table() {
    let entries = entries_of(
        r#"{"type": "empty", "pools": [{"rolls": 1, "entries": []}]},
           {"type": "loot_table", "name": "a.json", "pools": []},
           {"type": "item", "pools": 3}"#,
    );
    assert_eq!(entries[0].pools.as_deref().map(<[Pool]>::len), Some(1));
    assert_eq!(entries[1].pools.as_deref().map(<[Pool]>::len), Some(0));
    assert_eq!(entries[2].pools, None);
}

#[test]
fn only_a_loot_table_entry_has_a_table() {
    let entries = entries_of(
        r#"{"type": "empty"}, {"type": "loot_table", "name": "a.json"}, {"type": "item"}"#,
    );
    assert_eq!(entries[0].table(), None);
    assert_eq!(entries[1].table().unwrap().as_str(), "a.json");
    assert_eq!(entries[2].table(), None);
}

/// An entry that refers to the table `name`.
fn table_entry(name: &str) -> Entry {
    Entry::new(EntryKind::LootTable {
        name: Some(LootTablePath::parse(name.to_owned())),
    })
}

#[test]
fn a_table_reference_keeps_the_text_after_its_last_colon_only() {
    assert_eq!(
        table_entry("a:b:c/d.json").table().unwrap().as_str(),
        "c/d.json"
    );
    assert_eq!(
        table_entry("c/d.json").table().unwrap().as_str(),
        "c/d.json"
    );
}

#[test]
fn a_table_reference_ending_in_a_colon_is_the_empty_path() {
    assert_eq!(table_entry("ns:").table().unwrap().as_str(), "");
}

#[test]
fn a_loot_table_entry_without_a_name_has_no_table() {
    assert_eq!(
        Entry::new(EntryKind::LootTable { name: None }).table(),
        None
    );
}
