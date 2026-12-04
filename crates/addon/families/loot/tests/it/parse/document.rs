//! Reading a table as a whole: the file, its root and the shapes the document may take.

use crate::common::{
    cx, findings, fixture, functions, item, load, load_fixture, path, table_path, text,
};
use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_core::document::Content;
use bedrock_addon_core::id::EntityId;
use bedrock_addon_family_loot::{
    ConditionKind, EntryKind, FunctionKind, LootCondition, LootFunction, LootTable, Pool,
    RandomValueBounds,
};

/// The first, second and third pool of `pools_only.json`.
fn zombie_pools() -> Vec<Pool> {
    load_fixture("pools_only.json").pools.clone().unwrap()
}

#[test]
fn a_table_of_pools_only_loads_without_findings_or_a_version() {
    let table = load_fixture("pools_only.json");
    assert!(findings(&table).is_empty(), "{:?}", findings(&table));
    assert_eq!(table.version().written, None);
    assert_eq!(table.pools.as_deref().map(<[_]>::len), Some(3));
}

#[test]
fn a_pool_reads_its_rolls_and_an_item_entry_with_its_functions() {
    let pools = zombie_pools();
    let first = &pools[0];
    assert_eq!(first.rolls, Some(RandomValueBounds::Exact(1.0)));
    let entries = first.entries();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].weight, Some(1));
    let EntryKind::Item { name, functions } = &entries[0].kind else {
        panic!("an item entry: {:?}", entries[0].kind);
    };
    assert_eq!(*name, Some(item("minecraft:rotten_flesh")));
    assert_eq!(
        functions.as_deref().unwrap(),
        [
            LootFunction::new(FunctionKind::SetCount {
                count: Some(RandomValueBounds::new(0.0, 2.0)),
            }),
            LootFunction::new(FunctionKind::LootingEnchant {
                count: Some(RandomValueBounds::new(0.0, 1.0)),
            }),
        ]
    );
}

#[test]
fn a_pool_reads_its_conditions_in_order() {
    let pools = zombie_pools();
    assert_eq!(
        pools[1].conditions.as_deref().unwrap(),
        [
            LootCondition::new(ConditionKind::KilledByPlayerOrPets),
            LootCondition::new(ConditionKind::RandomChanceWithLooting {
                chance: Some(0.025),
                looting_multiplier: Some(0.01),
            }),
        ]
    );
    assert_eq!(pools[1].entries().len(), 3);
    assert_eq!(
        pools[2].conditions.as_deref().unwrap()[1],
        LootCondition::new(ConditionKind::PassengerOfEntity {
            entity_type: Some(EntityId::new("minecraft:chicken").unwrap()),
        })
    );
}

#[test]
fn an_array_root_is_an_invalid_table() {
    let bytes = fixture("invalid_root.json");
    let rejected = LootTable::parse(&table_path(), &bytes, &cx()).unwrap_err();
    let errors: Vec<_> = rejected
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .collect();
    assert_eq!(errors.len(), 1, "{:?}", rejected.diagnostics);
    assert!(errors[0].code.id() == "loot/invalid_table" && errors[0].code.vanilla().is_some());
    assert_eq!(
        text(&errors[0].code),
        "Loot table for loot_tables/test.json is invalid."
    );
}

/// The error of the one finding that refuses `bytes`.
fn refusal(bytes: &[u8]) -> Diagnostic {
    let rejected = LootTable::parse(&table_path(), bytes, &cx()).unwrap_err();
    rejected.diagnostics.first_error().unwrap().clone()
}

#[test]
fn text_that_is_not_a_json_object_is_an_invalid_table() {
    for bytes in [&b"{ not json"[..], b"\"pools\""] {
        let error = refusal(bytes);
        assert_eq!(error.code.id(), "loot/invalid_table", "{error:?}");
        assert_eq!(
            text(&error.code),
            "Loot table for loot_tables/test.json is invalid."
        );
    }
}

#[test]
fn a_file_with_no_value_at_all_is_an_empty_table() {
    // Empty, `null`, a byte order mark alone and a comment alone read to nothing: the game
    // prints the same line as for an invalid table, and every family calls it an empty document.
    for bytes in [&b""[..], b"null", b"\xEF\xBB\xBF", b" // nothing\n"] {
        let error = refusal(bytes);
        assert_eq!(error.code.id(), "loot/invalid_table_empty", "{error:?}");
        assert_eq!(
            text(&error.code),
            "Loot table for loot_tables/test.json is invalid."
        );
    }
}

#[test]
fn a_byte_order_mark_is_skipped() {
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(br#"{"pools": []}"#);
    let table = LootTable::parse(&table_path(), &bytes, &cx()).unwrap();
    assert_eq!(table.pools, Some(Vec::new()));
}

#[test]
fn nesting_past_the_depth_limit_is_an_invalid_table() {
    let deep = format!(r#"{{"pools": {}{}}}"#, "[".repeat(200), "]".repeat(200));
    let error = refusal(deep.as_bytes());
    assert_eq!(error.code.id(), "loot/invalid_table");
    assert_eq!(
        text(&error.code),
        "Loot table for loot_tables/test.json is invalid."
    );
}

#[test]
fn invalid_utf8_is_an_invalid_table() {
    let error = refusal(b"{\"pools\": \"\xFF\"}");
    assert_eq!(error.code.id(), "loot/invalid_table");
    assert_eq!(
        text(&error.code),
        "Loot table for loot_tables/test.json is invalid."
    );
}

#[test]
fn nesting_below_the_depth_limit_loads() {
    let shallow = format!(
        r#"{{"x": {}{}, "pools": []}}"#,
        "[".repeat(50),
        "]".repeat(50)
    );
    assert!(LootTable::parse(&table_path(), shallow.as_bytes(), &cx()).is_ok());
}

/// A table whose pools, conditions and functions are objects of members, not arrays.
const OBJECT_FORMS: &str = r#"{"pools": {"first": {"rolls": 1, "conditions": {"a": {"condition": "is_baby"}},
            "entries": [{"type": "item", "name": "minecraft:stick",
                         "functions": {"f": {"function": "furnace_smelt"}}}]}}}"#;

#[test]
fn pools_functions_and_conditions_given_as_objects_are_read_by_member_value() {
    let table = load(OBJECT_FORMS);
    assert!(findings(&table).is_empty(), "{:?}", findings(&table));
    let pools = table.pools.as_deref().unwrap();
    assert_eq!(pools.len(), 1);
    assert_eq!(pools[0].conditions.as_deref().unwrap().len(), 1);
    assert_eq!(functions(&table).len(), 1);
}

#[test]
fn a_scalar_where_a_list_belongs_is_warned_at_its_own_path() {
    let scalar = load(
        r#"{"pools": [{"rolls": 1, "conditions": 5, "entries": [{"type": "item", "name": "minecraft:stick", "functions": "x"}]}]}"#,
    );
    let wrong: Vec<String> = findings(&scalar)
        .into_iter()
        .filter(|d| d.is(&core_codes::INVALID_TYPE))
        .map(path)
        .collect();
    assert_eq!(wrong, ["pools/0/conditions", "pools/0/entries/0/functions"]);
}

#[test]
fn pools_that_are_a_scalar_read_as_no_pools_with_one_finding() {
    let none = load(r#"{"pools": 5}"#);
    assert_eq!(none.pools, None);
    assert_eq!(findings(&none).len(), 1);
}
