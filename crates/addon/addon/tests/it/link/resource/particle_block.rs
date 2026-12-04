//! The blocks a particle expires in, or outside of, are blocks.

use bedrock_addon::diagnostic::Diagnostic;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::particle::{
    COMPONENTS, Said, all_said, components, effect, error, legacy_effect, linked_with, placed,
};
use crate::link::common::hosted;

const LAMP: &str = r#"{"format_version": "1.26.20", "minecraft:block": {"description": {"identifier": "demo:lamp", "states": {}}, "components": {}}}"#;

fn expires(inside: &str, outside: &str) -> String {
    effect(&components(&format!(
        r#""minecraft:particle_expire_if_in_blocks": [{inside}], "minecraft:particle_expire_if_not_in_blocks": [{outside}]"#
    )))
}

fn block(component: &str, index: usize, name: &str) -> Said {
    let path = format!("{COMPONENTS}/minecraft:{component}/{index}");
    // The game's link pass holds each name.
    error("core/unresolved_reference_worded", &path, "block", name)
}

fn with_lamp(text: &str, load: LoadOptions) -> Vec<Diagnostic> {
    let behavior = [("blocks/lamp.json", LAMP)];
    linked_with(text, &behavior, load, LinkOptions::default())
}

#[test]
fn a_block_a_pack_defines_or_the_game_has_is_no_finding() {
    let text = expires(
        r#""demo:lamp", "minecraft:water", "stone""#,
        r#""minecraft:air", "demo:lamp""#,
    );
    assert_eq!(all_said(&with_lamp(&text, LoadOptions::default())), []);
}

/// Behind a name that is no string, which the reader of an effect below 1.20.80 leaves
/// out.
#[test]
fn a_block_behind_an_element_the_older_reader_leaves_out_is_at_the_index_of_the_file() {
    let text = legacy_effect(&components(
        r#""minecraft:particle_expire_if_in_blocks": [7, "demo:lamp", {}, "demo:no_such_block"], "minecraft:particle_expire_if_not_in_blocks": [7, "demo:other"]"#,
    ));
    assert_eq!(
        all_said(&with_lamp(&text, LoadOptions::default())),
        [
            block("particle_expire_if_in_blocks", 3, "demo:no_such_block"),
            block("particle_expire_if_not_in_blocks", 1, "demo:other"),
        ]
    );
}

#[test]
fn a_block_nothing_defines_is_an_unresolved_reference_in_either_list() {
    let text = expires(
        r#""demo:lamp", "demo:no_such_block""#,
        r#""demo:other", "minecraft:water", "minecraft:no_such_block""#,
    );
    let found = with_lamp(&text, LoadOptions::default());
    placed(&found);
    assert_eq!(
        all_said(&found),
        [
            block("particle_expire_if_in_blocks", 1, "demo:no_such_block"),
            block("particle_expire_if_not_in_blocks", 0, "demo:other"),
            block(
                "particle_expire_if_not_in_blocks",
                2,
                "minecraft:no_such_block"
            ),
        ]
    );
}

/// A name without a namespace is a block of `minecraft`, so the pack's `lamp` is not it.
#[test]
fn a_bare_block_name_is_one_of_minecraft() {
    let text = expires(r#""water", "lamp""#, "");
    assert_eq!(
        all_said(&with_lamp(&text, LoadOptions::default())),
        [block("particle_expire_if_in_blocks", 1, "lamp")]
    );
}

#[test]
fn a_host_answers_for_the_blocks_of_the_game_yes_or_no() {
    let text = expires(r#""demo:lamp", "minecraft:water", "minecraft:future""#, "");
    let host = hosted(&[("block", "minecraft:future")]);
    assert_eq!(
        all_said(&with_lamp(&text, host)),
        [block("particle_expire_if_in_blocks", 1, "minecraft:water")]
    );
}
