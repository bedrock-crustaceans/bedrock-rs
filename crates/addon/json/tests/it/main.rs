//! The integration tests of `bedrock_addon_json`, one module per subject.

mod coerce;
#[cfg(feature = "derive")]
mod derive;
mod duplicates;
#[cfg(feature = "derive")]
mod json_schema;
mod read;
mod scanner_pins;
mod unknown_members;
mod value;
mod wide_integers;
mod write;
