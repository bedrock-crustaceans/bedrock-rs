//! The findings of an emote piece: its animation sources and the animation files they name.

use bedrock_addon_core::diagnostic::{DiagnosticDetail, Severity, codes};
use bedrock_addon_family_persona::{PersonaPiece, PersonaPieces};

use crate::common::{
    META, PIECE_PACK, WAVE, Watched, emote, first, hat, line, lines, message, meta, only,
    piece_pack, refused_at, text_of,
};

/// The game's level-3 line for an emote without animation entries, after which the piece is
/// kept: a kept error.
const A5: &str = "error persona/emote_invalid pieces/hat/hat.meta.json animation_sources";

/// The channels of the bone `waist` of `animation.wave` in the emote file of `pieces`, as JSON
/// text, and the names of the animation's bones.
fn waist_of(pieces: &PersonaPieces) -> (String, Vec<String>) {
    let emote = only(pieces).emote.as_ref().expect("the emote's file");
    let bones = emote
        .json
        .as_object()
        .unwrap()
        .get("animations")
        .and_then(|v| v.as_object())
        .and_then(|v| v.get(&format!("animation.wave.{PIECE_PACK}")))
        .and_then(|v| v.as_object())
        .and_then(|v| v.get("bones"))
        .and_then(|v| v.as_object())
        .unwrap();
    let names = bones.keys().map(|key| key.as_str().to_owned()).collect();
    let waist = bedrock_addon_json::to_text(bones.get("waist").expect("a bone waist")).unwrap();
    (waist.split_whitespace().collect(), names)
}

