//! What the tests of the client sound definitions share: the path of the file, its documents at
//! each version, and the readings of a text on its own.

use bedrock_addon_core::document::{Content, Document};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_sound_definitions_client::{
    SoundDefinitions, history::SoundDefinitionsHistory,
};
use bedrock_addon_json::Value;

pub use bedrock_addon_test_support::json::strict as json;

/// The path of the file in a pack.
pub const DEFINITIONS: &str = "sounds/sound_definitions.json";

/// A version of the format.
pub fn v(major: u16, minor: u16, patch: u16) -> FormatVersion {
    FormatVersion::new(major, minor, patch)
}

/// The member at `path` of `value`.
pub fn at<'a>(value: &'a Value, path: &[&str]) -> Option<&'a Value> {
    path.iter()
        .try_fold(value, |value, key| value.as_object()?.get(key))
}

/// The pack path `text`.
pub fn path(text: &str) -> PackPath {
    PackPath::new(text).unwrap()
}

/// `text` read as the struct of the version it is written in, as written.
pub fn as_written(text: &str) -> Document<SoundDefinitionsHistory> {
    SoundDefinitions::parse_as_written(
        &path(DEFINITIONS),
        text.as_bytes(),
        &LoadContext::detached(),
    )
    .expect("the file reads")
}

/// One pack's copy of the file on its own, as `Content::parse` reads it.
#[track_caller]
pub fn parse(text: &str) -> Document<SoundDefinitions> {
    SoundDefinitions::parse(
        &path(DEFINITIONS),
        text.as_bytes(),
        &LoadContext::detached(),
    )
    .unwrap_or_else(|rejected| panic!("the file loads: {rejected:#?}"))
}

/// Parse, write, parse: equal values, and the second write is the first byte for byte.
#[track_caller]
pub fn round_trips<T: Content + PartialEq + std::fmt::Debug>(at: &str, text: &str) -> T {
    let cx = LoadContext::detached();
    let first = T::parse(&path(at), text.as_bytes(), &cx).expect("the file loads");
    let written = first.to_json().unwrap();
    let second = T::parse(&path(at), written.as_bytes(), &cx).expect("the rewrite loads");
    assert_eq!(first.value(), second.value());
    assert_eq!(second.to_json().unwrap(), written);
    first.into_value()
}

/// The value read from `text`, written: the text it writes, read back as JSON.
pub fn written_json(text: &str) -> Value {
    json(&parse(text).to_json().expect("written"))
}

/// A file without a version: the legacy shape.
pub const LEGACY: &str = r#"{"mob.pig.say": {"category": "neutral", "max_distance": 16, "sounds": [{"name": "a", "pitch": 1.2}]}}"#;
/// A 1.14.0 file.
pub const ENVELOPE: &str = r#"{"format_version": "1.14.0", "sound_definitions": {"x": {"min_distance": 2, "sounds": ["a"]}}}"#;
/// A 1.20.20 file.
pub const DISTANCES: &str = r#"{"format_version": "1.20.20", "sound_definitions": {"x": {"min_distance": 2, "sounds": [{"name": "a", "stream": true}]}}}"#;
/// A 1.26.50 file.
pub const LATEST: &str = r#"{"format_version": "1.26.50", "sound_definitions": {"x": {"min_distance": 2, "max_distance": null, "sounds": ["a", {"name": "b", "weight": 3}]}}}"#;
/// [`LATEST`] as its typed value writes it: each distance as its float, the `null` as the
/// 0.0 it reads as.
pub const LATEST_WRITTEN: &str = r#"{"format_version": "1.26.50", "sound_definitions": {"x": {"min_distance": 2.0, "max_distance": 0.0, "sounds": ["a", {"name": "b", "weight": 3}]}}}"#;

/// `resource_packs/vanilla_1.26.60/sounds/sound_definitions.json`, format 1.26.60: no step runs.
pub const VANILLA_1_26_60: &str = include_str!("../fixtures/vanilla/sound_definitions.json");
/// `resource_packs/vanilla_1.26.40/sounds/sound_definitions.json`, format 1.20.20: the 1.26.50
/// step runs over its streamed music entries.
pub const VANILLA_1_26_40: &str =
    include_str!("../fixtures/vanilla_1_26_40/sound_definitions.json");

/// The ten embedded functional-test documents, all format 1.14.0.
pub const FUNCTIONAL: &[(&str, &str)] = &[
    (
        "update_sound_data-1",
        include_str!("../fixtures/functional/update_sound_data-1.json"),
    ),
    (
        "player-1",
        include_str!("../fixtures/functional/player-1.json"),
    ),
    (
        "player-2",
        include_str!("../fixtures/functional/player-2.json"),
    ),
    (
        "player-3",
        include_str!("../fixtures/functional/player-3.json"),
    ),
    (
        "player-4",
        include_str!("../fixtures/functional/player-4.json"),
    ),
    (
        "player-5",
        include_str!("../fixtures/functional/player-5.json"),
    ),
    (
        "player-6",
        include_str!("../fixtures/functional/player-6.json"),
    ),
    (
        "player-7",
        include_str!("../fixtures/functional/player-7.json"),
    ),
    (
        "player-8",
        include_str!("../fixtures/functional/player-8.json"),
    ),
    (
        "player-9",
        include_str!("../fixtures/functional/player-9.json"),
    ),
];
