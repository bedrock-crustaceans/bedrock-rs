//! The spawn-groups family (`bedrock_addon_family_spawn_groups`): its documents read on their
//! own, by concern.

mod common;
mod engine;
#[cfg(feature = "molang")]
mod molang;
mod parse;
mod rules;
mod versions;
mod write;
