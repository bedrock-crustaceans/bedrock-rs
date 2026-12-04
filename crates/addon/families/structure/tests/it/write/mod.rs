//! Writing a structure back (`Structure::to_bytes`): an unchanged structure is written byte
//! for byte, a changed one keeps the file's layout where its values still match it, a
//! structure built in code is written in vanilla's layout.

mod cost;
mod layout;
mod raw_compounds;
mod round_trip;

use bedrock_addon_family_structure::Structure;

use crate::common::loads;

/// Loads `input`, writes it, and requires the same bytes and an equal value on reading them.
#[track_caller]
fn exact(name: &str, input: &[u8]) -> Structure {
    let structure = loads(input).into_value();
    let written = structure.to_bytes().expect("writes");
    assert!(written == input, "{name}: the written file differs");
    assert_eq!(loads(&written).into_value(), structure, "{name}");
    structure
}
