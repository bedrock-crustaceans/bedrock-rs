//! The animation files of an emote piece: stored under the piece's id, held with the bone
//! `hip` renamed, and the first entry the one that is played.

use bedrock_addon_family_persona::{BUILTIN_PACK, PieceSource};

use crate::common::{PIECE_PACK, WAVE, builtin_pack, emote, lines, load, only};

/// The one animation file of an emote that waves, held with the renamed animations.
const WAVE_FILE: &str = r#"{ "format_version": "1.8.0", "animations": { "animation.wave": { "loop": true, "bones": { "hip": { "rotation": [0, 10, 0] }, "head": { "rotation": [1, 2, 3] } } }, "animation.other": { "bones": { "HIP": {} } } } }"#;

#[test]
fn an_emotes_animation_is_stored_under_the_pieces_id() {
    let pieces = emote(WAVE, &[("wave.animation.json", WAVE_FILE)]);
    assert_eq!(lines(&pieces), Vec::<String>::new());
    let piece = only(&pieces);
    assert_eq!(piece.animations.len(), 1);
    assert_eq!(piece.animations[0].name, "animation.wave");
    assert_eq!(
        piece.animations[0].stored_name,
        format!("animation.wave.{PIECE_PACK}")
    );
    assert_eq!(
        piece.animations[0].stored_name,
        "animation.wave.00000000-0000-4000-8000-000000000051"
    );
    assert_eq!(
        piece.animations[0].file.as_str(),
        "pieces/hat/wave.animation.json"
    );
    let emote = piece.emote.as_ref().expect("the emote's file");
    assert_eq!(emote.path.as_str(), "pieces/hat/wave.animation.json");
}

#[test]
fn every_animation_of_the_emote_file_is_held_under_the_pieces_id() {
    let pieces = emote(WAVE, &[("wave.animation.json", WAVE_FILE)]);
    let emote = only(&pieces).emote.as_ref().expect("the emote's file");
    let animations = emote
        .json
        .as_object()
        .unwrap()
        .get("animations")
        .and_then(|v| v.as_object())
        .unwrap();
    let keys: Vec<&str> = animations.keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        [
            format!("animation.wave.{PIECE_PACK}"),
            format!("animation.other.{PIECE_PACK}")
        ]
    );
}

#[test]
fn the_bone_hip_of_every_animation_is_held_as_waist_and_other_names_stay() {
    let pieces = emote(WAVE, &[("wave.animation.json", WAVE_FILE)]);
    let emote = only(&pieces).emote.as_ref().expect("the emote's file");
    let animations = emote
        .json
        .as_object()
        .unwrap()
        .get("animations")
        .and_then(|v| v.as_object())
        .unwrap();
    let bones = |animation: &str| -> Vec<String> {
        animations
            .get(&format!("{animation}.{PIECE_PACK}"))
            .and_then(|v| v.as_object())
            .and_then(|v| v.get("bones"))
            .and_then(|v| v.as_object())
            .unwrap()
            .keys()
            .map(|key| key.as_str().to_owned())
            .collect()
    };
    assert_eq!(bones("animation.wave"), ["waist", "head"]);
    // Only the name `hip`, as written.
    assert_eq!(bones("animation.other"), ["HIP"]);
}

#[test]
fn a_built_in_emote_is_stored_under_its_piece_id() {
    let id = "4c8ae710-df2e-47cd-814d-cc7bf21a3d67";
    let pack = builtin_pack(&[
        (
            "pieces/emote_wave/overhead_wave.meta.json",
            &format!(
                r#"{{ "piece_id": "{}", "piece_name": "overhead_wave", "piece_type": "persona_emote", "animation_sources": [{{ "name": "animation.overhead_wave", "animationFile": "overhead_wave.animation.json" }}] }}"#,
                id.to_uppercase()
            ),
        ),
        (
            "pieces/emote_wave/overhead_wave.animation.json",
            r#"{ "format_version": "1.8.0", "animations": { "animation.overhead_wave": {} } }"#,
        ),
        (
            "pieces/emote_wave/texts/en_US.lang",
            "persona.offer.title=Over Here!\n",
        ),
    ]);
    assert_eq!(pack.id().uuid, BUILTIN_PACK);
    let pieces = load(&pack);
    assert_eq!(lines(&pieces), Vec::<String>::new());
    assert_eq!(
        only(&pieces).animations[0].stored_name,
        format!("animation.overhead_wave.{id}")
    );
}

#[test]
fn a_first_animation_entry_that_loads_is_the_emote_and_a_later_failing_one_says_nothing() {
    let pieces = emote(
        r#"[{ "name": "animation.a", "animationFile": "a.animation.json" }, { "name": "animation.nope", "animationFile": "a.animation.json" }, { "name": "animation.c", "animationFile": "c.animation.json" }]"#,
        &[(
            "a.animation.json",
            r#"{ "animations": { "animation.a": {} } }"#,
        )],
    );
    assert!(lines(&pieces).is_empty(), "{:#?}", lines(&pieces));
    assert_eq!(
        only(&pieces)
            .emote
            .as_ref()
            .map(|emote| emote.path.as_str()),
        Some("pieces/hat/a.animation.json")
    );
}
