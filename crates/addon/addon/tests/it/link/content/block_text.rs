//! The localisation keys a block names (`src/pack/link/content/block_text.rs`).

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::common::block::*;
use super::common::{NO_LINTS, block, one, said, said_of};
use crate::link::common::hosted;

const KINDS: [&str; 1] = ["lang key"];
const LANGUAGES: (&str, &str) = ("texts/languages.json", r#"["en_US"]"#);

fn named(display: &str, table: &str) -> String {
    block(
        "demo:lamp",
        &format!(
            r#""minecraft:display_name": "{display}", "minecraft:crafting_table": {{"crafting_tags": ["demo_bench"], "table_name": "{table}"}}"#
        ),
    )
}

#[test]
fn a_key_a_lang_file_of_either_stack_defines_resolves() {
    let file = named("tile.demo.lamp.name", "Demo.Bench");
    // The resource stack's file, the behaviour stack's file; keys compare without case.
    let resource = ("texts/en_US.lang", "tile.demo.lamp.name=Lamp\n");
    let behavior = ("texts/en_US.lang", "demo.bench=Bench\n");
    let found = link(
        &[(FILE, &file), LANGUAGES, behavior],
        &[LANGUAGES, resource],
    );
    assert_eq!(said(&found, &KINDS), [], "{found:#?}");
}

/// The usual add-on has `texts/en_US.lang` and no `texts/languages.json`; the
/// game loads the file all the same (its own packs list `en_US`), so its keys resolve.
#[test]
fn a_key_of_a_lang_file_in_a_pack_without_languages_json_resolves() {
    let file = named("tile.demo.lamp.name", "Demo.Bench");
    let resource = ("texts/en_US.lang", "tile.demo.lamp.name=Lamp\n");
    let behavior = ("texts/en_US.lang", "demo.bench=Bench\n");
    let found = link(&[(FILE, &file), behavior], &[resource]);
    assert_eq!(said(&found, &KINDS), [], "{found:#?}");
}

#[test]
fn a_key_the_host_says_the_game_has_resolves() {
    let file = named("tile.stone.name", "tile.stone.name");
    let host = hosted(&[("lang key", "tile.stone.name")]);
    let found = link_with(&[(FILE, &file)], &[], host, LinkOptions::default());
    assert_eq!(said(&found, &KINDS), []);
}

#[test]
fn a_key_no_lang_file_defines_is_an_information() {
    let file = named("tile.demo.lamp.name", "demo.bench");
    let found = link(&[(FILE, &file)], &[]);
    assert_eq!(
        said(&found, &KINDS),
        [
            one(
                "core/unresolved_lang_key",
                Severity::Info,
                FILE,
                "minecraft:block/components/minecraft:display_name",
                "lang key",
                "tile.demo.lamp.name"
            ),
            one(
                "core/unresolved_lang_key",
                Severity::Info,
                FILE,
                "minecraft:block/components/minecraft:crafting_table/table_name",
                "lang key",
                "demo.bench"
            ),
        ]
    );
    let finding = found
        .iter()
        .find(|finding| said_of(finding).4 == "lang key")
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

#[test]
fn a_key_no_lang_file_defines_is_a_lint_left_out_without_the_lints() {
    let file = named("tile.demo.lamp.name", "demo.bench");
    let found = link_with(&[(FILE, &file)], &[], LoadOptions::default(), NO_LINTS);
    assert_eq!(said(&found, &KINDS), []);
}

#[test]
fn a_crafting_table_without_a_name_names_no_key() {
    let file = block(
        "demo:lamp",
        r#""minecraft:crafting_table": {"crafting_tags": ["demo_bench"]}"#,
    );
    let found = link(&[(FILE, &file)], &[]);
    assert_eq!(said(&found, &KINDS), []);
}

/// In an allow-listed pack the 1.19.10 unwrap of `minecraft:display_name` and the rename of
/// the crafting table's `custom_description` reach the link pass: the keys are named at the
/// members the file has.
#[cfg(feature = "molang")]
#[test]
fn a_display_name_and_a_table_name_a_step_moved_in_an_allow_listed_pack_are_named_as_the_file_has_them()
 {
    let file = allow_listed_block(
        r#""minecraft:display_name": {"display_name": "demo.lamp"}, "minecraft:crafting_table": {"crafting_tags": ["demo_bench"], "custom_description": "demo.bench"}"#,
    );
    let found = linked_allow_listed(&file);
    let mut told = paths(&found, &["lang key"]);
    told.sort();
    assert_eq!(
        told,
        [
            "minecraft:block/components/minecraft:crafting_table/custom_description",
            "minecraft:block/components/minecraft:display_name/display_name",
            "minecraft:block/permutations/1/components/minecraft:crafting_table/custom_description",
            "minecraft:block/permutations/1/components/minecraft:display_name/display_name",
        ],
        "{found:#?}"
    );
}
