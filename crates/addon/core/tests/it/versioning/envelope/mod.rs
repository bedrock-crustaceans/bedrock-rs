//! The modern document envelope and the version handling around it, each case with its
//! diagnostic code, matched on codes: the root's shape, the `format_version` read, a missing
//! version, beta documents and their gates, content after the root value, numbers, spans, the
//! null rule of an input kind, the size limit, unknown members under a slice's mask, and members
//! the typed read refuses.

mod beta;
mod content_after_root;
mod experimental_fields;
mod format_version;
mod missing_version;
mod null_rule;
mod numbers;
mod shape;
mod size;
mod source;
mod spans;
mod typed_read;
mod unknown_members;
