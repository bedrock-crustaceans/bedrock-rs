//! The geometry family (`bedrock_addon::families::geometry`) in a resource stack. Its files read
//! on their own are tested in the family's crate.

// The crate's one protocol for cost tests, and this binary's one lock.
use bedrock_addon_core::test_cost as cost;

use crate::common::responder;

mod random;
mod stack;
mod stacks;
