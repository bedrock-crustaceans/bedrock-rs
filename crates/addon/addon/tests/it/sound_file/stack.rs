//! The audio files of a pack stack (`sound_files()`): which file a name resolves to, which are
//! shadowed and which are ignored. Every rule here is this crate's own: the game checks nothing
//! at load. The names a sound definition has of these files are judged by the link pass, in
//! `sound_definitions_client/link.rs`.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::families::sound_file::AudioExt;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{Pack, PackOrigin, PackStack, Resource};

use super::common::{
    DEFINITIONS, describe, expect_clean, files, found, fsb, pack_with_origin, plays, stack_of,
    vorbis, wav,
};

fn stack(packs: Vec<Pack>) -> PackStack<Resource> {
    stack_of(packs, LoadOptions::default())
}

#[test]
fn a_name_is_probed_fsb_then_ogg_then_wav() {
    let stack = stack(vec![files(
        10,
        &[
            (DEFINITIONS, plays(&["sounds/x"]).into_bytes()),
            ("sounds/x.wav", wav()),
            ("sounds/x.ogg", vorbis()),
            ("sounds/x.fsb", fsb(1)),
        ],
    )]);
    let winner = stack.sound_files().get("sounds/x").unwrap();
    assert_eq!(
        (winner.path.as_str(), winner.ext),
        ("sounds/x.fsb", AudioExt::Fsb)
    );
}

#[test]
fn the_files_a_winner_hides_are_shadowed_and_noted() {
    let stack = stack(vec![files(
        10,
        &[
            (DEFINITIONS, plays(&["sounds/x"]).into_bytes()),
            ("sounds/x.wav", wav()),
            ("sounds/x.ogg", vorbis()),
            ("sounds/x.fsb", fsb(1)),
        ],
    )]);
    let sounds = stack.sound_files();
    let hidden: Vec<(&str, &str)> = sounds
        .shadowed
        .iter()
        .map(|(loser, winner)| (loser.path.as_str(), winner.path.as_str()))
        .collect();
    assert_eq!(
        hidden,
        [
            ("sounds/x.ogg", "sounds/x.fsb"),
            ("sounds/x.wav", "sounds/x.fsb")
        ]
    );
    let shadowed = found(sounds, "core/shadowed_definition");
    assert_eq!(shadowed.len(), 2);
    assert!(shadowed.iter().all(|d| d.severity == Severity::Info));
    assert_eq!(sounds.findings().count(), 2, "{:#?}", describe(sounds));
}

#[test]
fn without_an_fsb_the_ogg_comes_first() {
    let stack = stack(vec![files(
        10,
        &[("sounds/x.wav", wav()), ("sounds/x.ogg", vorbis())],
    )]);
    assert_eq!(
        stack.sound_files().get("sounds/x").unwrap().ext,
        AudioExt::Ogg
    );
}

#[test]
fn the_top_pack_beats_the_extension() {
    let stack = stack(vec![
        files(
            10,
            &[
                ("sounds/x.fsb", fsb(1)),
                (DEFINITIONS, plays(&["sounds/x"]).into_bytes()),
            ],
        ),
        files(20, &[("sounds/x.wav", wav())]),
    ]);
    let sounds = stack.sound_files();
    let winner = sounds.get("sounds/x").unwrap();
    assert_eq!(winner.path.as_str(), "sounds/x.wav");
    assert_eq!(winner.pack.index(), Some(0));
    assert!(sounds.shadowed.is_empty());
    assert_eq!(sounds.findings().count(), 0, "{:#?}", describe(sounds));
}

