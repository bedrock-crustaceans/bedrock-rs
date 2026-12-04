//! JSON UI (`ui/_ui_defs.json`, the files it lists, `ui/_global_variables.json`) in a resource
//! stack: the lists of several packs, the merge of a file's copies and their modifications, the
//! global variables, and what a stack load asks for. One pack's UI read on its own is tested in
//! the family's crate, whose fixtures these tests read.

#![allow(
    clippy::float_cmp,
    reason = "the values are read from JSON, not computed"
)]

mod expected;

mod common;

use crate::common::responder;

mod stack;
