//! The blocks the local lights of the deferred renderer are keyed by.

// With the block family off the rule is not compiled: the module holds the test of that, and
// the helpers of the others are unused.
#![cfg_attr(not(feature = "block_server"), allow(dead_code, unused_imports))]

use bedrock_addon::diagnostic::{Diagnostics, Phase, Severity};
use bedrock_addon::pack::LinkOptions;

use super::common::{Told, told};
use crate::link::common::{hosted, link, link_with};

const LIGHTS: &str = "local_lighting/local_lighting.json";

/// The findings at the file `path`.
fn at(found: &Diagnostics, path: &str) -> Vec<Told> {
    crate::link::common::in_file(found, path)
        .into_iter()
        .map(told)
        .collect()
}

/// Local lights for each of `blocks`.
fn lights(blocks: &[&str]) -> String {
    let members: Vec<String> = blocks
        .iter()
        .map(|block| format!(r#""{block}": {{"light_type": "point_light"}}"#))
        .collect();
    format!(
        r#"{{"format_version": "1.21.120", "minecraft:local_light_settings": {{{}}}}}"#,
        members.join(", ")
    )
}

const LAMP: &str = r#"{"format_version": "1.26.20", "minecraft:block": {"description": {"identifier": "demo:lamp"}}}"#;

fn error(block: &str) -> Told {
    (
        "deferred_settings/not_a_block",
        Severity::Error,
        Phase::Link,
        "rp 2".to_owned(),
        LIGHTS.to_owned(),
        format!("minecraft:local_light_settings/{block}"),
        "block",
        block.to_owned(),
    )
}

#[cfg(feature = "block_server")]
#[test]
fn a_light_of_a_block_a_behaviour_pack_defines_is_no_finding() {
    let found = link(
        &[("blocks/lamp.json", LAMP)],
        &[(LIGHTS, &lights(&["demo:lamp"]))],
    );
    assert_eq!(at(&found, LIGHTS), []);
}

/// Without a host the crate's list of the game's blocks answers.
#[cfg(feature = "block_server")]
#[test]
fn a_light_of_a_block_of_the_game_is_no_finding() {
    let file = lights(&["minecraft:torch"]);
    assert_eq!(at(&link(&[], &[(LIGHTS, &file)]), LIGHTS), []);
}

/// With a host, the host answers which blocks the game has: yes for a block only it knows, no
/// for one of the crate's list it lacks.
#[cfg(feature = "block_server")]
#[test]
fn with_a_host_a_light_is_of_a_block_of_the_game_when_the_host_has_it() {
    let host = || hosted(&[("block", "demo:hosted")]);
    let both = lights(&["demo:hosted", "minecraft:torch"]);
    let found = link_with(&[], &[(LIGHTS, &both)], host(), LinkOptions::default());
    assert_eq!(at(&found, LIGHTS), [error("minecraft:torch")]);
}

#[cfg(feature = "block_server")]
#[test]
fn a_light_of_no_block_is_a_kept_error_with_the_clients_text() {
    let found = link(
        &[("blocks/lamp.json", LAMP)],
        &[(LIGHTS, &lights(&["demo:lamp", "demo:nothing"]))],
    );
    assert_eq!(at(&found, LIGHTS), [error("demo:nothing")]);
    let kept_texts: Vec<(bool, String)> = crate::link::common::in_file(&found, LIGHTS)
        .iter()
        .map(|finding| (finding.kept, finding.code.to_string()))
        .collect();
    assert_eq!(
        kept_texts,
        [(true, "demo:nothing is not a block".to_owned())]
    );
}

#[cfg(not(feature = "block_server"))]
#[test]
fn without_the_block_family_no_local_light_is_checked() {
    let found = link(&[], &[(LIGHTS, &lights(&["demo:nothing"]))]);
    assert_eq!(at(&found, LIGHTS), []);
}
