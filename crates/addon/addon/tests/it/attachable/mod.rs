//! The attachable family in a stack (`bedrock_addon::families::attachable::Attachable`): which
//! definition and which item bindings a stack ends up with, which files are attachables, and
//! the references the link pass resolves. A document read alone is the family's
//! (`families/attachable/tests`).

mod common;

use crate::common::min_engine_stacks as stacks;

mod shared;

mod stack;
