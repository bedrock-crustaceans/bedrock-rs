//! The behavior-tree family (`behavior_trees/`, `minecraft:behavior_tree`) on a stack: which
//! file's tree a name gets, the built-in trees beside the packs', and every fixture's stack
//! against its golden files. The link pass over the trees is the link binary's. The tests that
//! need the family alone are the family crate's (`families/behavior_tree/tests`).

mod common;

use crate::common::responder;

use crate::common::requests;

mod stack;
