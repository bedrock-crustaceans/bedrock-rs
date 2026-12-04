//! The terrain and item atlases (`bedrock_addon_family_texture_atlas`): one pack's file read and
//! written without a stack. The merge of several packs' copies, the image checks of a stack and
//! the link rules are `bedrock_addon`'s `texture_atlas` test.

mod common;
mod parse;
mod rules;
mod write;
