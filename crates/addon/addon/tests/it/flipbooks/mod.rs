//! Flipbooks (`bedrock_addon::families::flipbooks`) in a stack: several packs' files merged
//! entry by entry. One pack's file read on its own is the family's own test; the rules that
//! check each entry against the terrain atlas and its image are in the `link` module.

// The crate's one protocol for cost tests, and this binary's one lock.
use bedrock_addon_core::test_cost as cost;

mod common;

mod stack;
