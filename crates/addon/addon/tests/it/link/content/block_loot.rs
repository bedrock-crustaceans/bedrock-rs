//! The loot table a block drops from (`src/pack/link/content/block_loot.rs`).

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::common::block::*;
use super::common::{NO_LINTS, block, one, said, said_of, text};
use crate::link::common::hosted;

const KINDS: [&str; 1] = ["loot table"];
const TABLE: (&str, &str) = ("loot_tables/blocks/lamp.json", r#"{"pools": []}"#);

fn dropping(table: &str) -> String {
    block("demo:lamp", &format!(r#""minecraft:loot": "{table}""#))
}

#[test]
fn a_table_of_the_stack_resolves_with_or_without_case_and_extension() {
    for written in [
        "loot_tables/blocks/lamp.json",
        "loot_tables/Blocks/Lamp.json",
        "loot_tables/blocks/lamp",
    ] {
        let found = link(&[(FILE, &dropping(written)), TABLE], &[]);
        assert_eq!(said(&found, &KINDS), [], "{written}");
    }
}

#[test]
fn a_table_the_host_says_the_game_has_resolves() {
    let host = hosted(&[("loot table", "loot_tables/blocks/stone.json")]);
    let found = link_with(
        &[(FILE, &dropping("loot_tables/blocks/stone.json"))],
        &[],
        host,
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &KINDS), []);
}

#[test]
fn a_table_nothing_defines_is_an_error_with_the_validator_s_line() {
    // The game logs the line and drops nothing: an error with its line, not a silent lint.
    let file = dropping("loot_tables/blocks/lamps.json");
    let found = link(&[(FILE, &file), TABLE], &[]);
    assert_eq!(
        said(&found, &KINDS),
        [one(
            "core/unresolved_reference_worded",
            Severity::Error,
            FILE,
            "minecraft:block/components/minecraft:loot",
            "loot table",
            "loot_tables/blocks/lamps.json"
        )]
    );
    let finding = found
        .iter()
        .find(|finding| said_of(finding).4 == "loot table")
        .unwrap();
    assert_eq!(
        finding
            .location
            .pack
            .as_ref()
            .map(bedrock_addon::pack::PackRef::name),
        Some("bp 1")
    );
    assert_eq!(
        text(finding).as_deref(),
        Some("-> components -> minecraft:loot:  Invalid asset path loot_tables/blocks/lamps.json")
    );
}

/// An error is no lint: it is told with the lints off too.
#[test]
fn a_table_nothing_defines_is_told_without_the_lints() {
    let file = dropping("loot_tables/blocks/lamps.json");
    let found = link_with(&[(FILE, &file)], &[], LoadOptions::default(), NO_LINTS);
    assert_eq!(
        said(&found, &KINDS),
        [one(
            "core/unresolved_reference_worded",
            Severity::Error,
            FILE,
            "minecraft:block/components/minecraft:loot",
            "loot table",
            "loot_tables/blocks/lamps.json"
        )]
    );
}

/// A block of format 1.18.0 whose `minecraft:loot` is the object form (`{"loot_table": …}`)
/// in its own components and in a permutation behind one the load takes out: the 1.19.10
/// unwrap moves the table to the component itself, and the link pass names the member the
/// file has, `…/minecraft:loot/loot_table`, at the permutation's index in the file.
#[cfg(feature = "molang")]
#[test]
fn a_loot_table_an_unwrap_moved_is_named_at_the_member_the_file_has() {
    let file = r#"{"format_version": "1.18.0", "minecraft:block": {
        "description": {"identifier": "demo:lamp", "properties": {"demo:lit": [false, true]}},
        "components": {"minecraft:loot": {"loot_table": "loot_tables/blocks/none.json"}},
        "permutations": [
            {"condition": "q.is_baby", "components": {"minecraft:friction": 0.4}},
            {"condition": "q.block_property('demo:lit') == true", "components": {"minecraft:loot": {"loot_table": "loot_tables/blocks/nothing.json"}}}
        ]}}"#;
    let set = crate::link::common::game_stacks(&[(FILE, file)], &[], molang_options());
    let blocks = set.behavior.blocks_server();
    let block = blocks
        .iter()
        .next()
        .unwrap_or_else(|| {
            panic!(
                "{:#?}",
                blocks
                    .diagnostics()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
            )
        })
        .1;
    assert_eq!(block.permutations.len(), 1, "{:#?}", block.diagnostics());
    let found = set.link_with(&LinkOptions::default());
    assert_eq!(
        paths(&found, &["loot table"]),
        [
            "minecraft:block/components/minecraft:loot/loot_table",
            "minecraft:block/permutations/1/components/minecraft:loot/loot_table",
        ],
        "{found:#?}"
    );
}
