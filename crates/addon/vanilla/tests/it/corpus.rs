//! The tables against the game's own files (`BEDROCK_ADDON_CORPUS`). Without them a test prints
//! `SKIPPED (not a pass): <what>: <reason>` and returns.

use std::collections::HashSet;
use std::fmt::Display;
use std::path::Path;

use bedrock_addon_vanilla as vanilla;

/// The skip line of `bedrock_addon_test_support::corpus::skipped`, which this crate cannot
/// depend on (the test support crate is built on core, and core on this crate).
fn skipped(what: impl Display, reason: impl Display) {
    eprintln!("SKIPPED (not a pass): {what}: {reason}");
}

/// Against the game: every block of the game's own registry snapshot (one key per registered
/// block) is a block of the list. Skipped when the game's files are not available.
#[test]
fn every_block_the_game_registers_is_in_the_block_list() {
    let Ok(root) = std::env::var("BEDROCK_ADDON_CORPUS") else {
        skipped("the block snapshot", "BEDROCK_ADDON_CORPUS is not set");
        return;
    };
    let snapshot = Path::new(&root)
        .join("gdk-dev/test/assets/BlockSnapshotServerTests")
        .join("AllBlocks_AccumulatesSnow_DataMatchesSnapshot.json");
    let Ok(text) = std::fs::read_to_string(&snapshot) else {
        skipped(
            "the block snapshot",
            format_args!("{} is missing", snapshot.display()),
        );
        return;
    };
    // One member per block: `   "minecraft:acacia_button" : [ false ],`.
    let registered: Vec<&str> = text
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix('"'))
        .filter_map(|line| line.split_once('"'))
        .map(|(name, _)| name)
        .collect();
    assert!(registered.len() > 1_300, "{} blocks", registered.len());
    let blocks: HashSet<&str> = vanilla::ids().blocks.iter().copied().collect();
    let missing: Vec<&str> = registered
        .into_iter()
        .filter(|name| !blocks.contains(name))
        .collect();
    assert!(
        missing.is_empty(),
        "registered blocks the list lacks: {missing:?}"
    );
}
