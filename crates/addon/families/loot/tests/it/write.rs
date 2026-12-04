//! Writing a table back: round trips, the written shape, and what is never written.

use crate::common::{
    ALL_CONDITIONS, ALL_FUNCTIONS, at_least, conditions, cx_at, findings, fixture, functions, load,
    load_fixture, load_in, with_conditions, with_functions,
};
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Content;
use bedrock_addon_family_loot::{
    BannerPattern, BannerType, ConditionKind, EnchantOption, Entry, EntryKind, FunctionKind,
    ItemColor, ItemData, LootCondition, LootFunction, LootTable, Pool, RandomValueBounds,
    StewEffect, ToolEnchantment,
};
use bedrock_addon_json::{EncodeError, UnknownMembers, Unrepresentable};

/// Writes `table`, requires the text to read back to the same value, and requires a second
/// write to give the same text. Returns the text.
fn round_trip(table: &LootTable) -> String {
    let written = table.to_json().unwrap();
    let again = load(&written);
    assert_eq!(
        again.value(),
        table,
        "the written text reads back to another value:\n{written}"
    );
    assert_eq!(again.to_json().unwrap(), written, "a rewrite differs");
    written
}

#[test]
fn every_fixture_that_loads_round_trips_value_for_value() {
    let mut count = 0;
    for entry in std::fs::read_dir(super::common::fixtures()).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "json") {
            continue;
        }
        let name = path.file_name().unwrap().to_str().unwrap().to_owned();
        let text = String::from_utf8(fixture(&name)).unwrap();
        let Ok(table) = super::common::load_in(&text, &super::common::cx()) else {
            continue;
        };
        round_trip(&table);
        count += 1;
    }
    assert!(count >= 20, "{count} fixtures round-tripped");
}

#[test]
fn the_zombie_table_round_trips() {
    round_trip(&load_fixture("pools_only.json").value().clone());
}

