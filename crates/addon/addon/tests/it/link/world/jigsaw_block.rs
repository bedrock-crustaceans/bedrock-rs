//! The blocks of a processor list: the blocks a processor ignores, matches and outputs.

use bedrock_addon::pack::LinkOptions;

use super::super::common::{hosted, link, link_with};
use super::common::{block, said, texts};
use super::jigsaw::{PROCESSORS, block_missing_error, processors};

/// A processor list that names `block` in every member of a processor that names a block.
fn naming(block: &str) -> String {
    processors(&format!(
        r#"{{"processor_type": "minecraft:block_ignore", "blocks": ["{block}"]}}, {{"processor_type": "minecraft:rule", "rules": [{{"input_predicate": {{"predicate_type": "minecraft:block_match", "block": "{block}"}}, "location_predicate": {{"predicate_type": "minecraft:random_block_match", "block": "{block}", "probability": 0.5}}, "output_state": {{"name": "{block}"}}}}, {{"input_predicate": {{"predicate_type": "minecraft:blockstate_match", "block_state": {{"name": "{block}"}}}}, "output_state": {{"name": "minecraft:stone"}}}}]}}"#
    ))
}

#[test]
fn a_block_of_a_processor_a_pack_defines_or_the_game_has_resolves() {
    let lamp = block("demo:lamp");
    for known in ["demo:lamp", "minecraft:gravel"] {
        let weather = naming(known);
        let found = link(
            &[("blocks/lamp.json", lamp.as_str()), (PROCESSORS, &weather)],
            &[],
        );
        assert_eq!(said(&found, &["block"]), [], "{known}");
    }
}

#[test]
fn a_block_nothing_defines_is_an_error_at_each_member() {
    let weather = naming("demo:lamp");
    // The game's validator lines beside the blocks of the rules are
    // `linked_asset_validator.rs`'s.
    let all = link(&[(PROCESSORS, weather.as_str())], &[]);
    let found = crate::link::common::without_validator_lines(&all);
    let at = |member: &str| format!("minecraft:processor_list/processors/{member}");
    assert_eq!(
        said(&found, &["block"]),
        [
            block_missing_error(PROCESSORS, &at("0/blocks/0"), "block", "demo:lamp"),
            block_missing_error(
                PROCESSORS,
                &at("1/rules/0/input_predicate/block"),
                "block",
                "demo:lamp"
            ),
            block_missing_error(
                PROCESSORS,
                &at("1/rules/0/location_predicate/block"),
                "block",
                "demo:lamp"
            ),
            block_missing_error(
                PROCESSORS,
                &at("1/rules/0/output_state"),
                "block",
                "demo:lamp"
            ),
            block_missing_error(
                PROCESSORS,
                &at("1/rules/1/input_predicate/block_state"),
                "block",
                "demo:lamp"
            ),
        ]
    );
    assert_eq!(texts(&found, "block")[0], "Cannot find block 'demo:lamp'");
}

#[test]
fn a_host_answers_for_a_block_of_a_processor() {
    let weather = naming("demo:lamp");
    let found = link_with(
        &[(PROCESSORS, weather.as_str())],
        &[],
        hosted(&[("block", "demo:lamp"), ("block", "minecraft:stone")]),
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &["block"]), []);
}
