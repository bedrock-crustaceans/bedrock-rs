//! The sound files family (the audio files below `sounds/` of the resource packs) out of a
//! pack stack: the listing, the probe order, what is ignored, and what a load asks the host
//! for. The container an audio file's bytes name is tested in the family's own crate.

use crate::common::sound_packs as common;
mod stack;
// What a load of the audio and of the three documents beside it asks the host for.
#[cfg(all(
    feature = "sound_definitions_client",
    feature = "sound_bindings",
    feature = "music_definitions"
))]
mod requests;
#[cfg(all(
    feature = "sound_definitions_client",
    feature = "sound_bindings",
    feature = "music_definitions"
))]
use crate::common::responder;
