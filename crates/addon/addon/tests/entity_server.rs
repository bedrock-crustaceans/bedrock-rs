//! The entity family (`bedrock_addon::families::entity_server`): document, version chain, steps and
//! validation.
#![cfg(feature = "entity_server")]

#[path = "entity_server/eat_block_link.rs"]
#[cfg(feature = "block_server")]
mod eat_block_link;

#[path = "common/responder.rs"]
mod responder;

#[path = "entity_server/stack.rs"]
mod stack;
