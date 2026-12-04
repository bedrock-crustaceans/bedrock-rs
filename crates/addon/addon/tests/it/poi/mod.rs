//! The POI family in a stack of packs (`bedrock_addon::families::poi`): which pack's
//! definition wins, the determinism of the group's load and the MCB originals. The link pass
//! is the `link` module's.

mod common;

mod determinism;

mod mcb;

use crate::common::responder;

mod stack;

mod stacks;
