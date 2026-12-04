//! Pass 2, the load-time compile check: field outcomes, allow-lists and operation sets, the
//! lints of an expression that compiles, the cache, the empty-text rule, version sources that act
//! in the compile, and the findings' codes, severities and paths.
#![cfg(feature = "molang")]

mod common;

mod admission;
mod cache;
mod empty_text;
mod failure;
mod findings;
mod lints;
mod version;
