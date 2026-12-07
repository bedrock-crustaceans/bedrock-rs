//! The helpers the tests of the `bedrock_addon` crates share, one module each:
//!
//! - [`corpus`]: the line a test prints when the game's files it needs are absent.
//! - [`diagnostics`]: findings as lines and by code.
//! - [`document`]: the outcome of a document read, loaded or refused, and its round trip.
//! - [`experiments`]: every experiment a world can turn on.
//! - [`files`]: the files below a folder and the pack folders in one.
//! - [`fixture`]: the `tests/fixtures` folder a package's tests read, from its manifest directory.
//! - [`json`](mod@json): test JSON, read by the parser, with comments or strictly.
//! - [`located`]: findings of a file read alone sit in its pack and path.
//! - [`packs`]: the packs of a stack, as the tests name them.
//! - [`package`]: what a package's test files include from outside the package.
//! - [`scalars`]: the scalar tables, a document place read from every JSON type.
//! - [`snapshot`]: one load of a world as text, and what two loads differ in.
//! - [`unprinted`](mod@unprinted): what the `Debug` of a loaded set leaves out (a macro).
//! - [`value`]: a shared-type value read from JSON text, written back and compared.
//! - [`write_back`]: a document written back as the JSON value it was read from.
//! - [`writer_rows`](mod@writer_rows): the table of the writer suites (a macro).
//! - [`written_pins`]: the pinned write-back of the sound documents.
//!
//! The crate is for tests alone: a crate names it in `[dev-dependencies]` and nowhere else.
//! It is never a normal dependency, so no library item of another crate can name it.
//! It depends on `bedrock_addon_core` and never on `bedrock_addon` or a family crate, so that a
//! family can use it without building the composing crate into its tests.
//! The unit tests in core's `src` cannot use it: there core is compiled a second time, and the
//! core this crate names is another crate whose `Diagnostics` is not theirs.

#![allow(
    clippy::missing_panics_doc,
    reason = "a helper panics on a broken test input: that is its job"
)]
#![allow(
    clippy::missing_errors_doc,
    reason = "a reader's error is a test's to unwrap or assert on, not a caller's to handle"
)]

pub mod corpus;
pub mod diagnostics;
pub mod document;
pub mod experiments;
pub mod files;
pub mod fixture;
pub mod json;
pub mod located;
pub mod packs;
pub mod scalars;
pub mod snapshot;
pub mod unprinted;
pub mod value;
pub mod write_back;
pub mod writer_rows;
pub mod written_pins;

pub use diagnostics::{clean, errors, line, lines, none_of_kind, with_code};
pub use document::{loaded, rejected, round_trip};
pub use files::{files_below, pack_roots};
pub use json::{compact_text, json, strict};
pub use located::{assert_located, read_alone};
pub use packs::stack_pack;
pub use scalars::{SCALAR_VALUES, assert_scalar_table, scalar_line, scalar_outcome, scalar_table};
pub use write_back::as_authored;
