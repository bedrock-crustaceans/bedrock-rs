//! The `cargo xtask script-meta` step: its checks over a tiny hand-written tag, and over the
//! metadata checkout when it is present.

/// The step, under the name its tests call it by.
use super as step;

mod generator;
mod regenerate;
