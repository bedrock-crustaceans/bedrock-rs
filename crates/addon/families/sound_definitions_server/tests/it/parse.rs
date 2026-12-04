//! Reading a server sound definitions document on its own: its members, the conversions of its
//! durations and the input that is refused.

use bedrock_addon_core::id::SoundEventName;
use bedrock_addon_family_sound_definitions_server::{DurationMode, SoundDuration, TagValueList};

use super::common::*;

#[test]
fn a_full_definition_reads_every_member() {
    let document = loads(&file(FULL));
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        lines(document.diagnostics())
    );
    let theme = &document.0[0];
    assert_eq!(theme.id(), SoundEventName::parse("demo:boss_theme"));
    assert_eq!(theme.duration(), Some(SoundDuration::Millis(184_500)));
    assert_eq!(
        theme.duration_info.as_ref().unwrap().mode,
        DurationMode::RealTime
    );
    let tags = theme.tags.as_ref().unwrap();
    assert_eq!(tags["demo:area"], TagValueList::One("arena".to_owned()));
    assert_eq!(tags["demo:area"].as_slice(), ["arena"]);
    assert_eq!(tags["demo:phase"].as_slice(), ["one", "two"]);
    let music = theme.music_info.as_ref().unwrap();
    assert_eq!(music.title.as_ref().unwrap(), "Boss Theme");
    assert_eq!(music.genres.as_ref().unwrap()[0], "orchestral");
    assert_eq!(theme.broadcast_range.unwrap(), 64.0);
}

fn duration(mode: &str, seconds: &str) -> SoundDuration {
    let text = file(&format!(
        r#"{{"sound_event_name": "demo:x", "duration_info": {{"mode": "{mode}", "seconds": {seconds}}}}}"#
    ));
    loads(&text).0[0].duration().unwrap()
}

#[test]
fn a_duration_converts_to_ticks_or_milliseconds_truncating() {
    assert_eq!(duration("game_time", "2.5"), SoundDuration::Ticks(50));
    assert_eq!(duration("game_time", "0.07"), SoundDuration::Ticks(1));
    assert_eq!(duration("real_time", "1.2345"), SoundDuration::Millis(1234));
}

#[test]
fn a_duration_that_overflows_is_the_minimum_not_saturation() {
    assert_eq!(
        duration("game_time", "1.0e9"),
        SoundDuration::Ticks(i32::MIN)
    );
    assert_eq!(
        duration("real_time", "1.0e17"),
        SoundDuration::Millis(i64::MIN)
    );
    // A product of exactly 2^31 is already out of range (107374184 × 20 rounds to it in f32).
    assert_eq!(
        duration("game_time", "107374184"),
        SoundDuration::Ticks(i32::MIN)
    );
    assert_eq!(
        duration("game_time", "-1.0e9"),
        SoundDuration::Ticks(i32::MIN)
    );
    assert_eq!(
        duration("real_time", "-1.0e17"),
        SoundDuration::Millis(i64::MIN)
    );
}

#[test]
fn a_duration_that_fits_converts_exactly() {
    // `0.1f32 * 20.0f32` is exactly 2.0.
    assert_eq!(duration("game_time", "0.1"), SoundDuration::Ticks(2));
    // The largest products that still fit.
    assert_eq!(
        duration("game_time", "100000000"),
        SoundDuration::Ticks(2_000_000_000)
    );
}

