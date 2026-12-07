//! What the music definitions tests of a stack share: the helpers of the sound tests, a
//! definition's name looked up in a merged document, and the first definition of the files.

#![allow(dead_code, reason = "each test module uses part of the helpers")]

pub use super::sound_packs::*;

use bedrock_addon::document::{Merged, RawLayer};
use bedrock_addon::families::music_definitions::{MusicDefinition, MusicDefinitions};

pub const GAME: &str =
    r#"{"game": {"event_name": "music.game", "min_delay": 60, "max_delay": 180}}"#;

#[track_caller]
pub fn music<'a>(
    sounds: &'a Merged<MusicDefinitions, RawLayer>,
    name: &str,
) -> &'a MusicDefinition {
    sounds
        .get(name)
        .unwrap_or_else(|| panic!("{name} in {:#?}", describe(sounds)))
}
