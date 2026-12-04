//! What a refused definition in the pack that would win an identifier (or a path) does to a
//! valid definition of the same identifier in the other packs of the stack. Either another
//! pack's definition is effective ("fallback") or the identifier stays without one ("taken").
//!
//! Per family and kind of refusal there is a two-pack test (the winner's place refused, one
//! valid definition beside it) and a three-pack test (the winner's place refused, then two valid
//! definitions), which says which of the two valid definitions is effective. Every test also
//! requires the refusal to be reported, in the refused pack and at its file.
//!
//! The comment above each family says what the game does and what this crate does.

mod blocks_and_items;
mod commands_and_cameras;
mod common;
mod entities;
mod resource_pack;
mod sounds;
mod world_generation;