#[test]
fn an_empty_array_is_an_empty_document() {
    let document =
        loads(r#"{"format_version": "1.26.60", "minecraft:server_sound_definitions": []}"#);
    assert!(document.0.is_empty() && document.diagnostics().is_empty());
}

/// The loader's input is a document input, so a `null` member is present and fails its type
/// (0x8), the `std::optional` ones too.
#[test]
fn an_optional_member_written_as_null_rejects_the_file() {
    for (definition, at) in [
        (
            r#"{"sound_event_name": "demo:x", "duration_info": null}"#,
            "minecraft:server_sound_definitions/0/duration_info",
        ),
        (
            r#"{"sound_event_name": "demo:x", "music_info": null}"#,
            "minecraft:server_sound_definitions/0/music_info",
        ),
        (
            r#"{"sound_event_name": "demo:x", "tags": null}"#,
            "minecraft:server_sound_definitions/0/tags",
        ),
        (
            r#"{"sound_event_name": "demo:x", "broadcast_range": null}"#,
            "minecraft:server_sound_definitions/0/broadcast_range",
        ),
        (
            r#"{"sound_event_name": "demo:x", "music_info": {"artist": null}}"#,
            "minecraft:server_sound_definitions/0/music_info/artist",
        ),
        (
            r#"{"sound_event_name": "demo:x", "music_info": {"genres": null}}"#,
            "minecraft:server_sound_definitions/0/music_info/genres",
        ),
    ] {
        let diagnostics = rejected(&file(definition));
        one_error(&diagnostics, "core/invalid_type", "");
        assert_eq!(
            diagnostics
                .iter()
                .next()
                .unwrap()
                .location
                .json_path
                .to_string(),
            at,
            "{definition}"
        );
    }
}

#[test]
fn a_required_member_written_as_null_rejects_the_file() {
    for definition in [
        r#"{"sound_event_name": null}"#,
        r#"{"sound_event_name": "demo:x", "duration_info": {"mode": "game_time", "seconds": null}}"#,
    ] {
        let diagnostics = rejected(&file(definition));
        assert!(diagnostics.has_errors(), "{definition}");
    }
}

#[test]
fn a_third_member_is_refused() {
    let text = format!(
        r#"{{"format_version": "1.26.60", "minecraft:server_sound_definitions": [{CLICK}], "sound_definitions": {{}}}}"#
    );
    one_error(
        &rejected(&text),
        "core/document_member_count",
        "A Minecraft Document must have exactly two members: \"format_version\" and a payload member",
    );
}

/// The strict mask is 0xfffc; the game writes the load failure to the content log, area Sound.
#[test]
fn an_unknown_member_rejects_the_file_and_is_reported() {
    let text = file(&format!(
        r#"{CLICK}, {{"sound_event_name": "demo:two", "volume": 1.0}}"#
    ));
    let diagnostics = rejected(&text);
    one_error(&diagnostics, "core/unrecognized_field", "");
    let at = diagnostics
        .iter()
        .next()
        .unwrap()
        .location
        .json_path
        .to_string();
    assert_eq!(at, "minecraft:server_sound_definitions/1/volume");
}

#[test]
fn an_unknown_member_is_refused_at_every_level() {
    for nested in [
        r#"{"sound_event_name": "demo:x", "duration_info": {"mode": "game_time", "seconds": 1, "extra": 1}}"#,
        r#"{"sound_event_name": "demo:x", "music_info": {"album": "a"}}"#,
    ] {
        one_error(&rejected(&file(nested)), "core/unrecognized_field", "");
    }
}

#[test]
fn a_duration_mode_that_is_none_of_the_two_is_refused() {
    let text = file(
        r#"{"sound_event_name": "demo:x", "duration_info": { "mode": "wall_time", "seconds": 3 }}"#,
    );
    one_error(&rejected(&text), "core/invalid_enum_value", "");
}

#[test]
fn a_definition_without_its_required_members_is_refused() {
    for text in [
        r#"{"sound_event_name": "demo:x", "duration_info": { "mode": "game_time" }}"#,
        r#"{"sound_event_name": "demo:x", "duration_info": { "seconds": 1 }}"#,
        r#"{"duration_info": { "mode": "game_time", "seconds": 1 }}"#,
    ] {
        one_error(&rejected(&file(text)), "core/missing_required_field", "");
    }
}

#[test]
fn the_payload_must_be_an_array_of_objects() {
    for payload in [r#"{"a": 1}"#, "5", r#"["demo:x"]"#] {
        let text = format!(
            r#"{{"format_version": "1.26.60", "minecraft:server_sound_definitions": {payload}}}"#
        );
        one_error(&rejected(&text), "core/invalid_type", "");
    }
}

#[test]
fn a_member_of_the_wrong_type_is_refused() {
    for definition in [
        r#"{"sound_event_name": 5}"#,
        r#"{"sound_event_name": "demo:x", "broadcast_range": "far"}"#,
        r#"{"sound_event_name": "demo:x", "duration_info": {"mode": "game_time", "seconds": "3"}}"#,
        r#"{"sound_event_name": "demo:x", "music_info": {"genres": "rock"}}"#,
    ] {
        one_error(&rejected(&file(definition)), "core/invalid_type", "");
    }
}

#[test]
fn tag_containers_accept_empty_and_repeats() {
    for tags in ["{}", r#"{ "demo:k": [] }"#, r#"{ "demo:k": ["a", "a"] }"#] {
        let text = file(&format!(
            r#"{{"sound_event_name": "demo:x", "tags": {tags}}}"#
        ));
        assert!(loads(&text).diagnostics().is_empty(), "{tags}");
    }
}
