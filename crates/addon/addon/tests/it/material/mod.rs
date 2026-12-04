//! The materials of a resource stack (`rp.materials()`): the lists and the merged files over the
//! packs, the groups they create, the resolved materials and the references of other families.

mod common;

mod resolve;
use crate::common::responder;
mod stack;
mod stacks;
