//! The identifier lists: the names they hold, and the
//! blocks the game registers beyond the metadata's own list.

use bedrock_addon_vanilla as vanilla;

#[test]
fn the_blocks_the_file_leaves_out_follow_its_own() {
    let blocks = vanilla::ids().blocks;
    let last_of_the_file = blocks
        .iter()
        .position(|name| *name == "minecraft:zombie_head")
        .expect("the file's last block is listed");
    assert_eq!(blocks[last_of_the_file + 1], "minecraft:chalkboard");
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