#[test]
fn floats_are_written_in_their_shortest_form_as_reals() {
    // `rolls` is a `RandomValueBounds`, written as a real.
    let written = round_trip(&load_fixture("pools_only.json").value().clone());
    assert!(written.contains(r#""chance": 0.025"#), "{written}");
    assert!(
        written.contains(r#""looting_multiplier": 0.01"#),
        "{written}"
    );
    assert!(written.contains(r#""rolls": 1.0"#), "{written}");
    assert!(written.contains(r#""weight": 1"#), "{written}");
}

#[test]
fn members_the_document_did_not_write_are_not_written() {
    let table =
        load(r#"{"pools": [{"rolls": 1, "entries": [{"type": "item"}, {"type": "empty"}]}]}"#);
    let written = round_trip(&table);
    for absent in [
        "weight",
        "quality",
        "conditions",
        "functions",
        "name",
        "bonus_rolls",
        "tiers",
    ] {
        assert!(
            !written.contains(absent),
            "{absent} was written:\n{written}"
        );
    }
}

#[test]
fn empty_members_keep_their_presence() {
    let table = load(
        r#"{"pools": [{"rolls": 1, "conditions": [], "tiers": {}, "entries": [
            {"type": "item", "name": "minecraft:stick", "functions": [], "pools": []}]}]}"#,
    );
    let written = round_trip(&table);
    assert!(written.contains(r#""conditions": []"#), "{written}");
    assert!(written.contains(r#""functions": []"#), "{written}");
    assert!(written.contains(r#""pools": []"#), "{written}");
    assert!(written.contains(r#""tiers": {}"#), "{written}");
}

#[test]
fn unknown_members_are_kept_at_their_level() {
    let table = load(
        r#"{"type": "minecraft:chest", "format_version": "1.8.0", "pools": [{"rolls": 1, "entries": [
            {"type": "item", "name": "minecraft:wool", "aux_val": 17,
             "functions": [{"function": "minecraft:set_count", "count": 2, "add": false}]}]}]}"#,
    );
    let written = round_trip(&table);
    assert!(written.contains(r#""aux_val": 17"#), "{written}");
    assert!(written.contains(r#""add": false"#), "{written}");
    assert!(
        written.contains(r#""format_version": "1.8.0""#),
        "{written}"
    );
    assert!(
        written.contains(r#""type": "minecraft:chest""#),
        "{written}"
    );
    assert!(
        written.contains(r#""function": "minecraft:set_count""#),
        "{written}"
    );
}

/// A table built in code: banners, a data function, a difficulty condition and an empty entry.
fn table_built_in_code() -> LootTable {
    let mut pool = Pool {
        rolls: Some(RandomValueBounds::new(1.0, 3.0)),
        ..Pool::default()
    };
    let mut item = Entry::new(EntryKind::Item {
        name: Some(bedrock_addon_core::id::ItemId::new("minecraft:white_banner").unwrap()),
        functions: Some(vec![
            LootFunction::new(FunctionKind::SetData(ItemData {
                data: Some(RandomValueBounds::Exact(15.0)),
                values: None,
            })),
            LootFunction::new(FunctionKind::SetBannerDetails {
                banner_type: Some(BannerType::IllagerCaptain),
                base_color: Some(ItemColor::LightBlue),
                patterns: None,
            }),
            LootFunction::new(FunctionKind::SetBannerDetails {
                banner_type: None,
                base_color: None,
                patterns: Some(vec![BannerPattern {
                    pattern: "bo".to_owned(),
                    color: Some(ItemColor::Black),
                    extra: UnknownMembers::default(),
                }]),
            }),
        ]),
    });
    item.weight = Some(3);
    item.conditions = Some(vec![LootCondition::new(
        ConditionKind::RandomDifficultyChance {
            default_chance: Some(0.5),
            peaceful: None,
            easy: None,
            normal: None,
            hard: Some(1.0),
        },
    )]);
    pool.entries = Some(vec![item, Entry::new(EntryKind::Empty)]);
    LootTable {
        pools: Some(vec![pool]),
        ..LootTable::default()
    }
}

#[test]
fn a_table_built_in_code_is_written_and_read_back() {
    round_trip(&table_built_in_code());
}

#[test]
fn banner_types_and_colours_built_in_code_are_written_by_name() {
    let written = round_trip(&table_built_in_code());
    assert!(
        written.contains(r#""type": "illager_captain""#),
        "{written}"
    );
    assert!(
        written.contains(r#""base_color": "light_blue""#),
        "{written}"
    );
}

/// Requires the table of `text` to be written, read back to an equal value without findings, and
/// written the same again.
fn assert_parameters_are_written_back(text: &str) {
    let table = load(text);
    let written = table.to_json().unwrap();
    let again = load(&written);
    assert!(
        at_least(&again, Severity::Info).is_empty(),
        "{:?}",
        again.diagnostics()
    );
    assert_eq!(again.value(), table.value(), "{written}");
    assert_eq!(again.to_json().unwrap(), written);
}

#[test]
fn every_function_parameter_is_written_back_under_its_own_key() {
    assert_parameters_are_written_back(&with_functions(ALL_FUNCTIONS));
}

#[test]
fn every_condition_parameter_is_written_back_under_its_own_key() {
    assert_parameters_are_written_back(&with_conditions(ALL_CONDITIONS));
}

#[test]
fn every_function_is_written_under_its_registry_name() {
    let functions = [
        "set_count",
        "set_data",
        "set_damage",
        "looting_enchant",
        "enchant_with_levels",
        "enchant_book_for_trading",
        "enchant_randomly",
        "furnace_smelt",
        "set_data_from_color_index",
        "enchant_random_gear",
        "random_aux_value",
        "random_block_state",
        "random_dye",
        "exploration_map",
        "set_banner_details",
        "explosion_decay",
        "set_name",
        "set_lore",
        "specific_enchants",
        "fill_container",
        "set_actor_id",
        "set_book_contents",
        "set_stew_effect",
        "set_ominous_bottle_amplifier",
        "set_armor_trim",
        "set_potion",
        "carry_over_block_entity_data",
    ];
    let list: Vec<String> = functions
        .iter()
        .map(|name| format!(r#"{{"function": "{name}", "data": 1}}"#))
        .collect();
    let table = load_in(&with_functions(&list.join(", ")), &cx_at(1, 26, 50, true)).unwrap();
    let read: Vec<&str> = self::functions(&table)
        .iter()
        .map(|f| f.kind.name())
        .collect::<Vec<_>>();
    assert_eq!(read, functions);
    let written = table.to_json().unwrap();
    for name in functions {
        assert!(
            written.contains(&format!(r#""function": "{name}""#)),
            "{name}"
        );
    }
}

#[test]
fn every_condition_is_written_under_its_registry_name() {
    let conditions = [
        "killed_by_player",
        "killed_by_player_or_pets",
        "killed_by_entity",
        "entity_killed",
        "random_chance",
        "random_difficulty_chance",
        "random_chance_with_looting",
        "random_regional_difficulty_chance",
        "has_mark_variant",
        "has_variant",
        "match_tool",
        "damaged_by_entity",
        "passenger_of_entity",
        "is_baby",
        "has_property",
        "bool_property",
        "int_property",
        "float_property",
        "enum_property",
        "biome_has_tag",
    ];
    let list: Vec<String> = conditions
        .iter()
        .map(|name| format!(r#"{{"condition": "{name}"}}"#))
        .collect();
    let table = load(&with_conditions(&list.join(", ")));
    assert!(findings(&table).is_empty(), "{:?}", findings(&table));
    let read: Vec<&str> = self::conditions(&table)
        .iter()
        .map(ConditionKind::name)
        .collect();
    assert_eq!(read, conditions);
    let written = table.to_json().unwrap();
    for name in conditions {
        assert!(
            written.contains(&format!(r#""condition": "{name}""#)),
            "{name}"
        );
    }
    assert_eq!(load(&written).value(), table.value());
}

/// A table whose one `random_chance` condition has the chance `x`.
fn chance_table(x: f32) -> LootTable {
    LootTable {
        pools: Some(vec![Pool {
            rolls: Some(RandomValueBounds::Exact(1.0)),
            conditions: Some(vec![LootCondition::new(ConditionKind::RandomChance {
                chance: Some(x),
            })]),
            ..Pool::default()
        }]),
        ..LootTable::default()
    }
}

#[test]
fn a_number_without_a_json_form_is_not_written() {
    for (x, expected) in [
        (f32::NAN, Unrepresentable::NaN),
        (f32::INFINITY, Unrepresentable::Infinity),
        (f32::NEG_INFINITY, Unrepresentable::NegativeInfinity),
    ] {
        let EncodeError::NotRepresentable { at, what } = chance_table(x).to_json().unwrap_err()
        else {
            panic!("another error");
        };
        assert_eq!(what, expected);
        assert_eq!(at.to_string(), "pools/0/conditions/0/chance");
    }
}

#[test]
fn the_largest_finite_numbers_are_written() {
    assert!(chance_table(f32::MAX).to_json().is_ok());
    assert!(chance_table(f32::MIN).to_json().is_ok());
}

#[test]
fn every_member_of_every_nested_object_is_written_back() {
    // Each optional member on its own level: written when held, and read back equal.
    let table = LootTable {
        pools: Some(vec![Pool {
            conditions: Some(vec![LootCondition::new(ConditionKind::MatchTool {
                item: None,
                count: None,
                durability: None,
                enchantments: Some(vec![ToolEnchantment {
                    enchantment: Some("silk_touch".to_owned()),
                    levels: None,
                    extra: UnknownMembers::default(),
                }]),
                filter_any: None,
                filter_all: Some(vec!["minecraft:is_tool".to_owned()]),
                filter_none: None,
            })]),
            entries: Some(vec![Entry::new(EntryKind::Item {
                name: None,
                functions: Some(vec![
                    LootFunction::new(FunctionKind::SetStewEffect {
                        effects: Some(vec![StewEffect {
                            id: Some(3),
                            extra: UnknownMembers::default(),
                        }]),
                    }),
                    LootFunction::new(FunctionKind::EnchantBookForTrading {
                        base_cost: None,
                        per_level_cost: Some(1),
                        base_random_cost: None,
                        per_level_random_cost: Some(2),
                        enchantments: Some(vec![EnchantOption {
                            name: "mending".to_owned(),
                            min: None,
                            max: Some(1),
                            extra: UnknownMembers::default(),
                        }]),
                    }),
                ]),
            })]),
            ..Pool::default()
        }]),
        ..LootTable::default()
    };
    let written = table.to_json().unwrap();
    let again = load(&written);
    assert_eq!(*again.value(), table, "{written}");
    for key in [
        "\"min\"",
        "\"base_cost\"",
        "\"levels\"",
        "match_tool_filter_any",
        "\"name\": null",
    ] {
        assert!(!written.contains(key), "{key} written:\n{written}");
    }
}

#[test]
fn a_specific_enchant_with_another_member_and_no_level_is_written_as_an_object() {
    let table = load(&with_functions(
        r#"{"function": "specific_enchants", "enchants": [{"id": "mending", "note": "y"}]}"#,
    ));
    let written = table.to_json().unwrap();
    assert!(written.contains(r#""note": "y""#), "{written}");
    assert!(written.contains(r#""id": "mending""#), "{written}");
    assert!(!written.contains("level"), "{written}");
    assert_eq!(load(&written).value(), table.value());
}

#[test]
fn a_bound_without_a_json_form_is_not_written() {
    for bounds in [
        RandomValueBounds::Exact(f32::NAN),
        RandomValueBounds::Range {
            min: Some(f32::INFINITY),
            max: None,
        },
    ] {
        let table = LootTable {
            pools: Some(vec![Pool {
                rolls: Some(bounds),
                ..Pool::default()
            }]),
            ..LootTable::default()
        };
        let EncodeError::NotRepresentable { at, .. } = table.to_json().unwrap_err() else {
            panic!("another error");
        };
        assert!(at.to_string().starts_with("pools/0/rolls"), "{at}");
    }
}

#[test]
fn weight_and_quality_are_written_for_every_entry_type() {
    let table = load(
        r#"{"pools": [{"rolls": 1, "entries": [
            {"type": "item", "name": "minecraft:stick", "weight": 4, "quality": 5},
            {"type": "loot_table", "name": "a.json", "weight": 6, "quality": 7},
            {"type": "empty", "weight": 8, "quality": 9}]}]}"#,
    );
    let written = table.to_json().unwrap();
    let again = load(&written);
    let read: Vec<(Option<i32>, Option<i32>)> = again.pools.as_deref().unwrap()[0]
        .entries()
        .iter()
        .map(|e| (e.weight, e.quality))
        .collect();
    assert_eq!(
        read,
        [(Some(4), Some(5)), (Some(6), Some(7)), (Some(8), Some(9))]
    );
    assert_eq!(again.value(), table.value());
}

#[test]
fn carry_over_writes_its_parameter_back() {
    let cx = cx_at(1, 26, 50, true);
    let table = load_in(
        &with_functions(
            r#"{"function": "carry_over_block_entity_data", "dynamic_properties": true}"#,
        ),
        &cx,
    )
    .unwrap();
    let written = table.to_json().unwrap();
    assert!(
        written.contains(r#""dynamic_properties": true"#),
        "{written}"
    );
    assert_eq!(load_in(&written, &cx).unwrap().value(), table.value());
}

#[test]
fn a_null_enchantments_member_is_not_written_back() {
    let table = load(&with_functions(
        r#"{"function": "enchant_book_for_trading", "base_cost": 4, "enchantments": null}"#,
    ));
    let written = table.to_json().unwrap();
    assert!(!written.contains("enchantments"), "{written}");
    let again = load(&written);
    assert_eq!(again.value(), table.value());
    assert_eq!(again.to_json().unwrap(), written);
}

#[test]
fn a_specific_enchant_that_is_a_name_alone_is_written_as_the_name() {
    let table = load(&with_functions(
        r#"{"function": "specific_enchants", "enchants": "mending"}"#,
    ));
    let written = table.to_json().unwrap();
    assert!(
        written.contains(
            r#""enchants": [
                "mending"
              ]"#
        ),
        "{written}"
    );
}

#[test]
fn a_specific_enchant_with_a_level_is_written_as_an_object() {
    let table = load(&with_functions(
        r#"{"function": "specific_enchants", "enchants": {"id": "mending", "level": 2, "note": "x"}}"#,
    ));
    let written = table.to_json().unwrap();
    assert!(written.contains(r#""note": "x""#), "{written}");
    assert!(written.contains(r#""level": 2"#), "{written}");
    assert_eq!(load(&written).value(), table.value());
}

#[test]
fn pools_given_as_an_object_are_written_back_as_an_array() {
    let table = load(r#"{"pools": {"first": {"rolls": 1, "entries": [{"type": "empty"}]}}}"#);
    let written = table.to_json().unwrap();
    assert!(written.contains(r#""pools": ["#), "{written}");
}
