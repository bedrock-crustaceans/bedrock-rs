//! What the client sound definitions tests of a stack share: the helpers of the sound tests,
//! the merged definition `name` and a 1.20.20 document around one definition.

#![allow(dead_code, reason = "each test module uses part of the helpers")]

pub use super::sound_packs::*;

use bedrock_addon::document::{Merged, RawLayer};
use bedrock_addon::families::sound_definitions_client::{SoundDefinition, SoundDefinitions};

/// The definition `name` of the merged document.
#[track_caller]
pub fn definition<'a>(
    sounds: &'a Merged<SoundDefinitions, RawLayer>,
    name: &str,
) -> &'a SoundDefinition {
    sounds
        .get(name)
        .unwrap_or_else(|| panic!("{name} in {:#?}", describe(sounds)))
}

/// A 1.20.20 document with the one definition `x`.
pub fn latest(definition: &str) -> String {
    format!(r#"{{"format_version": "1.20.20", "sound_definitions": {{"x": {definition}}}}}"#)
}

/// The document of the game's functional tests the subtitles and the music category are read from.
pub const SUBTITLES: &str = r#"{"format_version": "1.14.0", "sound_definitions": {
    "game_music_event": {"category": "ui/music", "sounds": ["a"]},
    "subtitle_sound": {"category": "neutral", "subtitle": "a subtitle", "sounds": ["a"]},
    "no_subtitle_sound": {"category": "neutral", "sounds": ["a"]},
    "special_chars_subtitle_sound": {"category": "neutral", "subtitle": "!@#$%^&*()_+-=[]{};':,./<>?é", "sounds": ["a"]}
}}"#;
