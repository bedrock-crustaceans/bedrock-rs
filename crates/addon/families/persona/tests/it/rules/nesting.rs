//! JSON nested up to the reader's bound is read; one level more is no JSON, in each file of a
//! piece.

use bedrock_addon_family_persona::PersonaPieces;
use bedrock_addon_json::MAX_JSON_DEPTH;

use crate::common::{META, WAVE, hat, lines, message, only, refused_at};

/// `{ "deep": [[…]] }` with `arrays` arrays inside one another.
fn nested(arrays: usize) -> String {
    format!(
        r#"{{ "deep": {}1{} }}"#,
        "[".repeat(arrays),
        "]".repeat(arrays)
    )
}

/// `"deep": [[…]]` as a member of an object, with `arrays` arrays.
fn deep_member(arrays: usize) -> String {
    format!(r#""deep": {}1{}"#, "[".repeat(arrays), "]".repeat(arrays))
}

/// An emote meta file with the one animation source `WAVE` and `extra` members after it.
fn emote_meta(extra: &str) -> String {
    format!(
        r#"{{ "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "hat", "piece_type": "persona_emote", "animation_sources": {WAVE}{extra} }}"#
    )
}

/// The syntax messages of the reader among the findings of `pieces`.
fn reader_s(pieces: &PersonaPieces) -> Vec<String> {
    pieces
        .report()
        .filter_map(|found| found.syntax_message().map(str::to_owned))
        .collect()
}

/// The message of the reader for a bracket one level too deep, after `{ "deep": ` (10 bytes) and
/// the arrays the bound allows.
fn too_deep() -> String {
    format!("nesting too deep at byte {}", 10 + MAX_JSON_DEPTH - 1)
}

#[test]
fn files_nested_at_the_readers_bound_are_read_held_and_dropped() {
    // At the bound (the root object and 127 arrays).
    let at = nested(MAX_JSON_DEPTH - 1);
    let animation = format!(
        r#"{{ "animations": {{ "animation.wave": {{}} }}, {} }}"#,
        deep_member(MAX_JSON_DEPTH - 1)
    );
    let pieces = hat(
        &emote_meta(""),
        &[
            ("hat.geometry.json", &at),
            ("hat.store_info.json", &at),
            ("wave.animation.json", &animation),
        ],
    );
    assert_eq!(
        lines(&pieces),
        [
            "info core/unrecognized_field pieces/hat/hat.store_info.json deep".to_owned(),
            "info core/missing_required_field pieces/hat/hat.store_info.json piece_store_name"
                .to_owned(),
            "info core/missing_required_field pieces/hat/hat.store_info.json piece_thumbnail"
                .to_owned(),
            "info core/unresolved_lang_key pieces/hat/hat.meta.json".to_owned(),
        ]
    );
    let piece = only(&pieces);
    assert!(piece.geometry.as_ref().unwrap().model("deep").is_some());
    assert!(piece.emote.is_some());
}

#[test]
fn a_meta_file_nested_at_the_readers_bound_is_read_and_its_deep_member_is_an_unknown_one() {
    // The 1.26.40+ reader refuses the unknown member; it is not a reader that gave up on the
    // depth.
    let animation = format!(
        r#"{{ "animations": {{ "animation.wave": {{}} }}, {} }}"#,
        deep_member(MAX_JSON_DEPTH - 1)
    );
    let deep_meta = emote_meta(&format!(", {}", deep_member(MAX_JSON_DEPTH - 1)));
    let pieces = hat(&deep_meta, &[("wave.animation.json", &animation)]);
    assert_eq!(
        refused_at(&pieces, META),
        ["error core/unrecognized_field deep"]
    );
}

#[test]
fn a_meta_file_nested_one_level_past_the_bound_is_no_json() {
    let pieces = hat(&nested(MAX_JSON_DEPTH), &[]);
    assert_eq!(
        lines(&pieces),
        [format!("error persona/meta_not_parsed {META}")]
    );
    assert!(pieces.pieces.is_empty());
    assert_eq!(reader_s(&pieces), [too_deep()]);
    assert_eq!(
        message(pieces.report().next().unwrap()),
        format!("Could not parse metafile json file {META}")
    );
}

#[test]
fn geometry_store_info_and_animation_files_nested_past_the_bound_are_no_json() {
    let past = nested(MAX_JSON_DEPTH);
    let pieces = hat(
        &emote_meta(""),
        &[
            ("hat.geometry.json", &past),
            ("hat.store_info.json", &past),
            ("wave.animation.json", &past),
        ],
    );
    assert_eq!(
        lines(&pieces),
        [
            "error persona/geometry_not_parsed pieces/hat/hat.geometry.json",
            "error persona/animation_not_in_file pieces/hat/hat.meta.json animation_sources/0/name",
            "info core/syntax pieces/hat/hat.store_info.json",
        ]
    );
    // The animation file is told as a name not in the file, without the reader's message.
    assert_eq!(reader_s(&pieces), [too_deep(), too_deep()]);
    assert_eq!(pieces.pieces.len(), 1);
}