#[test]
fn an_emote_with_a_hip_bone_before_a_waist_bone_keeps_the_waist_and_says_so() {
    // The folder says the bone `hip` is named `waist`, not what happens when the animation
    // has a `waist` already: the later of the two stands and the other is reported where it
    // was written.
    let pieces = emote(
        WAVE,
        &[(
            "wave.animation.json",
            r#"{ "animations": { "animation.wave": { "bones": { "hip": { "rotation": [1, 0, 0] }, "head": {}, "waist": { "rotation": [2, 0, 0] } } }, "animation.other": { "bones": { "waist": {}, "arm": {} } } } }"#,
        )],
    );
    assert_eq!(
        lines(&pieces),
        [
            "info core/duplicate_bone pieces/hat/wave.animation.json animations/animation.wave/bones/hip"
        ]
    );
    let (waist, names) = waist_of(&pieces);
    assert_eq!(waist, r#"{"rotation":[2,0,0]}"#);
    assert_eq!(names, ["waist", "head"]);
    let lost = pieces.report().next().unwrap();
    assert_eq!(lost.location.pack.as_ref().unwrap().id().uuid, PIECE_PACK);
}

#[test]
fn an_emote_with_a_waist_bone_before_a_hip_bone_keeps_the_hip_as_waist_and_says_so() {
    // `hip`, written later, is the bone `waist`.
    let pieces = emote(
        WAVE,
        &[(
            "wave.animation.json",
            r#"{ "animations": { "animation.wave": { "bones": { "waist": { "rotation": [2, 0, 0] }, "head": {}, "hip": { "rotation": [1, 0, 0] } } } } }"#,
        )],
    );
    assert_eq!(
        lines(&pieces),
        [
            "info core/duplicate_bone pieces/hat/wave.animation.json animations/animation.wave/bones/waist"
        ]
    );
    let (waist, names) = waist_of(&pieces);
    assert_eq!(waist, r#"{"rotation":[1,0,0]}"#);
    assert_eq!(names, ["waist", "head"]);
}

#[test]
fn every_animation_of_an_emote_file_loses_a_duplicate_bone_and_says_so() {
    // The rewrite is of the file (the fixed rewrites: bone `hip` → `waist`, every
    // `animations` key renamed), not of the one animation the meta file names: an animation
    // beside the emote's is stored with it and loses a bone the same way, with its finding.
    let pieces = emote(
        WAVE,
        &[(
            "wave.animation.json",
            r#"{ "animations": { "animation.wave": { "bones": { "hip": {}, "waist": {} } }, "animation.other": { "bones": { "waist": { "rotation": [2, 0, 0] }, "hip": { "rotation": [1, 0, 0] } } }, "animation.third": { "bones": { "hip": {} } } } }"#,
        )],
    );
    assert_eq!(
        lines(&pieces),
        [
            "info core/duplicate_bone pieces/hat/wave.animation.json animations/animation.wave/bones/hip",
            "info core/duplicate_bone pieces/hat/wave.animation.json animations/animation.other/bones/waist",
        ]
    );
}

/// A missing animation file and a name the file lacks are the emote parser's level-3 lines,
/// after which the piece is kept: kept errors.
#[test]
fn a_missing_animation_file_and_a_name_not_in_the_file_are_kept_errors() {
    let missing = emote(WAVE, &[]);
    let unnamed = emote(
        WAVE,
        &[(
            "wave.animation.json",
            r#"{ "animations": { "animation.other": {} } }"#,
        )],
    );
    for pieces in [&missing, &unnamed] {
        assert_eq!(pieces.pieces.len(), 1);
        let errors: Vec<_> = pieces
            .report()
            .filter(|found| found.severity == Severity::Error)
            .collect();
        // The entry's line alone: an emote with no entry has the other finding.
        assert_eq!(errors.len(), 1, "{:#?}", lines(pieces));
        assert!(errors.iter().all(|found| found.kept), "{errors:#?}");
    }
}

#[test]
fn an_animation_file_that_is_not_there_is_missing() {
    let pieces = emote(WAVE, &[]);
    assert_eq!(
        lines(&pieces),
        [format!(
            "error persona/animation_file_missing {META} animation_sources/0/animationFile"
        )]
    );
    assert_eq!(
        text_of(&pieces, "persona/animation_file_missing"),
        format!(
            "Trying to parse emote {PIECE_PACK} with missing anim file: pieces/hat/wave.animation.json"
        )
    );
    assert!(only(&pieces).animations.is_empty());
    assert!(only(&pieces).emote.is_none());
}

#[test]
fn an_animation_file_that_cannot_be_read_is_missing() {
    let pack = piece_pack(&[
        (
            META,
            &format!(
                r#"{{ "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "hat", "piece_type": "persona_emote", "animation_sources": {WAVE} }}"#
            ),
        ),
        (
            "pieces/hat/wave.animation.json",
            r#"{ "animations": { "animation.wave": {} } }"#,
        ),
        ("texts/en_US.lang", "persona.hat.title=Hat\n"),
    ]);
    let watched = Watched::new(&pack, &["pieces/hat/wave.animation.json"]);
    let pieces = PersonaPiece::load_all(&watched);
    assert_eq!(
        lines(&pieces),
        [format!(
            "error persona/animation_file_missing {META} animation_sources/0/animationFile"
        )]
    );
    assert!(
        pieces
            .report()
            .any(|found| found.code.id() == "persona/animation_file_missing"
                && matches!(
                    found.detail.as_deref(),
                    Some(DiagnosticDetail::Io(std::io::ErrorKind::PermissionDenied))
                ))
    );
}

#[test]
fn an_animation_file_the_pack_does_not_list_is_never_asked_for() {
    let pack = piece_pack(&[
        (
            META,
            &format!(
                r#"{{ "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "hat", "piece_type": "persona_emote", "animation_sources": {WAVE} }}"#
            ),
        ),
        ("texts/en_US.lang", "persona.hat.title=Hat\n"),
    ]);
    // A source that would answer otherwise if it were asked.
    let watched = Watched::new(&pack, &["pieces/hat/wave.animation.json"]);
    let pieces = PersonaPiece::load_all(&watched);
    assert_eq!(
        lines(&pieces),
        [format!(
            "error persona/animation_file_missing {META} animation_sources/0/animationFile"
        )]
    );
    assert!(
        pieces
            .report()
            .any(|found| found.code.id() == "persona/animation_file_missing"
                && matches!(
                    found.detail.as_deref(),
                    Some(DiagnosticDetail::Io(std::io::ErrorKind::NotFound))
                ))
    );
    assert_eq!(watched.reads_in_order(), [META, "texts/en_US.lang"]);
}

/// 1.26.60 has no line for the file itself: the emote parser loads it and, holding no
/// animation of the name, logs that the name is not in the file.
#[test]
fn an_animation_file_that_is_no_json_object_is_told_as_a_name_not_in_the_file() {
    for text in ["[]", "{", "3", ""] {
        let pieces = emote(WAVE, &[("wave.animation.json", text)]);
        assert_eq!(
            lines(&pieces),
            [format!(
                "error persona/animation_not_in_file {META} animation_sources/0/name"
            )],
            "{text}"
        );
        assert_eq!(
            text_of(&pieces, "persona/animation_not_in_file"),
            format!(
                "Animation animation.wave declared by emote piece {PIECE_PACK} was not found in file pieces/hat/wave.animation.json"
            )
        );
    }
}

/// As a file that is no JSON object: told as a name not in the file.
#[test]
fn an_animation_file_without_animations_is_told_as_a_name_not_in_the_file() {
    for text in [
        r#"{ "format_version": "1.8.0" }"#,
        r#"{ "format_version": "1.8.0", "animations": null }"#,
    ] {
        let pieces = emote(WAVE, &[("wave.animation.json", text)]);
        assert_eq!(
            lines(&pieces),
            [format!(
                "error persona/animation_not_in_file {META} animation_sources/0/name"
            )],
            "{text}"
        );
    }
}

#[test]
fn a_name_that_is_no_animation_of_the_file_is_told() {
    let pieces = emote(
        r#"[{ "name": "animation.nope", "animationFile": "wave.animation.json" }]"#,
        &[(
            "wave.animation.json",
            r#"{ "animations": { "animation.wave": {} } }"#,
        )],
    );
    assert_eq!(
        lines(&pieces),
        [format!(
            "error persona/animation_not_in_file {META} animation_sources/0/name"
        )]
    );
    assert_eq!(
        text_of(&pieces, "persona/animation_not_in_file"),
        format!(
            "Animation animation.nope declared by emote piece {PIECE_PACK} was not found in file pieces/hat/wave.animation.json"
        )
    );
}

#[test]
fn an_animations_member_that_is_no_object_holds_no_animation() {
    let pieces = emote(WAVE, &[("wave.animation.json", r#"{ "animations": [] }"#)]);
    assert_eq!(
        lines(&pieces),
        [format!(
            "error persona/animation_not_in_file {META} animation_sources/0/name"
        )]
    );
}

#[test]
fn an_emote_without_animation_sources_is_told() {
    let pieces = hat(
        r#"{ "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "hat", "piece_type": "persona_emote" }"#,
        &[],
    );
    assert_eq!(lines(&pieces), [A5]);
}

#[test]
fn an_emote_with_an_empty_list_of_animation_sources_is_told() {
    let pieces = emote("[]", &[]);
    assert_eq!(lines(&pieces), [A5]);
}

#[test]
fn an_emote_without_animations_stays_loaded_as_a_kept_error_with_the_games_text() {
    // The emote parser logs "Trying to parse invalid emote animation definition with pieceId
    // %s" at level 3 and returns: a kept error. The piece is kept: it is the emote that cannot
    // be played.
    let pieces = emote("[]", &[]);
    assert_eq!(pieces.pieces.len(), 1);
    let a5 = pieces
        .report()
        .find(|found| line(found) == A5)
        .expect("the A5 finding");
    assert!(a5.kept && !a5.rejects(), "{a5:?}");
    assert_eq!(
        message(a5),
        format!("Trying to parse invalid emote animation definition with pieceId {PIECE_PACK}")
    );
}

#[test]
fn the_animation_file_key_is_animation_file_in_camel_case() {
    // `animation_file` is no member of an animation source, and `animationFile` is required.
    let pieces = emote(
        r#"[{ "name": "animation.wave", "animation_file": "wave.animation.json" }]"#,
        &[(
            "wave.animation.json",
            r#"{ "animations": { "animation.wave": {} } }"#,
        )],
    );
    assert_eq!(
        refused_at(&pieces, META),
        [
            "error core/unrecognized_field animation_sources/0/animation_file",
            "error core/missing_required_field animation_sources/0/animationFile",
        ]
    );
}

#[test]
fn an_empty_animation_file_name_is_joined_to_the_folder_as_the_game_joins_it() {
    let pieces = emote(
        r#"[{ "name": "animation.wave", "animationFile": "" }]"#,
        &[(
            "wave.animation.json",
            r#"{ "animations": { "animation.wave": {} } }"#,
        )],
    );
    assert_eq!(
        text_of(&pieces, "persona/animation_file_missing"),
        format!("Trying to parse emote {PIECE_PACK} with missing anim file: pieces/hat/")
    );
}

#[test]
fn of_several_animations_a_failing_first_is_told_and_leaves_no_emote() {
    // The emote parser checks and plays the first entry alone: a first entry that fails is
    // told and leaves no emote, the later ones are not tried.
    let pieces = emote(
        r#"[{ "name": "animation.nope", "animationFile": "a.animation.json" }, { "name": "animation.b", "animationFile": "b.animation.json" }, { "name": "animation.a", "animationFile": "a.animation.json" }, { "name": "animation.c", "animationFile": "c.animation.json" }]"#,
        &[
            (
                "a.animation.json",
                r#"{ "animations": { "animation.a": {} } }"#,
            ),
            (
                "b.animation.json",
                r#"{ "animations": { "animation.b": {} } }"#,
            ),
        ],
    );
    assert_eq!(
        lines(&pieces),
        [format!(
            "error persona/animation_not_in_file {META} animation_sources/0/name"
        )]
    );
    let piece = only(&pieces);
    let names: Vec<&str> = piece
        .animations
        .iter()
        .map(|animation| animation.name.as_str())
        .collect();
    assert_eq!(names, ["animation.b", "animation.a"]);
    assert!(piece.emote.is_none());
}

/// The emote parser runs for an emote alone: the animations of
/// a piece of another type are not checked and not told.
#[test]
fn the_animations_of_a_piece_that_is_no_emote_are_not_checked() {
    let pieces = hat(
        &format!(
            r#"{{ "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "hat", "piece_type": "persona_capes", "animation_sources": {WAVE} }}"#
        ),
        &[("wave.animation.json", "[]")],
    );
    // The member's own note (the meta reader ignores it for this type) and nothing else.
    assert_eq!(
        lines(&pieces),
        ["info core/ignored_member pieces/hat/hat.meta.json animation_sources"]
    );
}

#[test]
fn animation_sources_of_a_piece_that_is_no_emote_are_told_as_an_ignored_member() {
    let pieces = hat(
        &meta(
            r#""animation_sources": [{ "name": "animation.wave", "animationFile": "wave.animation.json" }]"#,
        ),
        &[(
            "wave.animation.json",
            r#"{ "animations": { "animation.wave": {} } }"#,
        )],
    );
    assert_eq!(
        lines(&pieces),
        [format!("info core/ignored_member {META} animation_sources")]
    );
    assert!(first(&pieces, "core/ignored_member").is(&codes::IGNORED_MEMBER));
}

#[test]
fn the_animation_entries_of_a_piece_that_is_no_emote_are_kept_and_never_played() {
    let pieces = hat(
        &meta(
            r#""animation_sources": [{ "name": "animation.wave", "animationFile": "wave.animation.json" }]"#,
        ),
        &[(
            "wave.animation.json",
            r#"{ "animations": { "animation.wave": {} } }"#,
        )],
    );
    assert_eq!(only(&pieces).animations.len(), 1);
    assert!(only(&pieces).emote.is_none());
}
