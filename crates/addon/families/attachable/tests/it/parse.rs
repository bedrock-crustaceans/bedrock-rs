//! Reading an attachable into the typed value: the text around the description, its members,
//! `item`, `scripts`, `spawn_egg` and `held_item_scale`, `null` and numbers no member holds, how
//! deep a file may nest, and the game's own files.

mod depth;

mod description;

mod document;

mod held_item_scale;

mod item;

mod members;

mod nulls;

mod numbers;

mod scripts;

mod spawn_egg;

mod vanilla;
