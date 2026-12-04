//! The JSON layer as core reads and writes it: the envelope, the clamps, the typed reader over
//! the text reader, unknown members and the writer.

mod clamp;
mod clamp_pins;
mod cost;
mod duplicates;
mod entries;
mod envelope;
mod flatten;
mod grammar;
mod random;
mod read;
mod skip_field;
mod stack;
mod strict_bool;
mod unknown;
mod unknown_members;
mod wide_integers;
mod write;
mod write_leaves;
mod write_unknown;
mod write_with;
