//! The sounds `sounds.json` binds, judged against the sound definitions of the stack by the
//! link pass: a bound sound no definition defines is an `UnknownSound`. What the load tells of
//! `sounds.json` on its own (an event key that is no level sound event, a `base` that is no
//! block sound type) the link pass does not tell again.

use bedrock_addon::diagnostic::{Diagnostic, Diagnostics, Kind, Phase, Severity};
use bedrock_addon::load::LoadOptions;

use crate::link::common::{in_file, link, stacks};

const DEFINITIONS: &str = "sounds/sound_definitions.json";
const BINDINGS: &str = "sounds.json";

const TWO_EVENTS: &str = r#"{"format_version": "1.20.20", "sound_definitions": {
    "music.game": {"category": "music"}, "dig.stone": {"category": "block"}}}"#;

/// The findings of `found` whose code is called `code`.
fn of_code<'a>(found: &'a Diagnostics, code: &str) -> Vec<&'a Diagnostic> {
    found.iter().filter(|d| d.code.id() == code).collect()
}

#[test]
fn a_bound_sound_no_definition_defines_is_an_unknown_sound() {
    let found = link(
        &[],
        &[
            (DEFINITIONS, TWO_EVENTS),
            (
                BINDINGS,
                r#"{"individual_event_sounds": {"events": {"break": "dig.stone", "hit": "dig.missing", "step": ""}},
            "block_sounds": {"stone": {"events": {"break": {"sound": "nope"}}}},
            "entity_sounds": {"defaults": {"events": {"ambient": "nope2"}},
                "entities": {"pig": {"events": {"ambient": "dig.stone"},
                    "variants": {"key": "'v'", "map": {"v": {"events": {"ambient": "nope3"}}}}}}},
            "interactive_sounds": {"entity_sounds": {"defaults": {"events": {"step": {"default": "nope4"}}}}}}"#,
            ),
        ],
    );
    let unknown: Vec<String> = of_code(&found, "core/unknown_sound")
        .iter()
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(
        unknown,
        [
            "individual_event_sounds/events/hit",
            "block_sounds/stone/events/break",
            "entity_sounds/defaults/events/ambient",
            "entity_sounds/entities/pig/variants/map/v/events/ambient",
            "interactive_sounds/entity_sounds/defaults/events/step/default"
        ]
    );
    assert!(
        of_code(&found, "core/unknown_sound")
            .iter()
            .all(|d| d.severity == Severity::Info && d.phase == Phase::Link)
    );
}

#[test]
fn nothing_is_cross_checked_without_a_sound_definitions_file() {
    let found = link(
        &[],
        &[(
            BINDINGS,
            r#"{"individual_event_sounds": {"events": {"break": "dig.stone"}}}"#,
        )],
    );
    assert!(
        found
            .iter()
            .all(|d| d.code.kind() != Kind::UnresolvedReference),
        "{found:#?}"
    );
}

/// What a finding says: code, severity, JSON path and text.
fn said(finding: &Diagnostic) -> (&'static str, Severity, String, String) {
    (
        finding.code.id(),
        finding.severity,
        finding.location.json_path.to_string(),
        finding.code.to_string(),
    )
}

/// The load findings of the sounds of a world whose resource pack has the `sounds.json`
/// `text`, and that the link pass adds none about that file.
fn loaded(text: &str) -> Vec<(&'static str, Severity, String, String)> {
    let set = stacks(&[], &[("sounds.json", text)], LoadOptions::default());
    let found: Vec<_> = set
        .resource
        .sound_bindings()
        .diagnostics()
        .map(said)
        .collect();
    for finding in set.resource.sound_bindings().diagnostics() {
        assert_ne!(finding.phase, Phase::Link, "{finding}");
    }
    let linked = set.link();
    assert!(in_file(&linked, "sounds.json").is_empty(), "{linked:?}");
    found
}

/// An event key that is no level sound event: the entry is dropped with the game's line, the
/// key lower-cased as the game compares it. A kept error: the game logs it at level 3 and keeps
/// the rest.
#[test]
fn an_event_key_that_is_no_level_sound_event_is_the_loads_kept_error() {
    let found =
        loaded(r#"{"individual_event_sounds": {"events": {"NotAnEvent": "x", "Break": "y"}}}"#);
    assert_eq!(
        found,
        [(
            "sound_bindings/not_an_event",
            Severity::Error,
            "individual_event_sounds/events/NotAnEvent".to_owned(),
            "Event name 'notanevent' is not a valid LevelSoundEvent".to_owned()
        )]
    );
}

/// A `base` that names no block sound type is an
/// `UnresolvedReference` kept error with the game's line, and one that comes back to itself a
/// `ReferenceCycle` kept error.
#[test]
fn a_base_that_is_no_block_sound_type_is_the_loads_kept_error() {
    let found = loaded(r#"{"block_sounds": {"d": {"base": "nope"}, "self": {"base": "self"}}}"#);
    assert_eq!(
        found,
        [
            (
                "sound_bindings/unknown_base",
                Severity::Error,
                "block_sounds/d/base".to_owned(),
                "Unknown block base sound 'nope'".to_owned()
            ),
            (
                "sound_bindings/recursive_base",
                Severity::Error,
                "block_sounds/self/base".to_owned(),
                "Block base sound 'self' is recursively used".to_owned()
            ),
        ]
    );
}
