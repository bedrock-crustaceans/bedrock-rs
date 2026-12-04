//! The members of the two documents and what they read into.

use bedrock_addon_core::id::{AimAssistCategoryId, AimAssistPresetId, BlockId, EntityId, ItemId};
use bedrock_addon_family_aim_assist::{
    AimAssistCategories, AimAssistCategory, AimAssistPreset, ExclusionSettings, Priorities,
};

use crate::common::*;

/// A 1.21.120 preset with only `exclusion_settings.blocks`, empty.
fn preset_with_empty_blocks() -> bedrock_addon_core::document::Document<AimAssistPreset> {
    loads(preset(&preset_json(
        "1.21.120",
        r#""identifier": "test:p", "exclusion_settings": {"blocks": []}"#,
    )))
}

/// The pairs of a priority map.
fn pairs(map: Option<&indexmap::IndexMap<String, i32>>) -> Vec<(String, i32)> {
    map.unwrap().iter().map(|(k, v)| (k.clone(), *v)).collect()
}

/// A categories document with a category that has every member and one that has none.
fn full_and_bare_categories() -> String {
    categories_json(
        "1.21.50",
        &format!(
            "{}, {}",
            category(
                "test:full",
                r#""entities": {"minecraft:pig": 60, "minecraft:cow": 0},
                "blocks": {"minecraft:stone": 100}, "block_tags": {"wood": 5},
                "entity_type_families": {"monster": 90},
                "entity_default": 30, "block_default": 20"#
            ),
            category("test:bare", "")
        ),
    )
}

#[test]
fn a_1_21_120_preset_is_read_as_written() {
    let document = loads(preset(&preset_json(
        "1.21.120",
        r#""identifier": "test:p",
        "exclusion_settings": {"blocks": ["minecraft:stone"], "entities": ["minecraft:pig"],
            "block_tags": ["wood"], "entity_type_families": ["monster", "undead"]},
        "hand_settings": "test:empty_hand""#,
    )));
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    assert!(!document.version().upgraded);
    let mut expected = AimAssistPreset::new(AimAssistPresetId::parse("test:p"));
    expected.exclusion_settings = Some(ExclusionSettings {
        blocks: Some(vec![BlockId::parse("minecraft:stone")]),
        entities: Some(vec![EntityId::parse("minecraft:pig")]),
        block_tags: Some(strings(&["wood"])),
        entity_type_families: Some(strings(&["monster", "undead"])),
    });
    expected.hand_settings = Some(AimAssistCategoryId::parse("test:empty_hand"));
    assert_eq!(document.value(), &expected);
}

#[test]
fn absent_exclusion_members_stay_absent() {
    let bare = preset_with_empty_blocks();
    let settings = bare.exclusion_settings.as_ref().unwrap();
    assert_eq!(settings.blocks, Some(Vec::new()));
    assert_eq!(
        (settings.entities.as_ref(), settings.block_tags.as_ref()),
        (None, None)
    );
}

#[test]
fn the_run_time_defaults_are_the_accessors_never_the_documents() {
    let bare = preset_with_empty_blocks();
    assert_eq!(bare.default_item_settings, None);
    assert_eq!(bare.default_item_settings().as_str(), "minecraft:default");
    assert_eq!(bare.hand_settings().as_str(), "minecraft:empty_hand");
    let named = loads(preset(&preset_json(
        "1.21.120",
        r#""identifier": "test:p", "hand_settings": "test:empty_hand""#,
    )));
    assert_eq!(named.hand_settings().as_str(), "test:empty_hand");
}

#[test]
fn reference_texts_are_kept_as_written() {
    let document = loads(preset(&preset_json(
        "1.21.120",
        r#""identifier": "test:p", "item_settings": {"minecraft:WOOL:3": "test:c"},
        "liquid_targeting_list": ["minecraft:Bucket:1"],
        "exclusion_settings": {"entities": ["minecraft:pig<minecraft:entity_born>"]}"#,
    )));
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    let keys: Vec<&String> = document.item_settings.as_ref().unwrap().keys().collect();
    assert_eq!(keys, ["minecraft:WOOL:3"]);
    assert_eq!(
        document.liquid_targeting_list.as_ref().unwrap()[0].as_str(),
        "minecraft:Bucket:1"
    );
    let entities = document
        .exclusion_settings
        .as_ref()
        .unwrap()
        .entities
        .as_ref()
        .unwrap();
    assert_eq!(entities[0].as_str(), "minecraft:pig<minecraft:entity_born>");
}

