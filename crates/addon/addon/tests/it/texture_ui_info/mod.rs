//! `textures/ui/*.json`, the side files of UI images, in a stack: the highest pack's copy of each
//! path. One file read and written on its own is the family's own test.

use crate::common::resource_stacks as common;

mod stack;

use crate::common::in_files;
