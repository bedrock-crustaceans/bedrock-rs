//! The shared description members and the resolver as a user of `bedrock_addon_shared_visual`
//! sees them: the name-or-condition entries, `scripts`, `spawn_egg`, the `Visuals` view, the
//! merge of definitions across packs, write-back, and the std traits of the public types.

mod animate_entry;
mod api_traits;
mod common;
mod controller_use;
mod held_item_scale;
mod merge;
mod scripts;
mod spawn_egg;
mod visuals;
mod write;
mod wrong_types;
