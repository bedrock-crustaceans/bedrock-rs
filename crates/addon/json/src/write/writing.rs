//! The writer's settings: what a type leaves open (the form of a float) and what a writer
//! refuses that a reader would not read back.

/// How the writer spells what a type leaves open: the form of a float; and what it refuses
/// that a reader would not read back: an unknown member, a Molang bool.
///
/// The settings are the caller's; an impl of [`ToJson`](crate::ToJson) reads them from the
/// [`Writer`](crate::Writer) ([`Writer::writing`](crate::Writer::writing)) where its type has a
/// choice to make.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Writing {
    /// How an `f32` is written.
    pub floats: Floats,
    /// What becomes of the members of a struct's field of unknown members (core's
    /// `UnknownMembers`).
    pub unknown: Unknowns,
    /// Whether a Molang bool is refused at its path: a reader that takes no bool for a Molang
    /// member (particle's 1.20.80 reader) reads none back.
    pub refuse_molang_bools: bool,
    /// How a `Value`'s real is spelt: see [`Writing::COMPACT`].
    pub expanded_reals: bool,
}

/// What the writer makes of the members of a struct's field of unknown members.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Unknowns {
    /// Written after the struct's members, each whose key no member took; the typed member
    /// stands.
    #[default]
    KnownWins,
    /// Written after the struct's members; one named like a member of the struct (written or
    /// not) is refused at its key, since it would replace that member in the text.
    NoneNamedKnown,
    /// Each refused at its key: a document a strict reader reads has no place for one
    /// (particle's 1.20.80 reader).
    Refused,
}

impl Writing {
    /// Floats as reals (`1.0`): what the document writers of the add-on write for a float.
    pub const REAL: Self = Self {
        floats: Floats::Real,
        unknown: Unknowns::KnownWins,
        refuse_molang_bools: false,
        expanded_reals: false,
    };
    /// A whole float as an integer (`1`): the node-tree families (geometry).
    pub const WHOLE: Self = Self {
        floats: Floats::Whole,
        ..Self::REAL
    };

    /// The spelling a conversion that types a `Value` by writing and reading it wants: an
    /// integral real of a `Value` as an integer (`1.0` is `1`, a negative zero `0`), the other
    /// reals in Rust's shortest spelling written out in full (`1e300` is a `1` and 300 zeros),
    /// and a real that is not finite as `null`, which no other writing spells.
    pub const COMPACT: Self = Self {
        expanded_reals: true,
        ..Self::REAL
    };

    /// The same writing, with the members of a field of unknown members as `unknown` says.
    #[must_use]
    pub const fn unknown(self, unknown: Unknowns) -> Self {
        Self { unknown, ..self }
    }

    /// The same writing, refusing a Molang bool at its path.
    #[must_use]
    pub const fn refusing_molang_bools(self) -> Self {
        Self {
            refuse_molang_bools: true,
            ..self
        }
    }
}

/// How an `f32` is written; either way the shortest decimal that reads back as the same `f32`
/// (`0.1`, not the widened `0.10000000149011612`). An `f64` is always written as a real.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Floats {
    /// A real: a whole number with its `.0`, so the real tag a reader may look at survives.
    #[default]
    Real,
    /// A whole number below `9e15` in magnitude as an integer, a negative zero as `-0.0`,
    /// the rest as reals.
    Whole,
}
