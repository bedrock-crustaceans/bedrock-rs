//! The JSON layer of the `bedrock_addon` crate family: the text parser with the spans of its
//! parts ([`parse`], [`from_str_jsonc`], [`Span`]), the path of a member in a document
//! ([`JsonPath`]), the table of members a typed read leaves out ([`Unknown`]), the writer of
//! typed values ([`ToJson`] and one [`Writer`] with a text and a `Value` backend), the wire
//! shape of a type ([`Described`], [`Descriptor`]), the nesting limit and the stack of a
//! recursive walk, and the untyped value ([`Value`], [`json!`]).
//!
//! Nothing here knows an add-on concept: no pack, no format version, no diagnostic. The crate
//! is what the rest of the crate family builds on. Depend on `bedrock_addon`.
//!
//! # Reading
//!
//! [`parse`] reads a text as a [`Value`] with the spans of its parts, or stops with the
//! [`Fault`](parse::Fault) of its first syntax error ([`from_str_jsonc`] and [`from_str`] give the
//! value alone). It refuses a string escape outside RFC 8259 and nesting past
//! [`MAX_JSON_DEPTH`], reads an integer token too large for 64 bits as the double it spells, and
//! stops at the end of the root value. It makes no call of itself for each level. Before a parse
//! of bytes, [`blank_bom`] blanks a byte order mark (the spans stay offsets into the file as
//! written) and [`check_depth`] counts the nesting. [`jsoncpp`] reads the way the game's JSON
//! library does.
//!
//! # Writing
//!
//!
//! A type implements [`ToJson`] by writing itself as events on a [`Writer`] (an object opened,
//! a key, a scalar, the object closed); the derive of `bedrock_addon_derive` writes the impl.
//! The writer is one concrete type, so the trait is object-safe and an impl is compiled once
//! for both backends:
//!
//! - text ([`Writer::text`], [`write_text`], [`to_text`], [`to_text_with`]): laid out by a [`WriteStyle`],
//!   strings escaped as RFC 8259 asks, an `f32` in the shortest decimal that reads back as the
//!   same `f32`, an `f64` likewise, an integer as its digits;
//! - value ([`Writer::value`], [`to_value`]): the `Value` that parsing the text gives, each
//!   number with the same int / real tag.
//!
//! A value nested deeper than [`MAX_JSON_DEPTH`] is refused, as is a float JSON does not spell,
//! with an [`EncodeError`] at the member's path. The settings ([`Writing`]) are the float rule
//! ([`Floats`]) and the refusals a caller asks for ([`Unknowns`], Molang bools).
//!
//! # Features
//!
//! - `molang`: `ToJson` and `Described` for the molang crate's JSON types (`MolangValueRepr`,
//!   `MolangSource`, `RawVersion`) and `molang::ConstToken`, the token a constant is written
//!   as.
//! - `derive`: the `Json` derive macro (`#[derive(Json)]`), which writes a type's [`ToJson`]
//!   and [`Described`]. Its output names this crate only, so a crate that derives nothing else
//!   depends on `bedrock_addon_json` with this feature and on no other add-on crate.
//!
//! # The stack of a walk
//!
//! A typed value is written by a call for each level of nesting. [`Writer::write`] runs each
//! level on the calling thread's stack where enough of it is left, and on a stack made for the
//! walk, on the same thread, where it is not ([`stack`]); a value within the limit never
//! overflows a thread with one megabyte of stack. The stack is made with the `stacker` crate,
//! a dependency on every target but WebAssembly; a build script tells the crate whether it is
//! built without optimisation, where a level takes about eight times the stack.
//! [`MAX_JSON_DEPTH`] names what is outside that rule.

#![cfg_attr(docsrs, feature(doc_cfg))]

#[cfg(test)]
mod characterize_lex;
mod coerce;
mod depth;
pub mod descriptor;
mod duplicates;
mod error;
mod extra;
// hidden: the lexer the readers beside the parser share, outside SemVer
pub mod jsoncpp;
#[doc(hidden)]
pub mod lex;
pub mod lossy;
#[cfg(feature = "molang")]
#[cfg_attr(docsrs, doc(cfg(feature = "molang")))]
pub mod molang;
pub mod parse;
mod path;
mod prepared;
mod read;
mod slice;
mod span;
// hidden: the stack machinery of the crate family's walks, outside SemVer
#[doc(hidden)]
pub mod stack;
mod style;
mod unknown;
mod value;
mod write;

#[cfg(feature = "derive")]
#[cfg_attr(docsrs, doc(cfg(feature = "derive")))]
pub use bedrock_addon_derive::Json;
pub use coerce::{Coerce, Coercing, IsIntRule, WideInt};
pub use depth::{MAX_JSON_DEPTH, TooDeep, blank_bom, check_depth, strip_bom};
// hidden: what the typed read and the unknown-member walk size their stacks by
#[doc(hidden)]
pub use depth::levels_of;
pub use descriptor::{Described, Descriptor, descriptor_of};
pub use duplicates::{Winner, blank_repeats, first_wins, last_wins, last_wins_except};
pub use error::{EncodeError, Unrepresentable};
pub use extra::{Extra, UnknownMembers};
pub use path::{JsonPath, JsonPathSegment};
pub use prepared::{PrepareError, Prepared};
pub use read::{from_str, from_str_jsonc, trailing_content};
pub use slice::JsonSlice;
pub use span::Span;
pub use style::{Indent, WriteStyle};

pub use unknown::{Precedence, Unknown};
pub use value::{JsonType, Number, Object, Value};
pub use write::{
    Floats, JsonKey, ToJson, Unknowns, Writer, Writing, compact_text, refused, to_text,
    to_text_with, to_value, write_escaped, write_text,
};
// hidden: the scans beside the parser, outside SemVer
#[doc(hidden)]
pub use lex::{Scanned, UnsafeText, scan};
#[doc(hidden)]
pub use read::{exponent_beyond_double, first_beyond_double};
// hidden: what the derive's writers call, outside SemVer
#[doc(hidden)]
pub use write::{Members, ToJsonMembers};

/// The iterators of an [`Object`]'s members, names and values.
pub mod object {
    pub use crate::value::{IntoIter, Iter, IterMut, Keys, Values, ValuesMut};
}
