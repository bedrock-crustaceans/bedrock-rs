//! The loot tables a loot table names, the walk over a table's entries, functions and
//! conditions that every loot rule uses (`src/pack/link/content/loot.rs`), and what the other
//! loot rules tell when their family is off.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::common::loot::*;
use super::common::{NO_LINTS, one, said, said_of, text};
use crate::link::common::hosted;

const TABLE_KINDS: [&str; 1] = ["loot table"];
const THERE: (&str, &str) = ("loot_tables/chests/there.json", r#"{"pools": []}"#);

fn referring(name: &str) -> String {
    table(&format!(
        r#"{{"type": "loot_table", "name": "{name}"}}, {{"type": "item", "name": "minecraft:chest", "functions": [{{"function": "fill_container", "loot_table": "{name}"}}]}}"#
    ))
}

/// The member's own rule: everything up to the last `:` is no part of the
/// path, and the path is looked up lower-cased, with or without `.json`.
#[test]
fn a_table_of_the_stack_resolves_however_it_is_written() {
    for written in [
        "loot_tables/chests/there.json",
        "minecraft:loot_tables/chests/there.json",
        "a:b:loot_tables/chests/there.json",
        "loot_tables/Chests/There.json",
        "loot_tables/chests/there",
    ] {
        let found = link(&[(FILE, &referring(written)), THERE]);
        assert_eq!(said(&found, &TABLE_KINDS), [], "{written}");
    }
}

#[test]
fn a_table_the_host_says_the_game_has_resolves() {
    let host = hosted(&[("loot table", "loot_tables/chests/vanilla.json")]);
    let found = linked(
        &[(
            FILE,
            &referring("minecraft:loot_tables/chests/Vanilla.json"),
        )],
        host,
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &TABLE_KINDS), []);
}

#[test]
fn a_table_nothing_defines_is_an_information_at_each_member_that_names_it() {
    let file = referring("minecraft:loot_tables/chests/missing.json");
    let found = link(&[(FILE, &file), THERE]);
    assert_eq!(
        said(&found, &TABLE_KINDS),
        [
            one(
                "core/unresolved_reference",
                Severity::Info,
                FILE,
                "pools/0/entries/0/name",
                "loot table",
                "minecraft:loot_tables/chests/missing.json"
            ),
            one(
                "core/unresolved_reference",
                Severity::Info,
                FILE,
                "pools/0/entries/1/functions/0/loot_table",
                "loot table",
                "minecraft:loot_tables/chests/missing.json"
            ),
        ]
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
    assert_eq!(text(finding), None);
}

#[test]
fn a_table_nothing_defines_is_a_lint_left_out_without_the_lints() {
    let file = referring("minecraft:loot_tables/chests/missing.json");
    let found = linked(&[(FILE, &file)], LoadOptions::default(), NO_LINTS);
    assert_eq!(said(&found, &TABLE_KINDS), []);
}

/// A table nested in an entry (`pools` of an entry) is walked like the table itself.
#[test]
fn a_reference_in_a_nested_table_is_told_at_its_own_path() {
    let file = table(
        r#"{"type": "empty", "pools": [{"rolls": 1, "entries": [{"type": "loot_table", "name": "loot_tables/none.json"}]}]}"#,
    );
    let found = link(&[(FILE, &file)]);
    assert_eq!(
        said(&found, &TABLE_KINDS),
        [one(
            "core/unresolved_reference",
            Severity::Info,
            FILE,
            "pools/0/entries/0/pools/0/entries/0/name",
            "loot table",
            "loot_tables/none.json"
        )]
    );
}

#[cfg(not(feature = "item"))]
#[test]
fn without_the_item_family_no_item_tool_or_trim_is_told() {
    let file = r#"{"pools": [{"rolls": 1, "conditions": [{"condition": "match_tool", "item": "demo:none"}], "entries": [{"type": "item", "name": "demo:none", "functions": [{"function": "set_armor_trim", "pattern": "spiral"}]}]}]}"#;
    let found = link(&[(FILE, file)]);
    assert_eq!(
        found
            .iter()
            .map(said_of)
            .filter(|said| said.2 == FILE)
            .collect::<Vec<_>>(),
        []
    );
}

#[cfg(not(feature = "entity_server"))]
#[test]
fn without_the_entity_family_no_entity_is_told() {
    let file = table(
        r#"{"type": "item", "name": "minecraft:stick", "functions": [{"function": "set_actor_id", "id": "demo:nobody"}]}"#,
    );
    let found = link(&[(FILE, &file)]);
    assert_eq!(said(&found, &["entity"]), []);
}

/// A potion, a map destination, a block state, a biome tag and a property name are accepted
/// as read: the link pass tells nothing of them (the load neither, the loot family's
/// `rules::pools`).
#[test]
fn the_link_pass_tells_nothing_of_a_potion_a_destination_a_block_state_a_biome_tag_or_a_property() {
    let file = r#"{"pools": [{"rolls": 1, "conditions": [{"condition": "biome_has_tag", "tag": "demo_no_tag"}, {"condition": "has_property", "domain": "demo:no_property"}, {"condition": "enum_property", "domain": "demo:no_property", "value": "x"}],
        "entries": [{"type": "item", "name": "minecraft:stick", "functions": [{"function": "set_potion", "id": "demo_no_potion"}, {"function": "exploration_map", "destination": "demo_no_structure"}, {"function": "random_block_state", "block_state": "demo:no_state", "values": {"min": 0, "max": 1}}]}]}]}"#;
    let found = link(&[(FILE, file)]);
    assert_eq!(found.iter().map(said_of).collect::<Vec<_>>(), []);
}

/// A loot table named behind elements the reader leaves out: every index of the path is the
/// file's.
#[test]
fn a_reference_behind_elements_the_reader_leaves_out_is_at_the_indices_of_the_file() {
    let found = link(&[(FILE, LEFT_OUT)]);
    assert_eq!(
        paths(&found, &TABLE_KINDS),
        [
            "pools/1/entries/2/name",
            "pools/1/entries/3/functions/2/loot_table",
            "pools/1/entries/4/pools/1/entries/1/name",
        ],
        "{found:#?}"
    );
}

/// The same in a file with a number no double holds, whose findings are settled after the
/// reading: the indices are still the file's.
#[test]
fn the_indices_are_the_file_s_in_a_table_with_a_number_no_double_holds() {
    let file = r#"{"pools": [7, {"rolls": 1e999, "entries": [7,
        {"type": "loot_table", "name": "loot_tables/none_a.json"}]}]}"#;
    let found = link(&[(FILE, file)]);
    assert_eq!(paths(&found, &TABLE_KINDS), ["pools/1/entries/1/name"]);
}
