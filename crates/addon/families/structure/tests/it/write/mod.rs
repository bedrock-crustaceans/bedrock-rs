//! Writing a structure back (`Structure::to_bytes`): an unchanged structure is written byte
//! for byte, a changed one keeps the file's layout where its values still match it, a
//! structure built in code is written in vanilla's layout.

mod cost;
mod layout;
mod raw_compounds;
mod round_trip;

use bedrock_addon_family_structure::history::{StructureHistory, v1};

use crate::common::as_written;

/// Reads `input` as written, writes it at its own format, and requires the same bytes and an
/// equal value on reading them.
#[track_caller]
fn exact(name: &str, input: &[u8]) -> StructureHistory {
    let history = as_written(input);
    let written = match &history {
        StructureHistory::V1(structure) => structure.to_bytes(),
        StructureHistory::V2(structure) => structure.to_bytes(),
    }
    .expect("writes");
    assert!(written == input, "{name}: the written file differs");
    assert_eq!(as_written(&written), history, "{name}");
    history
}

/// [`exact`] for a file that must be format 1.
#[track_caller]
fn exact_v1(name: &str, input: &[u8]) -> v1::Structure {
    match exact(name, input) {
        StructureHistory::V1(structure) => structure,
        StructureHistory::V2(_) => panic!("{name}: a format 2 file"),
    }
}
