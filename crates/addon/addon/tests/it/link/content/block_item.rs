//! The items a block names (`src/pack/link/content/block_item.rs`):
//! `minecraft:destructible_by_mining`'s `item_specific_speeds[].item`.

use bedrock_addon::diagnostic::Severity;

use super::common::block::*;
use super::common::{block, item, one, said};

const KINDS: [&str; 1] = ["item"];

/// The block `demo:lamp`, mined faster with `tool`.
fn mined_with(tool: &str) -> String {
    block(
        "demo:lamp",
        &format!(
            r#""minecraft:destructible_by_mining": {{"seconds_to_destroy": 1.0, "item_specific_speeds": [{{"item": "{tool}", "destroy_speed": 0.5}}]}}"#
        ),
    )
}

#[test]
fn an_item_of_the_stack_or_of_the_game_resolves() {
    for tool in ["demo:pick", "minecraft:diamond_pickaxe"] {
        let found = link(
            &[
                (FILE, &mined_with(tool)),
                ("items/pick.json", &item("demo:pick", "")),
            ],
            &[],
        );
        assert_eq!(said(&found, &KINDS), [], "{tool}");
    }
}

/// The game's linked-asset check holds the item and logs the miss at the content log's error
/// level.
#[test]
fn an_item_nothing_defines_is_an_error_at_the_member_that_names_it() {
    let found = link(&[(FILE, &mined_with("demo:none"))], &[]);
    assert_eq!(
        said(&found, &KINDS),
        [one(
            "core/unresolved_reference_worded",
            Severity::Error,
            FILE,
            "minecraft:block/components/minecraft:destructible_by_mining/item_specific_speeds/0/item",
            "item",
            "demo:none"
        )]
    );
}
