//! Reading loot functions: their names and every parameter of each kind.

use crate::common::{
    ALL_FUNCTIONS, at_least, cx_at, findings, functions, load, load_fixture, load_in, range,
    with_functions,
};
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::id::{EntityId, LootTablePath};
use bedrock_addon_core::shared::RangeForm;
use bedrock_addon_family_loot::{
    BannerPattern, BannerType, EnchantOption, EntryKind, FunctionKind, ItemColor, ItemData,
    ItemDataKind, LootFunction, RandomValueBounds, SpecificEnchant, StewEffect,
};
use bedrock_addon_json::UnknownMembers;

fn kinds(functions: Vec<LootFunction>) -> Vec<FunctionKind> {
    functions.into_iter().map(|f| f.kind).collect()
}

/// What `ALL_FUNCTIONS` reads as up to `explosion_decay`, in order.
fn earlier_function_kinds() -> Vec<FunctionKind> {
    vec![
        FunctionKind::SetCount {
            count: Some(RandomValueBounds::Exact(3.0)),
        },
        FunctionKind::SetData(ItemData {
            data: Some(RandomValueBounds::new(1.0, 2.0)),
            values: None,
        }),
        FunctionKind::SetDamage {
            damage: Some(RandomValueBounds::Exact(0.5)),
        },
        FunctionKind::LootingEnchant {
            count: Some(RandomValueBounds::new(0.0, 1.0)),
        },
        FunctionKind::EnchantWithLevels {
            levels: Some(RandomValueBounds::Exact(30.0)),
            treasure: Some(true),
        },
        FunctionKind::EnchantBookForTrading {
            base_cost: Some(1),
            per_level_cost: Some(2),
            base_random_cost: Some(3),
            per_level_random_cost: Some(4),
            enchantments: Some(vec![EnchantOption {
                name: "sharpness".to_owned(),
                min: Some(1),
                max: Some(5),
                extra: UnknownMembers::default(),
            }]),
        },
        FunctionKind::EnchantRandomly {
            treasure: Some(false),
        },
        FunctionKind::FurnaceSmelt,
        FunctionKind::SetDataFromColorIndex,
        FunctionKind::EnchantRandomGear { chance: Some(0.25) },
        FunctionKind::RandomAuxValue(ItemData {
            data: None,
            values: Some(RandomValueBounds::new(0.0, 6.0)),
        }),
        FunctionKind::RandomBlockState {
            block_state: Some("age".to_owned()),
            values: Some(RandomValueBounds::new(0.0, 7.0)),
        },
        FunctionKind::RandomDye,
        FunctionKind::ExplorationMap {
            destination: Some("buriedtreasure".to_owned()),
        },
        FunctionKind::SetBannerDetails {
            banner_type: Some(BannerType::Default),
            base_color: Some(ItemColor::Red),
            patterns: Some(vec![BannerPattern {
                pattern: "bo".to_owned(),
                color: Some(ItemColor::Blue),
                extra: UnknownMembers::default(),
            }]),
        },
    ]
}

/// What `ALL_FUNCTIONS` reads as from `explosion_decay` on, in order.
fn later_function_kinds() -> Vec<FunctionKind> {
    vec![
        FunctionKind::ExplosionDecay,
        FunctionKind::SetName {
            name: Some("Excalibur".to_owned()),
        },
        FunctionKind::SetLore {
            lore: Some(vec!["one".to_owned(), "two".to_owned()]),
        },
        FunctionKind::SpecificEnchants {
            enchants: Some(vec![
                SpecificEnchant::new("sharpness"),
                SpecificEnchant {
                    id: "unbreaking".to_owned(),
                    level: Some(range(1, 3, RangeForm::Array)),
                    extra: UnknownMembers::default(),
                },
            ]),
        },
        FunctionKind::FillContainer {
            loot_table: Some(LootTablePath::new("loot_tables/chests/x.json").unwrap()),
        },
        FunctionKind::SetActorId {
            id: Some(EntityId::new("minecraft:pig").unwrap()),
        },
        FunctionKind::SetBookContents {
            author: Some("a".to_owned()),
            title: Some("t".to_owned()),
            pages: Some(vec!["p1".to_owned(), "p2".to_owned()]),
        },
        FunctionKind::SetStewEffect {
            effects: Some(vec![StewEffect {
                id: Some(3),
                extra: UnknownMembers::default(),
            }]),
        },
        FunctionKind::SetOminousBottleAmplifier {
            amplifier: Some(RandomValueBounds::new(0.0, 4.0)),
        },
        FunctionKind::SetArmorTrim {
            material: Some("copper".to_owned()),
            pattern: Some("bolt".to_owned()),
        },
        FunctionKind::SetPotion {
            id: Some("healing".to_owned()),
        },
    ]
}

/// The functions of the table's one item entry, which must load clean.
fn read_functions(text: &str) -> Vec<LootFunction> {
    let table = load(text);
    assert!(
        at_least(&table, Severity::Info).is_empty(),
        "{:?}",
        table.diagnostics()
    );
    let pools = table.pools.as_deref().unwrap();
    match &pools[0].entries()[0].kind {
        EntryKind::Item { functions, .. } => functions.clone().unwrap(),
        other => panic!("not an item: {other:?}"),
    }
}

/// The parameters of the two `random_aux_value` functions of `random_aux_value_alias.json`.
fn random_aux_values() -> Vec<ItemData> {
    functions(&load_fixture("random_aux_value_alias.json"))
        .iter()
        .map(|f| match &f.kind {
            FunctionKind::RandomAuxValue(data) => data.clone(),
            other => panic!("not random_aux_value: {other:?}"),
        })
        .collect()
}

