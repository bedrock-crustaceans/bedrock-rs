//! What the `sounds.json` tests of a stack share: the helpers of the sound tests, a range, the
//! paths of the findings that name a text, and a stack of copies at their own engine versions.

#![allow(dead_code, reason = "each test module uses part of the helpers")]

pub use super::sound_packs::*;

use bedrock_addon::document::{Merged, RawLayer};
use bedrock_addon::families::sound_bindings::{SoundBindings, SoundRange};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{PackStack, Resource};

/// A range of two bounds.
pub fn range(min: f32, max: f32) -> SoundRange {
    SoundRange { min, max }
}

/// The paths of the findings whose line contains `text`.
pub fn paths_with(sounds: &Merged<SoundBindings, RawLayer>, text: &str) -> Vec<String> {
    sounds
        .diagnostics()
        .filter(|d| d.to_string().contains(text))
        .map(|d| d.location.json_path.to_string())
        .collect()
}

/// A stack of `sounds.json` copies, lowest first, each pack with its `min_engine_version`.
pub fn versioned(copies: &[(Option<&str>, &str)], options: LoadOptions) -> PackStack<Resource> {
    let packs = copies
        .iter()
        .enumerate()
        .map(|(i, (engine, text))| {
            pack_bytes(
                10 * (i as u128 + 1),
                *engine,
                &[(BINDINGS, text.as_bytes())],
            )
        })
        .collect();
    stack_of(packs, options)
}
