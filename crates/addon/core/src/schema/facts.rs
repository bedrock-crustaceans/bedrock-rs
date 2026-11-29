//! What the add-on knows of a field or a variant beyond its wire shape ([`Facts`]), linked from the
//! `ext` of the descriptor `#[derive(Schema)]` emits, and the rule an unknown member is told by
//! ([`UnknownRule`]).

use bedrock_addon_json::descriptor::Ext;

use crate::version::FormatVersion;

use super::VersionRange;

/// The facts of a field or a variant that no document's wire shape holds, as the `ext` of its
/// descriptor field or variant (`Facts::of`). The derive links one only where a key states a fact,
/// so a member with none links nothing and answers [`Facts::NONE`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Facts {
    /// `since_engine` and `until_engine`: the engines the member or the variant is of.
    pub engines: VersionRange,
    /// `since_format`.
    pub since_format: Option<FormatVersion>,
    /// `unknown`.
    pub unknown: Option<UnknownRule>,
    /// `foreign_event`.
    pub foreign_event: bool,
    /// `read_by`: the parts of the game that read the member, as the struct names them (empty
    /// when it names none).
    pub read_by: &'static [&'static str],
    /// `getter`: the getter the game reads the member with, as the struct names it.
    pub getter: Option<&'static str>,
    /// The bounds that compare with another field, as the key (`min`, `max`, `above`,
    /// `below`) and the other field's Rust name: a cross-field dependency, whose value is also
    /// what a failed member falls back to. A bound with a number is the descriptor's.
    pub field_bounds: &'static [(&'static str, &'static str)],
}

impl Facts {
    /// No fact: the facts of a member that links none (`..Facts::NONE`).
    pub const NONE: Self = Self {
        engines: VersionRange {
            since: None,
            until: None,
        },
        since_format: None,
        unknown: None,
        foreign_event: false,
        read_by: &[],
        getter: None,
        field_bounds: &[],
    };

    /// The facts a descriptor links as `ext`; [`NONE`](Self::NONE) for one that links none.
    #[must_use]
    pub fn of(ext: Option<Ext>) -> Self {
        ext.and_then(|ext| ext.downcast_ref::<Self>())
            .copied()
            .unwrap_or(Self::NONE)
    }
}

/// What an unknown member is, and the code it is told under: the word of a struct (or of a
/// field, for the object it holds) where it differs from the slice's rule, `unknown =
/// "keep" | "report" | "reject" | "ignore" | "component" | "silent"`, and the rule a hand reader
/// tells a member by ([`Read::unknown`](crate::read::Read::unknown),
/// [`unknown_member`](crate::read::Read::unknown_member)), at the read's unknown severity.
///
/// The reader (`versioning::read_payload`, `read_component`) reads the word from the
/// struct's `Shape` (or a variant's, for its fields) and from the field that holds the
/// object, which comes first. A struct keeps its unknown members when it is marked with
/// `extra: Extra`, says `keep`, or says nothing under a reading that keeps them
/// (`Reading::keeps_unknown`). The reader tells a kept member and one of a struct that says
/// `report` (or nothing) as `UnrecognizedField`, the game's line for an unknown member.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum UnknownRule {
    /// Kept in the document's unknown table and written back (`UnrecognizedField`); a hand
    /// reader's [`Read::unknown`](crate::read::Read::unknown) hands it back to be kept.
    Keep,
    /// Told as an unknown field and not kept (`UnrecognizedField`).
    Report,
    /// Told as read and not kept: nothing reads it and a written document lacks it
    /// (`MemberNotKept`). No word says it; a hand reader tells a member so.
    NotKept,
    /// Kept and written back, and told nothing: the game does not log it and the document keeps
    /// it (the derived read only).
    Silent,
    /// Refused (`DroppedField`, at the slice's unknown severity).
    Reject,
    /// Not kept and told as the game ignoring it (`IgnoredMember`, at the slice's unknown
    /// severity).
    Ignore,
    /// Not kept and told as the game tells a name that is no component of its object
    /// (`UnrecognizedComponent`, at the slice's unknown severity).
    Component,
}
