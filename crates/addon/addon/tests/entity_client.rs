//! The client entity family (`bedrock_addon::families::entity_client::EntityClient`): every row
//! of its fixtures, the steps, the chain, round trips, Molang and the stack resolution.

#![cfg(feature = "entity_client")]

#[path = "../../families/entity_client/tests/entity_client/common.rs"]
mod common;

#[path = "common/responder.rs"]
mod responder;

#[path = "entity_client/link.rs"]
mod link;

#[path = "entity_client/molang.rs"]
mod molang;

#[path = "entity_client/round_trip.rs"]
mod round_trip;

#[path = "common/entity_rules.rs"]
mod entity_rules;

#[path = "entity_client/rows.rs"]
mod rows;

#[path = "entity_client/stack.rs"]
mod stack;

#[path = "common/min_engine_stacks.rs"]
mod stacks;
