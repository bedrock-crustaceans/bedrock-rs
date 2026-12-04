//! The frame of the link pass, tested with rules made up here, so that the frame's behaviour
//! does not depend on what the six rule groups report.

pub(in crate::pack::link) mod support;

mod entry;
mod findings;
mod lookups;
#[cfg(any(feature = "block_server", feature = "item"))]
mod shared;
mod wiring;
