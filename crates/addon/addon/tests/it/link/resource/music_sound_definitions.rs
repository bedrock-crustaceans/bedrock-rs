//! The sound events a music definition names, judged by the link pass: the `event_name` of a
//! definition is a sound definition of the category `music`.

use bedrock_addon::diagnostic::{Diagnostic, Diagnostics, Kind, Phase, Severity};

use crate::link::common::link;

const DEFINITIONS: &str = "sounds/sound_definitions.json";
const BINDINGS: &str = "sounds.json";
const MUSIC: &str = "sounds/music_definitions.json";

const TWO_EVENTS: &str = r#"{"format_version": "1.20.20", "sound_definitions": {
    "music.game": {"category": "music"}, "dig.stone": {"category": "block"}}}"#;

/// The findings of `found` whose code is called `code`.
fn of_code<'a>(found: &'a Diagnostics, code: &str) -> Vec<&'a Diagnostic> {
    found.iter().filter(|d| d.code.id() == code).collect()
}

#[test]
fn a_music_event_that_is_no_music_sound_definition_is_an_unknown_sound() {
    let found = link(
        &[],
        &[
            (DEFINITIONS, TWO_EVENTS),
            (BINDINGS, "{}"),
            (
                MUSIC,
                r#"{"game": {"event_name": "music.game"}, "end": {"event_name": "music.missing"},
            "menu": {"event_name": "dig.stone"}, "water": {}}"#,
            ),
        ],
    );
    let unknown: Vec<String> = of_code(&found, "core/unknown_sound")
        .iter()
        .map(|d| d.location.json_path.to_string())
        .collect();
    // Missing, and present under another category; an empty name is not checked.
    assert_eq!(unknown, ["end/event_name", "menu/event_name"]);
    assert!(
        of_code(&found, "core/unknown_sound")
            .iter()
            .all(|d| d.severity == Severity::Info && d.phase == Phase::Link)
    );
}

#[test]
fn nothing_is_cross_checked_without_a_sound_definitions_file() {
    let found = link(&[], &[(MUSIC, r#"{"game": {"event_name": "music.game"}}"#)]);
    assert!(
        found
            .iter()
            .all(|d| d.code.kind() != Kind::UnresolvedReference),
        "no unresolved reference in {found:#?}"
    );
}
