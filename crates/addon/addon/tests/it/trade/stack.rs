//! `bp.trade_tables()`: the walk of `trading/**/*.json`, the files keyed by path, the top
//! pack's copy winning, and a failing top copy leaving its path without a table.

use bedrock_addon::id::TradeTablePath;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{Behavior, PackStack};
use bedrock_addon::storage::PackPath;

use super::pack_common::bp;

const WHEAT: &[u8] = br#"{"tiers": [{"trades": [{"wants": [{"item": "minecraft:wheat"}], "gives": [{"item": "minecraft:emerald"}]}]}]}"#;
const CARROT: &[u8] = br#"{"format_version": "1.21.30", "tiers": [{"total_exp_required": 0, "groups": [{"trades": [{"wants": [{"item": "minecraft:carrot"}], "gives": [{"item": "minecraft:emerald"}]}]}]}]}"#;
const BROKEN: &[u8] = br#"{"format_version": "1.21.30", "tiers": [{"groups": []}]}"#;

/// One pack with two tables of the same file name, one of them in `economy_trades`, a
/// non-table file and a file of another folder.
fn one_pack_of_two_tables() -> PackStack<Behavior> {
    let pack = bp(1)
        .file("trading/farmer_trades.json", WHEAT)
        .file("trading/economy_trades/farmer_trades.json", CARROT)
        .file("trading/notes.txt", b"not a table")
        .file("loot_tables/farmer_trades.json", WHEAT)
        .open();
    PackStack::<Behavior>::of([pack], LoadOptions::default()).unwrap()
}

fn path(text: &'static str) -> PackPath {
    PackPath::from_static(text)
}

/// The first wanted item of the table at `at`.
fn wanted(stack: &PackStack<Behavior>, at: &'static str) -> Option<String> {
    let document = stack.trade_tables().get(&path(at))?;
    let item = &document.tiers[0].groups[0].trades[0].wants[0].items()[0];
    Some(item.item.as_str().to_owned())
}

#[test]
fn tables_are_keyed_by_their_path_below_trading() {
    let stack = one_pack_of_two_tables();
    let tables = stack.trade_tables();
    let paths: Vec<&str> = tables.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "trading/economy_trades/farmer_trades.json",
            "trading/farmer_trades.json"
        ]
    );
}

#[test]
fn an_entitys_table_path_finds_its_table() {
    let stack = one_pack_of_two_tables();
    let tables = stack.trade_tables();
    let table = TradeTablePath::new("trading/economy_trades/farmer_trades.json").unwrap();
    assert!(
        tables
            .get(&PackPath::new(table.as_str()).unwrap())
            .is_some()
    );
}

#[test]
fn a_failing_lower_copy_does_not_disturb_the_top_one() {
    let top = bp(1).file("trading/farmer_trades.json", WHEAT).open();
    let bottom = bp(2).file("trading/farmer_trades.json", BROKEN).open();
    let stack = PackStack::<Behavior>::of([top, bottom], LoadOptions::default()).unwrap();
    assert_eq!(
        wanted(&stack, "trading/farmer_trades.json").as_deref(),
        Some("minecraft:wheat")
    );
    assert_eq!(stack.trade_tables().rejected().len(), 1);
}

#[test]
fn the_determinism_fragment_is_two_valid_tables() {
    let stack = determinism_stack();
    let tables = stack.trade_tables();
    assert_eq!(tables.iter().count(), 2);
    assert!(tables.rejected().is_empty());
}

#[test]
fn the_determinism_fragments_legacy_table_is_told_once_as_rewritten() {
    let stack = determinism_stack();
    let tables = stack.trade_tables();
    // The legacy table's material function becomes filters, which the newest format has
    // under a deprecated name: announced (see the trade family's `write.rs`), and nothing
    // else is told.
    let told: Vec<String> = tables
        .diagnostics()
        .map(|f| {
            format!(
                "{} {:?} at {}",
                f.code.id(),
                f.severity,
                f.location.json_path
            )
        })
        .collect();
    assert_eq!(
        told,
        ["core/value_rewritten Info at tiers/0/trades/0/wants/0/functions"]
    );
}

/// A file of the trade family's pack fragment of the determinism stack, its bytes for the
/// life of the test.
fn fragment_file(path: &str) -> &'static [u8] {
    let file = bedrock_addon_test_support::fixture::of("families/trade")
        .join("determinism/behavior_pack")
        .join(path);
    std::fs::read(&file)
        .unwrap_or_else(|error| panic!("{}: {error}", file.display()))
        .leak()
}

/// A stack of one pack with the two files of the determinism fragment.
fn determinism_stack() -> PackStack<Behavior> {
    let pack = bp(1)
        .file(
            "trading/demo_trades.json",
            fragment_file("trading/demo_trades.json"),
        )
        .file(
            "trading/economy_trades/demo_legacy_trades.json",
            fragment_file("trading/economy_trades/demo_legacy_trades.json"),
        )
        .open();
    PackStack::<Behavior>::of([pack], LoadOptions::default()).unwrap()
}

/// A table that names an item nothing defines loads without a finding: the reference is
/// stored as written, and the link pass checks it (`tests/it/link/content`).
#[test]
fn a_table_naming_an_item_nothing_defines_loads_without_a_finding() {
    const TABLE: &[u8] =
        br#"{"format_version": "1.21.30", "tiers": [{"total_exp_required": 0, "groups": [{"trades": [{
    "wants": [
        {"item": "minecraft:wheat"},
        {"choice": [{"item": "minecraft:wool:14"}, {"item": "demo:no_such_item"}]}
    ],
    "gives": [{"item": "demo:no_such_reward:2"}]
}]}]}]}"#;
    let pack = bp(1).file("trading/demo_trades.json", TABLE).open();
    let stack = PackStack::<Behavior>::of([pack], LoadOptions::default()).unwrap();
    let tables = stack.trade_tables();
    assert_eq!(tables.iter().count(), 1);
    assert_eq!(tables.diagnostics().count(), 0);
}
