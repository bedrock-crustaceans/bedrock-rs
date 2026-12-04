//! `cast` inside one identifier space, and `Display` and `Debug`.

use bedrock_addon_core::id::{BlockId, EntityId, ItemId, Kind, SpawnRulesId, kind};

use super::common::assert_same_key;

#[test]
fn an_entity_id_casts_to_the_spawn_rules_key_of_the_same_space() {
    let entity = EntityId::new("demo:ghost").unwrap();
    let key: SpawnRulesId = entity.clone().cast();
    assert_eq!(key.as_str(), "demo:ghost");
    let back: EntityId = key.cast();
    assert_same_key(&back, &entity);
}

/// Kinds that share a space share the suffix rule, so a cast keeps the key.
#[test]
fn a_cast_entity_id_with_an_event_keys_the_spawn_rules_without_it() {
    let pig = EntityId::new("minecraft:pig<minecraft:entity_born>").unwrap();
    let key: SpawnRulesId = pig.cast();
    assert!(key.is_well_formed());
    assert_eq!(key.as_str(), "minecraft:pig<minecraft:entity_born>");
    assert_same_key(&key, &SpawnRulesId::new("minecraft:pig").unwrap());
    assert_eq!(kind::SpawnRules::SUFFIX, kind::Entity::SUFFIX);
}

#[test]
fn display_is_the_text_as_written_and_debug_names_the_kind() {
    let id = BlockId::new("stone").unwrap();
    assert_eq!(id.to_string(), "stone");
    assert_eq!(format!("{id:?}"), "Id<block>(\"stone\")");
}

#[test]
fn a_clone_equals_its_original() {
    let id = ItemId::new("demo:gem").unwrap();
    assert_same_key(&id, &id.clone());
}
