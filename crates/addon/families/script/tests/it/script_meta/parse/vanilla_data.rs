//! The vanilla data files: blocks with their state definitions, items, biomes, enchantments and
//! the lists of names, read strictly. Documents hand-written in the generator's shapes.

use bedrock_addon_family_script::meta::model::vanilla::{
    BiomeEntry, BlockEntry, BlockPropertyType, BlockStateValue, EnchantmentEntry, ItemEntry,
    NameEntry, VanillaDataFile,
};
use bedrock_addon_family_script::meta::{JsonFault, MetaError};

#[test]
fn blocks_read_their_state_definitions_with_typed_values() {
    let text = r#"{ "block_properties": [
        { "name": "active", "type": "bool", "values": [ { "value": false }, { "value": true } ] },
        { "name": "age", "type": "int", "values": [ { "value": 0 }, { "value": 1 } ] },
        { "name": "facing", "type": "string", "values": [ { "value": "north" } ] } ],
      "data_items": [ { "name": "minecraft:acacia_button", "properties": [ { "name": "facing" } ],
        "raw_id": 395, "serialization_id": "tile.acacia_button" } ],
      "module_type": "vanilla_data", "name": "mojang-block", "vanilla_data_type": "block" }"#;
    let file = VanillaDataFile::<BlockEntry>::parse(text.as_bytes()).unwrap();
    assert_eq!(file.data_items[0].raw_id, 395);
    let properties = file.block_properties.unwrap();
    assert_eq!(properties[0].ty, BlockPropertyType::Bool);
    assert_eq!(properties[0].values[1].value, BlockStateValue::Bool(true));
    assert_eq!(properties[1].values[1].value, BlockStateValue::Int(1));
    assert_eq!(
        properties[2].values[0].value.property_type(),
        BlockPropertyType::String
    );
}

#[test]
fn a_block_state_value_of_another_json_type_is_an_error() {
    let text = r#"{ "block_properties": [ { "name": "age", "type": "int", "values": [ { "value": 1.5 } ] } ],
      "data_items": [], "module_type": "vanilla_data", "name": "mojang-block", "vanilla_data_type": "block" }"#;
    let error = VanillaDataFile::<BlockEntry>::parse(text.as_bytes()).unwrap_err();
    let MetaError::Json(JsonFault::Shape { path }) = error else {
        panic!("not a shape fault: {error:?}")
    };
    assert_eq!(path.to_string(), "block_properties/0/values/0/value");
}

#[test]
fn items_read_their_serialization_ids() {
    let items = r#"{ "data_items": [ { "command_name": "minecraft:acacia_boat", "name": "minecraft:acacia_boat",
        "raw_id": 382, "serialization_id": "item.acacia_boat", "serialization_name": "minecraft:acacia_boat" } ],
      "module_type": "vanilla_data", "name": "mojang-item", "vanilla_data_type": "item" }"#;
    let items = VanillaDataFile::<ItemEntry>::parse(items.as_bytes()).unwrap();
    assert_eq!(items.data_items[0].serialization_id, "item.acacia_boat");
    assert!(items.block_properties.is_none());
}

#[test]
fn biomes_read_their_ids() {
    let biomes = r#"{ "data_items": [ { "id": 7, "name": "minecraft:plains" } ],
      "module_type": "vanilla_data", "name": "mojang-biome", "vanilla_data_type": "biome" }"#;
    let biomes = VanillaDataFile::<BiomeEntry>::parse(biomes.as_bytes()).unwrap();
    assert_eq!(biomes.data_items[0].id, 7);
}

#[test]
fn enchantments_read_their_optional_value() {
    let enchantments = r#"{ "data_items": [ { "name": "minecraft:aqua_affinity" },
        { "name": "minecraft:bow_infinity", "value": "minecraft:infinity" } ],
      "module_type": "vanilla_data", "name": "mojang-enchantment", "vanilla_data_type": "enchantment" }"#;
    let enchantments = VanillaDataFile::<EnchantmentEntry>::parse(enchantments.as_bytes()).unwrap();
    assert_eq!(enchantments.data_items[0].value, None);
    assert_eq!(
        enchantments.data_items[1].value.as_deref(),
        Some("minecraft:infinity")
    );
}

#[test]
fn a_name_list_reads_its_names() {
    let potion_types = r#"{ "data_items": [ { "name": "Consume" } ],
      "module_type": "vanilla_data", "name": "mojang-potion-delivery", "vanilla_data_type": "potionDelivery" }"#;
    let potion_types = VanillaDataFile::<NameEntry>::parse(potion_types.as_bytes()).unwrap();
    assert_eq!(potion_types.data_items[0].name, "Consume");
}

#[test]
fn an_unknown_key_in_a_name_entry_is_an_error() {
    let text = r#"{ "data_items": [ { "id": 3, "name": "minecraft:pig" } ],
      "module_type": "vanilla_data", "name": "mojang-entity", "vanilla_data_type": "entity" }"#;
    let MetaError::UnknownMember { path } =
        VanillaDataFile::<NameEntry>::parse(text.as_bytes()).unwrap_err()
    else {
        panic!("not an unknown member")
    };
    assert_eq!(path.to_string(), "data_items/0/id");
}
