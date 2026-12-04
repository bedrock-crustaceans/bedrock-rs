//! The crafting item catalogue (`item_catalog/crafting_item_catalog.json`,
//! `minecraft:crafting_items_catalog`) in a behaviour stack: the merge. Its documents read on
//! their own are tested in the family's crate, whose helpers this binary includes; its link
//! rules in the `link` binary.

use crate::common::responder;

mod common;

mod stack;

mod stacks;
