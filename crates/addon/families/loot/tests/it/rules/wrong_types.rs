//! A member of the wrong JSON type: warned at information level and read as absent.

use crate::common::{findings, load, path};
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_family_loot::{
    ConditionKind, EnchantOption, EntryKind, FunctionKind, RandomValueBounds,
};
use bedrock_addon_json::UnknownMembers;

/// The paths of the `InvalidType` warnings without a text (ours) of `table`.
fn wrong_types(
    table: &bedrock_addon_core::document::Document<bedrock_addon_family_loot::LootTable>,
) -> Vec<String> {
    findings(table)
        .into_iter()
        .filter(|d| d.severity == Severity::Info && d.is(&core_codes::INVALID_TYPE))
        .map(path)
        .collect()
}

/// A table with a member of the wrong JSON type at every level the reader reads one.
///
/// The game's `asInt`, `asFloat`, `asBool` and `asString` convert the value or throw; this
/// crate warns and reads the member as absent, so its default applies and it is not written
/// back.
const WRONG_TYPES: &str = r#"{"pools": [{"rolls": "2", "tiers": {"bonus_chance": true},
            "conditions": [{"condition": "random_chance", "chance": null}],
            "entries": [{"type": "item", "name": 5, "weight": "3", "functions": [
                {"function": "enchant_randomly", "treasure": 1},
                {"function": "set_count", "count": {"min": "a", "max": 2}},
                {"function": "enchant_book_for_trading", "enchantments": [{"name": "sharpness", "min": 1.5}]}]}]}]}"#;

#[test]
fn a_member_of_the_wrong_json_type_is_warned_at_information() {
    let table = load(WRONG_TYPES);
    assert_eq!(
        wrong_types(&table),
        [
            "pools/0/rolls",
            "pools/0/conditions/0/chance",
            "pools/0/tiers/bonus_chance",
            "pools/0/entries/0/weight",
            "pools/0/entries/0/name",
            "pools/0/entries/0/functions/0/treasure",
            "pools/0/entries/0/functions/1/count/min",
            "pools/0/entries/0/functions/2/enchantments/0/min",
        ]
    );
}

#[test]
fn a_member_of_the_wrong_json_type_is_read_as_absent() {
    let table = load(WRONG_TYPES);
    let pool = &table.pools.as_deref().unwrap()[0];
    assert_eq!(pool.rolls, None);
    assert_eq!(pool.tiers.as_ref().unwrap().bonus_chance, None);
    assert_eq!(
        pool.conditions.as_deref().unwrap()[0].kind,
        ConditionKind::RandomChance { chance: None }
    );
    let entry = &pool.entries()[0];
    assert_eq!(entry.weight, None);
    let EntryKind::Item { name, functions } = &entry.kind else {
        panic!("an item entry");
    };
    assert_eq!(*name, None);
    let functions = functions.as_deref().unwrap();
    assert_eq!(
        functions[0].kind,
        FunctionKind::EnchantRandomly { treasure: None }
    );
    assert_eq!(
        functions[1].kind,
        FunctionKind::SetCount {
            count: Some(RandomValueBounds::Range {
                min: None,
                max: Some(2.0)
            })
        }
    );
    let FunctionKind::EnchantBookForTrading { enchantments, .. } = &functions[2].kind else {
        panic!("not enchant_book_for_trading");
    };
    assert_eq!(
        enchantments.as_deref().unwrap(),
        [EnchantOption {
            name: "sharpness".to_owned(),
            min: None,
            max: None,
            extra: UnknownMembers::default(),
        }]
    );
}

#[test]
fn a_member_of_the_wrong_json_type_is_not_written_back() {
    let table = load(WRONG_TYPES);
    let written = table.to_json().unwrap();
    for gone in ["\"2\"", "\"3\"", "\"a\"", "null", "1.5", "true"] {
        assert!(!written.contains(gone), "{gone} written:\n{written}");
    }
}
