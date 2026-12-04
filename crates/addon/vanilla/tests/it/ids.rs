//! The identifier lists: their sizes in the committed metadata, the names they hold, and the
//! blocks the game registers beyond the metadata's own list.

use bedrock_addon_vanilla as vanilla;

#[test]
fn the_identifier_lists_have_the_counts_of_the_tag() {
    let ids = vanilla::ids();
    let counts = [
        ids.blocks.len(),
        ids.items.len(),
        ids.entities.len(),
        ids.biomes.len(),
        ids.effects.len(),
        ids.enchantments.len(),
        ids.dimensions.len(),
        ids.camera_presets.len(),
        ids.cooldown_categories.len(),
        ids.features.len(),
        ids.potion_effects.len(),
        ids.potion_types.len(),
    ];
    // Blocks: the file's 1463, the 14 registered blocks it leaves out and the 4 of the
    // 1.26.60 binary's list it lacks; items: the file's 1623 and the binary's 365
    // more (items and block items); potions: the file's 47 and `freezing`, `long_freezing`.
    assert_eq!(counts, [1481, 1988, 129, 89, 37, 42, 3, 7, 6, 25, 49, 3]);
}

#[test]
fn the_blocks_the_file_leaves_out_follow_its_own() {
    let ids = vanilla::ids();
    assert_eq!(ids.blocks[1462], "minecraft:zombie_head");
    assert_eq!(ids.blocks[1463], "minecraft:chalkboard");
}

#[test]
fn the_identifier_lists_hold_the_names_of_the_tag() {
    let ids = vanilla::ids();
    assert!(ids.blocks.contains(&"minecraft:stone"));
    assert!(ids.items.contains(&"minecraft:stick"));
    assert_eq!(
        ids.enchantment_aliases,
        &[("minecraft:bow_infinity", "minecraft:infinity")]
    );
    assert_eq!(
        ids.potion_types,
        ["Consume", "ThrownLingering", "ThrownSplash"]
    );
    assert!(ids.dimensions.contains(&"minecraft:overworld"));
    assert!(ids.effects.contains(&"minecraft:regeneration"));
}

/// The blocks the game registers and `mojang-blocks.json` leaves out (technical and
/// retired blocks: no script constant names them) are blocks of the list all the same.
#[test]
fn the_block_list_has_the_blocks_the_scripting_metadata_leaves_out() {
    let blocks = vanilla::ids().blocks;
    for name in [
        "minecraft:chalkboard",
        "minecraft:client_request_placeholder_block",
        "minecraft:deprecated_anvil",
        "minecraft:deprecated_purpur_block_1",
        "minecraft:deprecated_purpur_block_2",
        "minecraft:end_gateway",
        "minecraft:glowingobsidian",
        "minecraft:info_update",
        "minecraft:info_update2",
        "minecraft:invisible_bedrock",
        "minecraft:moving_block",
        "minecraft:netherreactor",
        "minecraft:reserved6",
        "minecraft:stonecutter",
    ] {
        assert!(blocks.contains(&name), "{name} is a block of the game");
    }
    // Its neighbours were there before.
    assert!(blocks.contains(&"minecraft:end_portal"));
}

#[test]
fn no_block_is_listed_twice() {
    let blocks = vanilla::ids().blocks;
    let mut sorted = blocks.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), blocks.len(), "a block listed twice");
}
