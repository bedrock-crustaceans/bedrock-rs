//! The camera family on a pack stack: the merged presets, lists and splines of a stack and the
//! findings of its group. The documents themselves are tested in `bedrock_addon_family_camera`.

// The crate's one protocol for cost tests, and this binary's one lock.
use bedrock_addon_core::test_cost as cost;

use crate::common::pack_specs as pack_common;

mod common;

mod stacks;

mod stack;

mod built_ins;
