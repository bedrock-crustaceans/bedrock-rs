//! Reading loot conditions: every parameter of each kind.

use crate::common::{ALL_CONDITIONS, at_least, load, load_fixture, range};
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::id::{EntityId, ItemId};
use bedrock_addon_core::shared::{IntRange, RangeForm};
use bedrock_addon_family_loot::{ConditionKind, LootCondition, ToolEnchantment};
use bedrock_addon_json::UnknownMembers;

/// The conditions of the table's one pool.
fn read_conditions(conditions: &str) -> Vec<LootCondition> {
    let text = format!(
        r#"{{"pools": [{{"rolls": 1, "conditions": [{conditions}], "entries": [{{"type": "empty"}}]}}]}}"#
    );
    let table = load(&text);
    assert!(
        at_least(&table, Severity::Info).is_empty(),
        "{:?}",
        table.diagnostics()
    );
    table.pools.as_deref().unwrap()[0]
        .conditions
        .clone()
        .unwrap()
}

#[test]
fn random_difficulty_chance_defaults_each_difficulty_to_default_chance() {
    let table = load_fixture("difficulty_chance.json");
    let condition = &table.pools.as_deref().unwrap()[0]
        .conditions
        .as_deref()
        .unwrap()[0];
    assert_eq!(
        condition.kind.difficulty_chances(),
        Some([0.5, 0.5, 0.5, 1.0])
    );
}

#[test]
fn every_condition_reads_its_parameters() {
    let read = read_conditions(ALL_CONDITIONS);
    let entity = |id: &str| Some(EntityId::new(id).unwrap());
    let mut levels = IntRange::new(1, 0, RangeForm::RangeMinMax);
    levels.missing_max = true;
    let expected = vec![
        ConditionKind::KilledByPlayer,
        ConditionKind::KilledByPlayerOrPets,
        ConditionKind::KilledByEntity {
            entity_type: entity("minecraft:skeleton"),
        },
        ConditionKind::EntityKilled {
            entity_type: entity("minecraft:slime"),
        },
        ConditionKind::RandomChance { chance: Some(0.5) },
        ConditionKind::RandomDifficultyChance {
            default_chance: Some(0.5),
            peaceful: Some(0.0),
            easy: Some(0.1),
            normal: Some(0.2),
            hard: Some(0.8),
        },
        ConditionKind::RandomChanceWithLooting {
            chance: Some(0.025),
            looting_multiplier: Some(0.01),
        },
        ConditionKind::RandomRegionalDifficultyChance {
            max_chance: Some(0.15),
        },
        ConditionKind::HasMarkVariant { value: Some(-1) },
        ConditionKind::HasVariant { value: Some(2) },
        ConditionKind::MatchTool {
            item: Some(ItemId::new("minecraft:shears").unwrap()),
            count: Some(range(1, 2, RangeForm::RangeMinMax)),
            durability: Some(range(5, 5, RangeForm::Scalar)),
            enchantments: Some(vec![ToolEnchantment {
                enchantment: Some("silk_touch".to_owned()),
                levels: Some(levels),
                extra: UnknownMembers::default(),
            }]),
            filter_any: Some(vec!["minecraft:is_pickaxe".to_owned()]),
            filter_all: Some(vec!["minecraft:is_tool".to_owned()]),
            filter_none: Some(vec!["minecraft:is_axe".to_owned()]),
        },
        ConditionKind::DamagedByEntity {
            entity_type: entity("minecraft:fireball"),
        },
        ConditionKind::PassengerOfEntity {
            entity_type: entity("minecraft:chicken"),
        },
        ConditionKind::IsBaby,
        ConditionKind::HasProperty {
            domain: Some("minecraft:p".to_owned()),
        },
        ConditionKind::BoolProperty {
            domain: Some("minecraft:has_flower".to_owned()),
            value: Some(true),
        },
        ConditionKind::IntProperty {
            domain: Some("minecraft:i".to_owned()),
            value: Some(3),
        },
        ConditionKind::FloatProperty {
            domain: Some("minecraft:f".to_owned()),
            value: Some(0.5),
        },
        ConditionKind::EnumProperty {
            domain: Some("minecraft:e".to_owned()),
            value: Some("red".to_owned()),
        },
        ConditionKind::BiomeHasTag {
            tag: Some("overworld".to_owned()),
        },
    ];
    let read: Vec<ConditionKind> = read.into_iter().map(|c| c.kind).collect();
    assert_eq!(read, expected);
}

/// A `random_difficulty_chance` condition with the given chances.
fn difficulty(
    default_chance: Option<f32>,
    peaceful: Option<f32>,
    easy: Option<f32>,
    normal: Option<f32>,
    hard: Option<f32>,
) -> ConditionKind {
    ConditionKind::RandomDifficultyChance {
        default_chance,
        peaceful,
        easy,
        normal,
        hard,
    }
}

#[test]
fn a_difficulty_without_a_chance_takes_the_default_chance() {
    assert_eq!(
        difficulty(Some(0.5), Some(0.1), None, None, None).difficulty_chances(),
        Some([0.1, 0.5, 0.5, 0.5])
    );
    assert_eq!(
        difficulty(Some(0.5), None, Some(0.2), None, None).difficulty_chances(),
        Some([0.5, 0.2, 0.5, 0.5])
    );
    assert_eq!(
        difficulty(Some(0.5), None, None, Some(0.3), None).difficulty_chances(),
        Some([0.5, 0.5, 0.3, 0.5])
    );
}

#[test]
fn without_a_default_chance_a_difficulty_without_a_chance_is_zero() {
    assert_eq!(
        difficulty(None, None, None, None, None).difficulty_chances(),
        Some([0.0; 4])
    );
    assert_eq!(
        difficulty(None, None, None, None, Some(0.4)).difficulty_chances(),
        Some([0.0, 0.0, 0.0, 0.4])
    );
}

#[test]
fn a_condition_that_is_not_a_difficulty_chance_has_no_difficulty_chances() {
    assert_eq!(ConditionKind::IsBaby.difficulty_chances(), None);
}
