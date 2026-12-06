//! What a component enum's `#[component(...)]` attributes state: the enum's keys, and per
//! variant its role and its table rows. The reference (keys, values, defaults) is the
//! `Components` derive's rustdoc in `lib.rs`.

use proc_macro2::{Span, TokenStream};
use syn::{Attribute, Error, Ident, LitStr, Path, Result, Type};

/// `major.minor.patch`, checked at expansion time.
#[derive(Clone, Copy)]
pub(crate) struct Version {
    pub major: u16,
    pub minor: u16,
    pub patch: u16,
}

impl Version {
    /// Parses `"1.21.60"`; the error points at the literal.
    pub(crate) fn parse(lit: &LitStr) -> Result<Self> {
        let text = lit.value();
        // Digits only: `u16::from_str` alone would also take a leading `+`.
        let parts: Vec<Option<u16>> = text
            .split('.')
            .map(|part| {
                let digits = !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
                digits.then(|| part.parse().ok()).flatten()
            })
            .collect();
        match parts.as_slice() {
            [Some(major), Some(minor), Some(patch)] => Ok(Version {
                major: *major,
                minor: *minor,
                patch: *patch,
            }),
            _ => Err(Error::new(
                lit.span(),
                format!(
                    "`{text}` is not a version: expected `major.minor.patch`, e.g. \"1.21.60\""
                ),
            )),
        }
    }
}

/// The keys on a component enum.
#[derive(Default)]
pub(crate) struct ComponentAttrs {
    /// `family = Type`.
    pub family: Option<Type>,
    /// `custom = Variant`.
    pub custom: Option<Ident>,
    /// `unknown = Variant`.
    pub unknown: Option<Ident>,
    /// `dynamic = Variant`.
    pub dynamic: Option<Ident>,
    /// `from_only`: emit `From` impls and nothing else (an older version's enum); the flag's
    /// span, for errors.
    pub from_only: Option<Span>,
    /// `write_with = path`: the enum's `ToJson` writes each typed variant through `path` instead
    /// of its own `ToJson`.
    pub write_with: Option<Path>,
    /// `versioned = path`: the generic parse of a goal by the document's version; each `goal`
    /// row puts `path::<T>` in the enum's `VERSIONED` table.
    pub versioned: Option<Path>,
    /// `typed_table = path`: `fn(&str) -> Option<Option<FormatVersion>>`, the generated game
    /// table's typed version of a key; a test the derive emits holds every row's `typed` to it.
    pub typed_table: Option<Path>,
    /// `triggers`: emit `triggers()`, the trigger members of every row; the flag's span.
    pub triggers: Option<Span>,
    /// The first error of each attribute that failed to read.
    pub errors: Vec<Error>,
}

/// What a variant of a component enum is: a typed component, or one of the three the enum's
/// keys name.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    Custom,
    Unknown,
    Dynamic,
    Component,
}

impl Role {
    /// The word the enum's keys and the error messages use.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Custom => "custom",
            Self::Unknown => "unknown",
            Self::Dynamic => "dynamic",
            Self::Component => "component",
        }
    }
}

/// A variant of a component enum: its role, its `#[component]` attributes, and the rows they
/// state (a typed variant's one row merged from them all, the dynamic variant's one per
/// attribute; none in a `from_only` enum, which reads none), or the first error of their read.
pub(crate) struct VariantRows<'a> {
    pub role: Role,
    pub attrs: Vec<&'a Attribute>,
    pub rows: Result<Vec<Row>>,
}

/// One `FieldMeta`: `{ name = "a.b", since_engine = "1.21.0" }`.
pub(crate) struct RowField {
    pub name: LitStr,
    pub since_engine: Version,
}

/// One table row: the `ComponentMeta` of a typed variant or of a dynamic key.
pub(crate) struct Row {
    pub name: LitStr,
    pub released: Option<Version>,
    pub deprecated_since: Option<Version>,
    pub deprecated_message: Option<LitStr>,
    pub supersedes: Option<LitStr>,
    /// The tokens inside `requires = [...]`.
    pub requires: TokenStream,
    pub area: Ident,
    pub fields: Vec<RowField>,
    pub parse: Path,
    /// `molang`: the component type holds Molang fields, and the enum's `MolangFields` walk
    /// forwards to it.
    pub molang: bool,
    /// `typed = "1.26.30"`: the format version from which the game reads it with its typed
    /// struct.
    pub typed: Option<Version>,
    /// `shorthand = scalar`.
    pub shorthand: bool,
    /// `goal`: the row is an AI goal; the flag's span, for errors.
    pub goal: Option<Span>,
    /// `triggers = ["member", ..]`: trigger members the payload type does not list itself.
    pub triggers: Vec<LitStr>,
}