#[test]
fn a_file_of_another_extension_is_never_loaded() {
    let stack = stack(vec![files(
        10,
        &[
            (DEFINITIONS, plays(&["sounds/x"]).into_bytes()),
            ("sounds/x.mp3", b"ID3".to_vec()),
            ("sounds/y.OGG", vorbis()),
            ("sounds/notes.json", b"{}".to_vec()),
        ],
    )]);
    let sounds = stack.sound_files();
    let ignored: Vec<&str> = sounds
        .ignored
        .iter()
        .map(|(_, path)| path.as_str())
        .collect();
    assert_eq!(ignored, ["sounds/x.mp3", "sounds/y.OGG"]);
    let infos = found(sounds, "core/ignored_file");
    assert_eq!(infos.len(), 2);
    assert!(infos.iter().all(|d| d.severity == Severity::Info));
    assert!(sounds.by_name.is_empty());
}

/// The load reads no audio file, so a file whose bytes are none of its extension's container
/// is not noticed. The sniff of `AudioContainer` is what a host that has the bytes asks.
#[test]
fn the_container_of_a_file_is_not_checked_at_load() {
    let stack = stack(vec![files(
        10,
        &[
            ("sounds/mp3.ogg", b"ID3".to_vec()),
            ("sounds/empty.fsb", Vec::new()),
            ("sounds/two.fsb", fsb(2)),
        ],
    )]);
    let sounds = stack.sound_files();
    assert_eq!(sounds.by_name.len(), 3);
    assert_eq!(sounds.findings().count(), 0, "{:#?}", describe(sounds));
}

#[test]
fn a_file_of_a_higher_pack_and_a_lower_packs_are_one_name() {
    let stack = stack(vec![
        files(10, &[("sounds/a/x.ogg", vorbis()), ("sounds/b.wav", wav())]),
        files(20, &[("sounds/a/x.fsb", fsb(1))]),
    ]);
    let sounds = stack.sound_files();
    assert_eq!(sounds.by_name.len(), 2);
    let winner = sounds.get("sounds/a/x").unwrap();
    assert_eq!((winner.pack.index(), winner.ext), (Some(0), AudioExt::Fsb));
    assert!(sounds.shadowed.is_empty());
    assert_eq!(sounds.findings().count(), 0);
}

const BASE_GAME_FILES: &[(&str, &[u8])] = &[
    (
        DEFINITIONS,
        br#"{"format_version": "1.20.20", "sound_definitions": {"a": {"sounds": ["sounds/x"]}}}"#,
    ),
    ("sounds/x.ogg", b"ID3"),
    ("sounds/x.wav", b"ID3"),
    ("sounds/y.mp3", b"ID3"),
];

/// The audio of the client's own pack resolves names and gets no finding of its own.
#[test]
fn the_audio_of_a_base_game_pack_is_listed_and_not_judged() {
    let stack = PackStack::<Resource>::of(
        vec![pack_with_origin(10, PackOrigin::Package, BASE_GAME_FILES)],
        LoadOptions::default(),
    )
    .unwrap();
    let sounds = stack.sound_files();
    assert_eq!(sounds.by_name.len(), 1);
    assert!(sounds.ignored.is_empty());
    assert_eq!(sounds.shadowed.len(), 1);
    expect_clean(sounds);
}

/// The same files in a served pack are ignored and shadowed, and said so.
#[test]
fn the_same_files_in_a_served_pack_are_ignored_and_shadowed_and_noted() {
    let stack = PackStack::<Resource>::of(
        vec![pack_with_origin(10, PackOrigin::User, BASE_GAME_FILES)],
        LoadOptions::default(),
    )
    .unwrap();
    let sounds = stack.sound_files();
    assert_eq!(sounds.by_name.len(), 1);
    assert_eq!(sounds.ignored.len(), 1);
    assert_eq!(
        found(sounds, "core/ignored_file").len(),
        1,
        "{:#?}",
        describe(sounds)
    );
    assert_eq!(found(sounds, "core/shadowed_definition").len(), 1);
    assert_eq!(sounds.findings().count(), 2);
}

#[test]
fn no_file_in_the_stack_is_an_empty_listing_without_findings() {
    let stack = super::common::copies("textures/readme.txt", &["x"]);
    let sounds = stack.sound_files();
    expect_clean(sounds);
    assert!(sounds.by_name.is_empty());
}
