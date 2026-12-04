//! The atomic client entity family
//! (`bedrock_addon::families::entity_client_atomic::EntityClientAtomic`): every row of its
//! fixtures, the chain, round trips and the stack resolution.

#![cfg(feature = "entity_client_atomic")]

#[path = "entity_client_atomic/common.rs"]
mod common;
#[path = "common/responder.rs"]
mod responder;
#[path = "common/min_engine_stacks.rs"]
mod stacks;

#[path = "../../families/entity_client/tests/entity_client/generate.rs"]
mod generate;
#[path = "entity_client_atomic/generated.rs"]
mod generated;
#[path = "entity_client_atomic/link.rs"]
mod link;
#[path = "entity_client_atomic/rows.rs"]
mod rows;

#[path = "common/in_files.rs"]
mod in_files;
