//! The sounds a client biome's `minecraft:ambient_sounds` names, and the music definition of its
//! `minecraft:biome_music`.

use bedrock_addon::diagnostic::{Diagnostic, DiagnosticDetail, Diagnostics, Phase, Severity};

use super::biome_client_biome::{FILE, client, of_biomes, plains, world};
use crate::link::common::link;

const SOUNDS: (&str, &str) = (
    "sounds.json",
    r#"{"individual_named_sounds": {"sounds": {"known.sound": "x", "other.sound": "y"}}}"#,
);

fn ambient(version: &str, members: &str) -> String {
    client(
        version,
        "minecraft:plains",
        &format!(r#""minecraft:ambient_sounds": {{{members}}}"#),
    )
}

/// The `UnknownSound` findings: `(severity, JSON path below the component, kind, name)`.
fn unknown(found: &Diagnostics) -> Vec<(Severity, String, &'static str, String)> {
    of_biomes(found)
        .into_iter()
        .map(|told| {
            assert_eq!(
                (told.0, told.2, told.3.as_str(), told.4.as_str()),
                ("core/unknown_sound_worded", Phase::Link, "rp 2", FILE)
            );
            let below = told
                .5
                .strip_prefix("minecraft:client_biome/components/minecraft:ambient_sounds/")
                .expect("a member of the component")
                .to_owned();
            (told.1, below, told.6, told.7)
        })
        .collect()
}

#[test]
fn sounds_that_are_named_sounds_are_no_finding() {
    let file = ambient(
        "1.21.130",
        r#""addition": {"asset": "known.sound", "chance": 0.5}, "loop": "other.sound",
           "mood": "known.sound", "underwater_addition": {"asset": "other.sound", "chance": 1},
           "underwater_loop": "known.sound", "underwater_mood": "other.sound""#,
    );
    assert_eq!(unknown(&link(&[], &[(FILE, &file), SOUNDS])), []);
}

#[test]
fn each_of_the_six_members_is_asked() {
    let file = ambient(
        "1.21.130",
        r#""addition": {"asset": "no.a", "chance": 0.5}, "loop": "no.b", "mood": "no.c",
           "underwater_addition": {"asset": "no.d", "chance": 1},
           "underwater_loop": "no.e", "underwater_mood": "no.f""#,
    );
    let warning = |path: &str, name: &str| {
        (
            Severity::Error,
            path.to_owned(),
            "named sound",
            name.to_owned(),
        )
    };
    assert_eq!(
        unknown(&link(&[], &[(FILE, &file), SOUNDS])),
        [
            warning("addition/asset", "no.a"),
            warning("loop", "no.b"),
            warning("mood", "no.c"),
            warning("underwater_addition/asset", "no.d"),
            warning("underwater_loop", "no.e"),
            warning("underwater_mood", "no.f"),
        ]
    );
}

/// each member is a reference of its own to the game's link pass, which
/// logs each miss: a name two members share is told at both.
#[test]
fn a_name_is_told_at_each_member_and_the_empty_name_is_no_sound() {
    let file = ambient(
        "1.21.130",
        r#""loop": "missing.sound", "mood": "missing.sound", "underwater_loop": "",
           "underwater_mood": "missing.sound""#,
    );
    let at = |member: &str| {
        (
            Severity::Error,
            member.to_owned(),
            "named sound",
            "missing.sound".to_owned(),
        )
    };
    assert_eq!(
        unknown(&link(&[], &[(FILE, &file), SOUNDS])),
        [at("loop"), at("mood"), at("underwater_mood")]
    );
}

#[test]
fn a_sound_name_is_compared_with_case() {
    let file = ambient("1.21.130", r#""loop": "Known.Sound""#);
    assert_eq!(
        unknown(&link(&[], &[(FILE, &file), SOUNDS])),
        [(
            Severity::Error,
            "loop".to_owned(),
            "named sound",
            "Known.Sound".to_owned()
        )]
    );
}

#[test]
fn an_older_files_addition_is_the_name_itself_and_its_underwater_sounds_are_the_upgrades() {
    // Below 1.21.120 `addition` is a string, and the upgrade gives a biome of the game
    // the game's underwater ambience (`ambient.underwater.loop`), which this world's
    // `sounds.json` does not name: not the author's, not asked.
    let file = ambient("1.21.40", r#""addition": "no.a", "loop": "known.sound""#);
    assert_eq!(
        unknown(&link(&[], &[(FILE, &file), SOUNDS])),
        [(
            Severity::Error,
            "addition".to_owned(),
            "named sound",
            "no.a".to_owned()
        )]
    );
    // A biome of the game without the component gets one from the upgrade: not asked.
    let bare = client("1.21.40", "minecraft:plains", "");
    assert_eq!(unknown(&link(&[], &[(FILE, &bare), SOUNDS])), []);
}

#[test]
fn without_a_sounds_json_every_ambient_sound_is_unknown() {
    let file = ambient("1.21.130", r#""loop": "known.sound""#);
    assert_eq!(
        unknown(&link(&[], &[(FILE, &file)])),
        [(
            Severity::Error,
            "loop".to_owned(),
            "named sound",
            "known.sound".to_owned()
        )]
    );
}

// ---- the music definition ---------------------------------------------------------------------

// `biome_music.music_definition` is held by the game's link pass: a name nothing defines is an
// unresolved reference at the member with the validator's line.
#[cfg(all(feature = "sound_bindings", feature = "music_definitions"))]
#[test]
fn a_music_definition_nothing_defines_is_an_error_with_the_validators_line() {
    let file = plains(r#""minecraft:biome_music": {"music_definition": "no.such.music"}"#);
    let set = world(&[&[(FILE, &file)]]);
    let registry = set.resource.biomes_client();
    assert_eq!((registry.len(), registry.rejected().len()), (1, 0));
    let about_music = |finding: &&Diagnostic| {
        matches!(
            finding.detail.as_deref(),
            Some(DiagnosticDetail::Reference { id, .. }) if id == "no.such.music"
        )
    };
    let found = set.link();
    let music: Vec<_> = found
        .iter()
        .filter(about_music)
        .map(|f| {
            (
                f.code.id(),
                f.severity,
                f.location.json_path.to_string(),
                f.code.to_string(),
            )
        })
        .collect();
    assert_eq!(
        music,
        [(
            "core/unresolved_reference_worded",
            Severity::Error,
            "minecraft:client_biome/components/minecraft:biome_music/music_definition".to_owned(),
            "-> components -> minecraft:biome_music -> music_definition:  Missing referenced asset no.such.music".to_owned()
        )]
    );
}
