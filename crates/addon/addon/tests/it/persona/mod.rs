//! The persona-piece family on a pack stack: a pack opened from its manifest, the piece pack's
//! place on the stacks and the pieces' files read by the families that own them. The documents
//! themselves are tested in `bedrock_addon_family_persona`.

mod common;

mod stack;

#[cfg(feature = "geometry")]
mod geometry;

#[cfg(feature = "animation")]
mod animation;
