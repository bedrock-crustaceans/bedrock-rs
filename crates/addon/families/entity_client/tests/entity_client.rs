//! The client entity family (`bedrock_addon::families::entity_client::EntityClient`): every row
//! of its fixtures, the steps, the chain, round trips, Molang and the stack resolution.

#[path = "entity_client/common.rs"]
mod common;

#[path = "entity_client/drifts.rs"]
mod drifts;

#[path = "entity_client/generate.rs"]
mod generate;

#[path = "entity_client/generated.rs"]
mod generated;

#[path = "entity_client/steps.rs"]
mod steps;

#[path = "entity_client/located.rs"]
mod located;
