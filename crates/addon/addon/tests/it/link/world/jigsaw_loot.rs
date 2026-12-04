//! The loot table a processor rule appends to a block entity.

use bedrock_addon::pack::LinkOptions;

use super::super::common::{hosted, link, link_with};
use super::common::{said, texts};
use super::jigsaw::{PROCESSORS, invalid_asset_path_error, processors};

/// A processor list whose rule appends each of `tables` to a block entity.
fn appending(tables: &[&str]) -> String {
    let rules = tables
        .iter()
        .map(|table| {
            format!(
                r#"{{"output_state": {{"name": "minecraft:stone"}}, "block_entity_modifier": {{"type": "minecraft:append_loot", "loot_table": "{table}"}}}}"#
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    processors(&format!(
        r#"{{"processor_type": "minecraft:rule", "rules": [{rules}]}}"#
    ))
}

/// The loot table of the pack these tests link.
const RUIN: (&str, &str) = ("loot_tables/chests/ruin.json", r#"{"pools": []}"#);

/// The game's own lists write a table without its extension, and the path is compared in lower
/// case.
#[test]
fn a_loot_table_a_pack_has_resolves_with_or_without_its_extension_in_any_case() {
    let weather = appending(&[
        "loot_tables/chests/ruin.json",
        "loot_tables/chests/ruin",
        "Loot_Tables/Chests/Ruin.json",
    ]);
    let found = link(&[(PROCESSORS, weather.as_str()), RUIN], &[]);
    assert_eq!(said(&found, &["loot table"]), []);
}

#[test]
fn a_loot_table_nothing_has_is_an_error_with_vanilla_s_text() {
    let weather = appending(&[
        "loot_tables/chests/ruin.json",
        "loot_tables/chests/gone.json",
    ]);
    let found = link(&[(PROCESSORS, weather.as_str()), RUIN], &[]);
    assert_eq!(
        said(&found, &["loot table"]),
        [invalid_asset_path_error(
            PROCESSORS,
            "minecraft:processor_list/processors/0/rules/1/block_entity_modifier/loot_table",
            "loot table",
            "loot_tables/chests/gone.json"
        )]
    );
    assert_eq!(
        texts(&found, "loot table"),
        [
            "-> processors[0] -> rules[1] -> block_entity_modifier -> loot_table:  Invalid asset path loot_tables/chests/gone.json"
        ]
    );
}

#[test]
fn a_host_answers_for_a_loot_table_of_the_game() {
    let weather = appending(&["loot_tables/chests/gone.json"]);
    let found = link_with(
        &[(PROCESSORS, weather.as_str())],
        &[],
        hosted(&[("loot table", "loot_tables/chests/gone.json")]),
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &["loot table"]), []);
}
