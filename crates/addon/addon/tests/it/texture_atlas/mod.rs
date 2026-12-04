//! The terrain and item atlases (`bedrock_addon::families::texture_atlas`) in a stack: the
//! copies of several packs merged, and the images the stack has. One pack's file read on its
//! own is the family's own test; the rules that check an item's icon against the item atlas
//! are in the `link` module.

mod common;

mod stack;
