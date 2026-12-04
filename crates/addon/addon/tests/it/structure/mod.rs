//! The structure family (`structures/**/*.mcstructure`, little-endian NBT) on a stack: which
//! files the walk reads and the lookups by identifier. The link pass is the link binary's.

use crate::common::responder;

mod common;

use crate::common::pack_specs as pack_common;

mod stack;
