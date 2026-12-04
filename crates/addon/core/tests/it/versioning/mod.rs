//! The version-chain machinery: struct selection per range model, the envelope, a toy family
//! through `version_chain!` and `#[derive(Components)]`, the generic component checks, the
//! stages of a load and their close, the per-slice reading, and `step_output`, which runs one
//! step.

mod common;
mod toy;
mod toy_variants;

mod chain;
mod close;
mod components;
mod envelope;
mod keep;
mod legacy;
mod ranges;
mod reading;
mod stages;
mod step_output;
