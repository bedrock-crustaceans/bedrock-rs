//! Texture lists (`bedrock_addon::families::texture_list`) in a stack: pack order, an active
//! subpack, a base-game pack, and what the entries load through the texture files. Each fixture
//! is a folder of the texture list family's fixtures holding one pack's files (`pack0`,
//! `pack1` for two packs, the first on top), loaded through `rp.texture_lists()`.

mod common;

use crate::common::responder;

mod rules;

mod stack;
