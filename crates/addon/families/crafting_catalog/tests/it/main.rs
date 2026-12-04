//! The crafting item catalogue (`item_catalog/crafting_item_catalog.json`,
//! `minecraft:crafting_items_catalog`) read on its own, by concern: reading, the names' rules,
//! `format_version`, the one upgrade step, writing back, the typed value built by hand, and the
//! crate's independence from the other families.

mod common;
mod construct;
mod guard;
mod parse;
mod rules;
mod upgrade;
mod versions;
mod write;
