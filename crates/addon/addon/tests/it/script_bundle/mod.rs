//! The script bundle (`bedrock_addon::families::script::ScriptBundle`) through the stack
//! accessor `scripts()`: every fixture pack of the script family loaded alone, and the
//! bundles of packs loaded together, by a `StackLoader`, or beside another family. The
//! family's own tests read the same files outside a stack.

use crate::common::responder;

mod common;
mod fixture_packs;
mod stack;
mod stacks;
