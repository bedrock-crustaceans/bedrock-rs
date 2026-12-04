//! The entity family (`bedrock_addon::families::entity_server`): document, version chain, steps and
//! validation.

#[path = "entity_server/actor_identifiers.rs"]
mod actor_identifiers;

#[path = "entity_server/callbacks.rs"]
mod callbacks;

#[path = "entity_server/chain.rs"]
mod chain;

#[path = "entity_server/common.rs"]
mod common;

#[path = "entity_server/document.rs"]
mod document;

#[path = "entity_server/fullchain.rs"]
mod fullchain;

#[path = "entity_server/goal/mod.rs"]
mod goal;

#[path = "entity_server/jsonutil.rs"]
mod jsonutil;

#[path = "entity_server/molang.rs"]
mod molang;

#[path = "entity_server/puv_beta.rs"]
mod puv_beta;

#[path = "entity_server/replaced.rs"]
mod replaced;

#[path = "entity_server/steps.rs"]
mod steps;

#[path = "entity_server/unknown_severity.rs"]
mod unknown_severity;

#[path = "entity_server/table.rs"]
mod table;

#[path = "entity_server/validation.rs"]
mod validation;

#[path = "entity_server/component/mod.rs"]
mod component;

#[path = "entity_server/engine.rs"]
mod engine;

#[path = "entity_server/descriptors.rs"]
mod descriptors;
