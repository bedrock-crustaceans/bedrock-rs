//! The crafting stations a recipe is offered at (`src/pack/link/content/recipe_block.rs`).

// With the block family off the rule is not compiled: the module holds the one test of that, and
// the helpers of the others are unused.
#![cfg_attr(not(feature = "block_server"), allow(dead_code, unused_imports))]

use bedrock_addon::diagnostic::{Diagnostics, Severity};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::common::recipe::*;
use super::common::{NO_LINTS, said_of};
use crate::link::common::hosted;

fn offered_at(tags: &str) -> String {
    recipe(
        "shapeless",
        &format!(
            r#""tags": {tags}, "ingredients": ["stick"], "result": {{"item": "minecraft:torch"}}"#
        ),
    )
}

fn stations(found: &Diagnostics) -> Vec<Told> {
    told(found)
        .into_iter()
        .filter(|told| told.4 == "crafting tag")
        .collect()
}

const BENCH: (&str, &str) = (
    "blocks/bench.json",
    r#"{"format_version": "1.26.20", "minecraft:block": {"description": {"identifier": "demo:bench", "states": {"demo:big": [false, true]}}, "components": {"minecraft:crafting_table": {"crafting_tags": ["demo_bench"], "table_name": "Bench"}}, "permutations": [{"condition": "q.block_state('demo:big') == true", "components": {"minecraft:crafting_table": {"crafting_tags": ["demo_big_bench"], "table_name": "Bench"}}}]}}"#,
);

#[cfg(feature = "block_server")]
#[test]
fn a_station_of_the_game_or_of_a_block_of_the_stack_resolves() {
    for tags in [
        r#"["crafting_table", "stonecutter", "cartography_table"]"#,
        r#"["furnace", "blast_furnace", "smoker", "campfire", "soul_campfire"]"#,
        r#"["brewing_stand", "smithing_table", "deprecated"]"#,
        r#""material_reducer""#,
        r#"["demo_bench", "demo_big_bench"]"#,
    ] {
        let found = link(&[(FILE, &offered_at(tags)), BENCH]);
        assert_eq!(stations(&found), [], "{tags}");
    }
}

#[cfg(feature = "block_server")]
#[test]
fn a_station_the_host_says_the_game_has_resolves() {
    let host = hosted(&[
        ("crafting tag", "host_bench"),
        ("item", "minecraft:torch"),
        ("item", "minecraft:stick"),
    ]);
    let found = linked(
        1,
        &[(FILE, &offered_at(r#"["host_bench"]"#))],
        host,
        LinkOptions::default(),
    );
    assert_eq!(stations(&found), []);
}

#[cfg(feature = "block_server")]
#[test]
fn a_crafting_tag_no_block_offers_is_an_information_at_its_place() {
    let found = link(&[
        (
            FILE,
            &offered_at(r#"["crafting_table", "demo_none", "Demo_Bench"]"#),
        ),
        BENCH,
    ]);
    let expected: Vec<Told> = [(1, "demo_none"), (2, "Demo_Bench")]
        .into_iter()
        .map(|(index, tag)| {
            (
                "core/unresolved_reference",
                Severity::Info,
                format!("{SHAPELESS}/tags/{index}"),
                None,
                "crafting tag",
                tag.to_owned(),
            )
        })
        .collect();
    assert_eq!(stations(&found), expected, "{found:#?}");
}

/// The one-string form of `tags` is told at `tags`.
#[cfg(feature = "block_server")]
#[test]
fn a_crafting_tag_of_the_one_string_form_is_told_at_tags() {
    let found = link(&[(FILE, &offered_at(r#""demo_none""#))]);
    assert_eq!(
        stations(&found),
        [(
            "core/unresolved_reference",
            Severity::Info,
            format!("{SHAPELESS}/tags"),
            None,
            "crafting tag",
            "demo_none".to_owned()
        )]
    );
    let finding = found
        .iter()
        .find(|finding| said_of(finding).4 == "crafting tag")
        .unwrap();
    assert_eq!(
        finding
            .location
            .pack
            .as_ref()
            .map(bedrock_addon::pack::PackRef::name),
        Some("bp 1")
    );
}

#[cfg(feature = "block_server")]
#[test]
fn a_crafting_tag_no_block_offers_is_a_lint_left_out_without_the_lints() {
    let found = linked(
        1,
        &[(FILE, &offered_at(r#""demo_none""#))],
        LoadOptions::default(),
        NO_LINTS,
    );
    assert_eq!(stations(&found), []);
}

/// A crafting tag behind entries of `tags` the reader leaves out (one that is no string): the
/// index is the file's.
#[cfg(feature = "block_server")]
#[test]
fn a_crafting_tag_behind_entries_the_reader_leaves_out_is_at_the_index_of_the_file() {
    let file = recipe(
        "shapeless",
        r#""tags": [7, "crafting_table", null, "demo_none", {}, "demo_nothing"], "ingredients": ["stick"], "result": {"item": "minecraft:torch"}"#,
    );
    let found = link(&[(FILE, &file)]);
    let stations: Vec<(String, String)> = told(&found)
        .into_iter()
        .filter(|told| told.4 == "crafting tag")
        .map(|told| (told.2, told.5))
        .collect();
    assert_eq!(
        stations,
        [
            (format!("{SHAPELESS}/tags/3"), "demo_none".to_owned()),
            (format!("{SHAPELESS}/tags/5"), "demo_nothing".to_owned()),
        ],
        "{found:#?}"
    );
}

#[cfg(not(feature = "block_server"))]
#[test]
fn without_the_block_family_no_crafting_tag_is_told() {
    let file = recipe(
        "shapeless",
        r#""tags": ["demo_none"], "ingredients": ["stick"], "result": {"item": "minecraft:torch"}"#,
    );
    let found = link(&[(FILE, &file)]);
    assert_eq!(
        told(&found)
            .into_iter()
            .filter(|told| told.4 == "crafting tag")
            .count(),
        0
    );
}
