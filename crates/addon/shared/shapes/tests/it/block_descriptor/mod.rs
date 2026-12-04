//! `BlockDescriptor` and `StateValue`: the JSON forms round trip; `Mixed` and `Invalid` are kept
//! and reported with vanilla's texts as `InvalidValue` findings.

mod derived_check;
mod parse;
mod rules;
mod write;
