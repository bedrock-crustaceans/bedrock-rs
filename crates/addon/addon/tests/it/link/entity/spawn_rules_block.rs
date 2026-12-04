//! The blocks the block filters of spawn rules name.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::pack::LinkOptions;

use super::super::common::{hosted, link, link_with};
use super::{BLOCK_FILTERS, RULES, block, said_of, spawn_miss as at, spawn_rules as rules};

#[test]
fn a_block_filter_naming_a_block_nothing_defines_is_an_error() {
    let found = link(
        &[
            (RULES, &rules("minecraft:pig", BLOCK_FILTERS)),
            ("blocks/lamp.json", &block("demo:lamp")),
        ],
        &[],
    );
    let c = "conditions/0/minecraft:";
    let w = |path: &str, id: &str| at(&format!("{c}{path}"), Severity::Error, "block", id);
    assert_eq!(
        said_of(&found, "block"),
        [
            w("spawns_on_block_filter/2", "demo:none1"),
            w("spawns_on_block_filter/3/name", "demo:none2"),
            w("spawns_on_block_prevented_filter", "demo:none3"),
            w("spawns_above_block_filter/blocks/0", "demo:none4"),
        ]
    );
}

/// With a host only the host's blocks are the game's.
#[test]
fn a_host_answers_for_the_game_s_blocks() {
    let text = rules(
        "minecraft:pig",
        r#", "minecraft:spawns_on_block_filter": ["grass_block", "minecraft:stone"]"#,
    );
    let files = [(RULES, &*text)];
    assert!(said_of(&link(&files, &[]), "block").is_empty());
    let found = link_with(
        &files,
        &[],
        hosted(&[("block", "minecraft:stone"), ("entity", "minecraft:pig")]),
        LinkOptions::default(),
    );
    assert_eq!(
        said_of(&found, "block"),
        [at(
            "conditions/0/minecraft:spawns_on_block_filter/0",
            Severity::Error,
            "block",
            "grass_block"
        )]
    );
}

/// The game's own spawn rules write `minecraft:grass`, a block name of an older version:
/// it resolves.
#[test]
fn the_legacy_block_name_of_the_game_s_own_spawn_rules_resolves() {
    let text = rules(
        "minecraft:pillager_patrol",
        r#", "minecraft:spawns_on_block_filter": "minecraft:grass""#,
    );
    let found = link(&[(RULES, &text)], &[]);
    assert!(found.is_empty(), "{found:?}");
}