#[test]
fn every_member_of_a_preset_reads_into_its_field() {
    // The member table and the struct agree key for key: a document with every member equals the
    // value built by hand.
    let document = loads(preset(&preset_json(
        "1.21.120",
        r#""identifier": "test:all",
        "exclusion_settings": {"blocks": ["minecraft:stone"], "entities": ["minecraft:pig"],
            "block_tags": ["wood"], "entity_type_families": ["monster"]},
        "liquid_targeting_list": ["minecraft:bucket"],
        "item_settings": {"minecraft:bow": "test:ranged"},
        "default_item_settings": "test:default", "hand_settings": "test:hand""#,
    )));
    let mut expected = AimAssistPreset::new(AimAssistPresetId::parse("test:all"));
    expected.exclusion_settings = Some(ExclusionSettings {
        blocks: Some(vec![BlockId::parse("minecraft:stone")]),
        entities: Some(vec![EntityId::parse("minecraft:pig")]),
        block_tags: Some(strings(&["wood"])),
        entity_type_families: Some(strings(&["monster"])),
    });
    expected.liquid_targeting_list = Some(vec![ItemId::parse("minecraft:bucket")]);
    expected.item_settings = Some(
        [(
            "minecraft:bow".to_owned(),
            AimAssistCategoryId::parse("test:ranged"),
        )]
        .into_iter()
        .collect(),
    );
    expected.default_item_settings = Some(AimAssistCategoryId::parse("test:default"));
    expected.hand_settings = Some(AimAssistCategoryId::parse("test:hand"));
    assert_eq!(document.value(), &expected);
}

#[test]
fn every_member_of_a_category_reads_into_its_field() {
    let map = |key: &str, value: i32| {
        Some(
            [(key.to_owned(), value)]
                .into_iter()
                .collect::<indexmap::IndexMap<_, _>>(),
        )
    };
    let document = loads(categories(&categories_json(
        "1.21.50",
        &category(
            "test:all",
            r#""entities": {"minecraft:pig": 60}, "blocks": {"minecraft:stone": 50},
            "block_tags": {"wood": 40}, "entity_type_families": {"monster": 30},
            "entity_default": 20, "block_default": 10"#,
        ),
    )));
    assert_eq!(
        document.value(),
        &AimAssistCategories {
            categories: vec![AimAssistCategory::new(
                AimAssistCategoryId::parse("test:all"),
                Priorities {
                    entities: map("minecraft:pig", 60),
                    blocks: map("minecraft:stone", 50),
                    block_tags: map("wood", 40),
                    entity_type_families: map("monster", 30),
                    entity_default: Some(20),
                    block_default: Some(10),
                }
            )],
        }
    );
}

#[test]
fn a_category_keeps_its_priorities_in_the_order_written() {
    let document = loads(categories(&full_and_bare_categories()));
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    let full = &document.categories[0];
    assert_eq!(full.name.as_str(), "test:full");
    assert_eq!(
        pairs(full.priorities.entities.as_ref()),
        [
            ("minecraft:pig".to_owned(), 60),
            ("minecraft:cow".to_owned(), 0)
        ]
    );
    assert_eq!(
        pairs(full.priorities.blocks.as_ref()),
        [("minecraft:stone".to_owned(), 100)]
    );
    assert_eq!(
        pairs(full.priorities.block_tags.as_ref()),
        [("wood".to_owned(), 5)]
    );
    assert_eq!(
        pairs(full.priorities.entity_type_families.as_ref()),
        [("monster".to_owned(), 90)]
    );
    assert_eq!(
        (
            full.priorities.entity_default(),
            full.priorities.block_default()
        ),
        (30, 20)
    );
}

#[test]
fn a_category_without_defaults_has_none_and_the_game_uses_1() {
    let document = loads(categories(&full_and_bare_categories()));
    let bare = &document.categories[1];
    assert_eq!(
        (
            bare.priorities.entity_default,
            bare.priorities.block_default
        ),
        (None, None)
    );
    assert_eq!(
        (
            bare.priorities.entity_default(),
            bare.priorities.block_default()
        ),
        (1, 1)
    );
    assert_eq!(bare.priorities.entities, None);
}
