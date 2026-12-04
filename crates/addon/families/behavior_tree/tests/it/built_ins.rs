//! The nine trees built into the game, as the family's registry holds them beside a pack's.

use bedrock_addon_family_behavior_tree::Node;

use super::common::*;

/// Vanilla's texts: tab-indented, a leading line feed, no final one.
#[test]
fn a_built_in_tree_s_raw_text_is_the_game_s() {
    for (name, tree) in &built_in_trees() {
        assert!(
            tree.raw.starts_with(
                "\n{\n\t\t\"minecraft:behavior_tree\" : \n\t{\n\t\t\"minecraft:name\": \""
            ),
            "{name}: {:?}",
            tree.raw
        );
        assert!(tree.raw.ends_with("\n\t}\n}"), "{name}: {:?}", tree.raw);
    }
}

#[test]
fn a_built_in_tree_comes_from_no_pack() {
    for (name, tree) in &built_in_trees() {
        assert!(tree.origin().pack.is_app_data(), "{name}");
    }
}

#[test]
fn four_built_in_trees_wrap_their_node_in_a_repeat() {
    let trees = built_in_trees();
    for name in ["activate_tool", "break_block", "find_block", "place_block"] {
        let tree = trees.get(&id(name)).unwrap();
        let Node::RepeatUntilSuccess { child, .. } = &tree.root else {
            panic!("{name}: {:?}", tree.root);
        };
        assert!(child.is_some(), "{name}");
    }
}

#[test]
fn the_built_in_fly_tree_is_its_one_node() {
    let trees = built_in_trees();
    let fly = trees.get(&id("fly")).unwrap();
    assert!(matches!(fly.root, Node::Fly { .. }));
    assert_eq!(
        fly.raw,
        "\n{\n\t\t\"minecraft:behavior_tree\" : \n\t{\n\t\t\"minecraft:name\": \"fly\",\n\t\t\"minecraft:root\" : \n\t\t{\n\t\t\t\"minecraft:fly\": {}\n\t\t}\n\t}\n}"
    );
}
