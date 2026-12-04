//! The sound of a `blocks.json` entry against the block sound types of `sounds.json`.

use bedrock_addon::diagnostic::{Phase, Severity};
use bedrock_addon::pack::LinkOptions;

use super::block_client::{BLOCKS, file, of, of_sounds};
use super::common::{Told, told};
use crate::link::common::{game_link as link, game_link_with as link_with, hosted};

const SOUNDS: &str = r#"{"block_sounds": {"normal": {"events": {}}, "Stone": {"events": {}}}}"#;

fn unknown(entries: &str, sounds: &str) -> Vec<Told> {
    let found = link(&[], &[(BLOCKS, &file(entries)), ("sounds.json", sounds)]);
    of(&found, "core/unknown_sound")
        .into_iter()
        .map(told)
        .collect()
}

#[test]
fn a_block_sound_type_of_sound_bindings_is_no_finding() {
    assert_eq!(
        unknown(r#""dirt": {"sound": "Stone"}, "sand": {}"#, SOUNDS),
        []
    );
}

#[test]
fn a_sound_no_block_sound_type_has_is_an_information_at_the_member() {
    // The name is compared as written: `stone` is not `Stone`. The client's only line
    // for it is at level 0 before it plays
    // the `normal` sounds: ours, an information.
    assert_eq!(
        unknown(r#""dirt": {"sound": "stone"}"#, SOUNDS),
        [(
            "core/unknown_sound",
            Severity::Info,
            Phase::Link,
            "rp 2".to_owned(),
            BLOCKS.to_owned(),
            "dirt/sound".to_owned(),
            "block sound",
            "stone".to_owned()
        )]
    );
}

#[test]
fn without_block_sounds_nothing_is_compared_with_a_host_or_without() {
    let entries = file(r#""dirt": {"sound": "squeaky"}"#);
    // A `sounds.json` without the table, and no `sounds.json` at all.
    for resource in [
        vec![
            (BLOCKS, entries.as_str()),
            ("sounds.json", r#"{"entity_sounds": {}}"#),
        ],
        vec![(BLOCKS, entries.as_str())],
    ] {
        let found = link(&[], &resource);
        assert!(of_sounds(&found).is_empty(), "{found:#?}");
        let found = link_with(&[], &resource, hosted(&[]), LinkOptions::default());
        assert!(of_sounds(&found).is_empty(), "{found:#?}");
    }
    // The game's sound types are in its own `sounds.json`: with a table on the stack a
    // host is not asked.
    let found = link_with(
        &[],
        &[(BLOCKS, &entries), ("sounds.json", SOUNDS)],
        hosted(&[("block sound", "squeaky")]),
        LinkOptions::default(),
    );
    let told: Vec<(Severity, String, &str, String)> = of(&found, "core/unknown_sound")
        .into_iter()
        .map(told)
        .map(|told| (told.1, told.5, told.6, told.7))
        .collect();
    assert_eq!(
        told,
        [(
            Severity::Info,
            "dirt/sound".to_owned(),
            "block sound",
            "squeaky".to_owned()
        )],
        "{found:#?}"
    );
}

#[test]
fn a_sound_that_is_no_string_is_the_load_s_finding_alone() {
    // A number is read as `""`, a boolean as its word; an empty string is a name.
    assert_eq!(
        unknown(r#""dirt": {"sound": 5}, "sand": {"sound": true}"#, SOUNDS),
        []
    );
    let told = unknown(
        r#""dirt": {"sound": ""}, "sand": {"sound": "true"}"#,
        SOUNDS,
    );
    let paths: Vec<&str> = told.iter().map(|said| said.5.as_str()).collect();
    assert_eq!(paths, ["dirt/sound", "sand/sound"]);
}

#[test]
fn a_legacy_key_split_onto_its_blocks_is_told_once() {
    let found = link(
        &[],
        &[
            (BLOCKS, r#"{"wool": {"sound": "squeaky"}}"#),
            ("sounds.json", SOUNDS),
        ],
    );
    let told: Vec<Told> = of(&found, "core/unknown_sound")
        .into_iter()
        .map(told)
        .collect();
    assert_eq!(told.len(), 1, "{found:#?}");
    assert_eq!(told[0].5, "wool/sound");
}
