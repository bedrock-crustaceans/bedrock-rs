//! Reading a culling document into the typed value: the documents that load, the envelope
//! around the payload, and the members of the payload, every failure of which the strict
//! structs report with the game's breadcrumb and text before the file is skipped.

mod document;
mod envelope;
mod members;
