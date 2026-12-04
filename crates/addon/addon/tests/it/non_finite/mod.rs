//! A number no double holds (`1e999`, `-1e999`, an integer of 400 digits) never loads as an
//! infinity: what a single document loads, what a stack yields, and the copies of a member
//! written twice can all be written back.

#[cfg(feature = "full")]
mod common;
#[cfg(feature = "full")]
mod documents;
#[cfg(all(
    feature = "block_server",
    feature = "spawn_rules",
    feature = "spawn_groups"
))]
mod duplicate_members;
#[cfg(feature = "full")]
mod stack;
