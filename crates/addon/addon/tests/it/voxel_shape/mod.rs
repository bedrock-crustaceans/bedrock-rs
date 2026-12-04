//! The voxel-shape family (`shapes/`, `minecraft:voxel_shape`) in a stack: the stack accessor
//! and the blocks that name a shape. The family's own document tests are in its crate; the
//! link rule of a block's culling shape is in the `link` module.

use crate::common::pack_specs as pack_common;

mod stack;

use crate::common::in_files;
