//! Reading a client entity file into the typed value: the text around the description, its
//! members and the input it refuses, `scripts`, `spawn_egg` and `held_item_scale`, numbers
//! beyond `f32`, and the game's own files.

mod description;

mod document;

mod held_item_scale;

mod members;

mod numbers;

mod scripts;

mod spawn_egg;

mod vanilla;