#[test]
fn random_aux_value_loads_without_findings() {
    let table = load_fixture("random_aux_value_alias.json");
    assert!(findings(&table).is_empty(), "{:?}", findings(&table));
}

#[test]
fn random_aux_value_reads_values_as_a_random_range() {
    let data = random_aux_values();
    assert_eq!(data[0].kind(), ItemDataKind::RandomAuxValue);
    assert_eq!((data[0].range().min(), data[0].range().max()), (0.0, 15.0));
}

#[test]
fn random_aux_value_reads_data_as_set_data_does() {
    let data = random_aux_values();
    assert_eq!(data[1].kind(), ItemDataKind::SetItemData);
    assert_eq!((data[1].range().min(), data[1].range().max()), (3.0, 3.0));
}

#[test]
fn every_function_reads_its_parameters() {
    let text = with_functions(ALL_FUNCTIONS);
    let mut expected = earlier_function_kinds();
    expected.extend(later_function_kinds());
    assert_eq!(kinds(read_functions(&text)), expected);
}

/// What a `carry_over_block_entity_data` function with `member` set to the JSON `value` reads
/// as, and how many findings it raises.
fn carry_over_with(member: &str, value: &str) -> (FunctionKind, usize) {
    let table = load_in(
        &with_functions(&format!(
            r#"{{"function": "carry_over_block_entity_data", "{member}": {value}}}"#
        )),
        &cx_at(1, 26, 70, true),
    )
    .unwrap();
    (functions(&table)[0].kind.clone(), findings(&table).len())
}

#[test]
fn carry_over_reads_a_bool_of_either_value() {
    for (value, expected) in [("true", Some(true)), ("false", Some(false))] {
        assert_eq!(
            carry_over_with("dynamic_properties", value),
            (
                FunctionKind::CarryOverBlockEntityData {
                    dynamic_properties: expected,
                    entity_storage: None
                },
                0
            )
        );
        assert_eq!(
            carry_over_with("entity_storage", value),
            (
                FunctionKind::CarryOverBlockEntityData {
                    dynamic_properties: None,
                    entity_storage: expected
                },
                0
            )
        );
    }
}

#[test]
fn carry_over_reads_a_flag_that_is_no_bool_as_absent_with_one_finding() {
    for member in ["dynamic_properties", "entity_storage"] {
        for value in ["1", "null", "\"true\""] {
            assert_eq!(
                carry_over_with(member, value),
                (
                    FunctionKind::CarryOverBlockEntityData {
                        dynamic_properties: None,
                        entity_storage: None
                    },
                    1
                ),
                "{member}: {value}"
            );
        }
    }
}

/// The parameters of each `set_data` or `random_aux_value` function of `list`.
fn item_data(list: &str) -> Vec<ItemData> {
    functions(&load(&with_functions(list)))
        .into_iter()
        .map(|f| match f.kind {
            FunctionKind::SetData(data) | FunctionKind::RandomAuxValue(data) => data,
            other => panic!("{other:?}"),
        })
        .collect()
}

#[test]
fn set_data_prefers_data_over_values() {
    let data = item_data(r#"{"function": "set_data", "data": 1, "values": {"min": 5, "max": 6}}"#);
    assert_eq!(data[0].kind(), ItemDataKind::SetItemData);
    assert_eq!(data[0].range(), RandomValueBounds::Exact(1.0));
}

#[test]
fn set_data_with_values_alone_is_a_random_aux_value() {
    let data = item_data(r#"{"function": "set_data", "values": 2}"#);
    assert_eq!(data[0].kind(), ItemDataKind::RandomAuxValue);
    assert_eq!(data[0].range(), RandomValueBounds::Exact(2.0));
}

#[test]
fn a_function_name_keeps_its_namespace_up_to_the_last_colon() {
    let table = load(&with_functions(
        r#"{"function": "a:b:furnace_smelt"}, {"function": ":furnace_smelt"},
           {"function": "furnace_smelt:"}, {"function": "foo:set_counts"},
           {}, {"function": 7}, {"function": "Furnace_Smelt"}"#,
    ));
    let kept = functions(&table);
    assert_eq!(kept.len(), 2);
    assert_eq!(kept[0].namespace.as_deref(), Some("a:b:"));
    assert_eq!(kept[1].namespace.as_deref(), Some(":"));
    assert_eq!(kept[1].function_name(), ":furnace_smelt");
}

#[test]
fn a_function_name_loses_everything_up_to_the_last_colon() {
    let table = load_fixture("function_namespace.json");
    let functions = functions(&table);
    assert_eq!(functions.len(), 3);
    let count = FunctionKind::SetCount {
        count: Some(RandomValueBounds::Exact(2.0)),
    };
    assert!(functions.iter().all(|f| f.kind == count));
    let namespaces: Vec<Option<&str>> = functions.iter().map(|f| f.namespace.as_deref()).collect();
    assert_eq!(namespaces, [None, Some("minecraft:"), Some("foo:bar:")]);
    assert_eq!(functions[2].function_name(), "foo:bar:set_count");
}

#[test]
fn a_function_built_in_code_is_named_for_its_kind() {
    // The namespace vanilla strips is kept as written for write-back; a function built in code
    // has none.
    let function = LootFunction::new(FunctionKind::ExplosionDecay);
    assert_eq!(function.function_name(), "explosion_decay");
}
