//! The blocks of a point-of-interest type. The tags of a type and the edges of a tag are the
//! load's.

#![allow(unused_imports, reason = "which tests compile depends on the features")]

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::load::{Experiment, Experiments, LoadOptions};
use bedrock_addon::pack::LinkOptions;

use super::super::common::{hosted, link_with};
use super::common::{Said, block, finding, said, said_of};

/// A POI type `demo:forge` whose blocks are `blocks` (a JSON array).
fn forge(blocks: &str) -> String {
    format!(
        r#"{{"format_version": "1.26.40", "minecraft:poi_block": {{"description": {{"identifier": "demo:forge"}}, "blocks": {blocks}}}}}"#
    )
}

/// `options` with the experiment POI documents load under.
fn with_poi(mut options: LoadOptions) -> LoadOptions {
    let mut experiments = Experiments::new();
    experiments.insert(Experiment::Poi);
    options.experiments = experiments;
    options
}

#[cfg(feature = "block_server")]
#[test]
fn a_block_of_a_poi_type_a_pack_defines_or_the_game_has_resolves() {
    let lamp = block("demo:lamp");
    let forge = forge(r#"["demo:lamp", "minecraft:anvil"]"#);
    let files = [
        ("blocks/lamp.json", lamp.as_str()),
        ("poi/blocks/forge.json", forge.as_str()),
    ];
    // Without a host the crate's list of the game's blocks answers for `minecraft:anvil`.
    let found = link_with(
        &files,
        &[],
        with_poi(LoadOptions::default()),
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &["block"]), []);
}

#[cfg(feature = "block_server")]
#[test]
fn a_host_answers_for_a_block_of_a_poi_type() {
    let lamp = block("demo:lamp");
    let forge = forge(r#"["demo:lamp", "minecraft:anvil"]"#);
    let found = link_with(
        &[
            ("blocks/lamp.json", lamp.as_str()),
            ("poi/blocks/forge.json", forge.as_str()),
        ],
        &[],
        with_poi(hosted(&[("block", "minecraft:anvil")])),
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &["block"]), []);
}

/// The error of the block `id` of `forge.json`, at `path`, that no pack defines.
#[cfg(feature = "block_server")]
fn lookup_failed(path: &str, id: &str) -> Said {
    finding(
        "poi/block_lookup_failed",
        Severity::Error,
        "poi/blocks/forge.json",
        path,
        "block",
        id,
    )
}

/// A type whose blocks are `minecraft:anvil`, `demo:lamp` (which nothing defines) and
/// `minecraft:stone`.
#[cfg(feature = "block_server")]
fn forge_with_an_unknown_block() -> String {
    forge(r#"["minecraft:anvil", "demo:lamp", "minecraft:stone"]"#)
}

#[cfg(feature = "block_server")]
#[test]
fn a_block_of_a_poi_type_that_nothing_defines_is_an_error_at_its_entry() {
    let forge = forge_with_an_unknown_block();
    let found = link_with(
        &[("poi/blocks/forge.json", forge.as_str())],
        &[],
        with_poi(LoadOptions::default()),
        LinkOptions::default(),
    );
    assert_eq!(
        said(&found, &["block"]),
        // The registry's log is error level; the type keeps its other blocks.
        [finding(
            "poi/block_lookup_failed",
            Severity::Error,
            "poi/blocks/forge.json",
            "minecraft:poi_block/blocks/1",
            "block",
            "demo:lamp"
        )]
    );
}

/// An error is no lint: it stays with the lints off.
#[cfg(feature = "block_server")]
#[test]
fn a_block_of_a_poi_type_that_nothing_defines_is_no_lint() {
    let forge = forge_with_an_unknown_block();
    let found = link_with(
        &[("poi/blocks/forge.json", forge.as_str())],
        &[],
        with_poi(LoadOptions::default()),
        LinkOptions {
            lints: false,
            ..Default::default()
        },
    );
    assert_eq!(
        said(&found, &["block"]),
        [lookup_failed("minecraft:poi_block/blocks/1", "demo:lamp")]
    );
}

/// A host that does not have a block of the game is believed.
#[cfg(feature = "block_server")]
#[test]
fn with_a_host_a_block_of_the_game_the_host_does_not_have_is_missing() {
    let forge = forge_with_an_unknown_block();
    let found = link_with(
        &[("poi/blocks/forge.json", forge.as_str())],
        &[],
        with_poi(hosted(&[("block", "minecraft:anvil")])),
        LinkOptions::default(),
    );
    assert_eq!(
        said(&found, &["block"]),
        [
            lookup_failed("minecraft:poi_block/blocks/1", "demo:lamp"),
            lookup_failed("minecraft:poi_block/blocks/2", "minecraft:stone"),
        ]
    );
}

/// A type whose every block is unknown is told its unknown block, and no type without blocks:
/// the pass drops nothing from the type.
#[cfg(feature = "block_server")]
#[test]
fn a_type_of_only_unknown_blocks_is_told_its_block_and_not_that_it_has_none() {
    let path = bedrock_addon_test_support::fixture::of("families/poi")
        .join("all_blocks_unknown/poi/blocks/forge.json");
    let forge =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let found = link_with(
        &[("poi/blocks/forge.json", forge.as_str())],
        &[],
        with_poi(LoadOptions::default()),
        LinkOptions::default(),
    );
    // Every finding of the pass: no `core/poi_no_blocks` beside the block.
    assert_eq!(
        found.iter().map(said_of).collect::<Vec<_>>(),
        [lookup_failed(
            "minecraft:poi_block/blocks/0",
            "test:not_a_block"
        )]
    );
}

/// Without the experiment no POI document loads, so none is linked.
#[cfg(feature = "block_server")]
#[test]
fn without_the_poi_experiment_nothing_is_linked() {
    let forge = forge(r#"["demo:lamp"]"#);
    let found = link_with(
        &[("poi/blocks/forge.json", forge.as_str())],
        &[],
        LoadOptions::default(),
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &["block"]), []);
}

/// Without the `block_server` module the rule is not compiled: nobody knows a pack's blocks.
#[cfg(not(feature = "block_server"))]
#[test]
fn without_the_block_module_no_block_of_a_poi_type_is_told() {
    let forge = forge(r#"["demo:lamp"]"#);
    let found = link_with(
        &[("poi/blocks/forge.json", forge.as_str())],
        &[],
        with_poi(hosted(&[])),
        LinkOptions::default(),
    );
    assert!(found.is_empty(), "{found:?}");
}
