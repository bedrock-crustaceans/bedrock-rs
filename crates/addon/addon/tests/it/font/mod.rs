//! `font/` in a resource stack: which pack supplies each font file, and the highest copy of
//! each list read whole. The files read on their own are tested in the family's crate, the link
//! pass over the files' bytes in `link/resource/font.rs`.

use crate::common::resource_stacks as common;

mod stack;
