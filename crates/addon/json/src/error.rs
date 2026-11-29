//! Why a value could not be written.

use std::fmt;

use crate::JsonPath;

/// Why a value could not be written as JSON.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum EncodeError {
    /// A value with no JSON spelling (a non-finite number).
    #[error("{what} cannot be written as JSON (at `{at}`)")]
    NotRepresentable {
        /// Where in the document.
        at: JsonPath,
        /// What could not be written.
        what: Unrepresentable,
    },
}

impl EncodeError {
    /// The refusal of the value at `at`, as `what`.
    #[must_use]
    pub fn not_representable(at: JsonPath, what: Unrepresentable) -> Self {
        Self::NotRepresentable { at, what }
    }

    /// The refusal of the value at `at` as one no document holds ([`Unrepresentable::Unsupported`]).
    #[must_use]
    pub fn unsupported(at: JsonPath) -> Self {
        Self::not_representable(at, Unrepresentable::Unsupported)
    }

    /// The error at its path below `prefix`: a writer that wrote a part of a document on its
    /// own (an element, a member's value) puts the part's path back in its place.
    #[must_use]
    pub fn below(self, prefix: &JsonPath) -> Self {
        match self {
            Self::NotRepresentable { at, what } => Self::NotRepresentable {
                at: prefix.join(&at),
                what,
            },
        }
    }
}

/// What [`EncodeError::NotRepresentable`] found.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Unrepresentable {
    /// A NaN: JSON has no spelling for it.
    NaN,
    /// Positive infinity.
    Infinity,
    /// Negative infinity.
    NegativeInfinity,
    /// An array or object nested deeper than the readers follow a text (128 levels): the
    /// text would be one no reader of the crate reads back.
    TooDeep,
    /// A value whose type refuses to be written: a Molang constant that is not finite (its
    /// proxy refuses it), or a type the JSON writer has no form for.
    Unsupported,
}

/// What the refusal says of the value, to read after "cannot be written as JSON": `NaN`,
/// `infinity`, `-infinity`, `a value nested too deep`, `a value with no JSON form`.
impl fmt::Display for Unrepresentable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NaN => "NaN",
            Self::Infinity => "infinity",
            Self::NegativeInfinity => "-infinity",
            Self::TooDeep => "a value nested too deep",
            Self::Unsupported => "a value with no JSON form",
        })
    }
}

impl Unrepresentable {
    /// The refusal of the float `x` when no JSON spells it (a NaN or an infinity); `None` for
    /// a finite one.
    pub fn of_float(x: f64) -> Option<Self> {
        if x.is_nan() {
            Some(Self::NaN)
        } else if x == f64::INFINITY {
            Some(Self::Infinity)
        } else if x == f64::NEG_INFINITY {
            Some(Self::NegativeInfinity)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_below_a_prefix_is_at_the_prefix_and_its_own_path() {
        let error = EncodeError::NotRepresentable {
            at: JsonPath::of_keys(["scale"]).index(1),
            what: Unrepresentable::NaN,
        };
        let EncodeError::NotRepresentable { at, what } = error.below(&JsonPath::new().index(3));
        assert_eq!(
            (at.to_string(), what),
            ("3/scale/1".into(), Unrepresentable::NaN)
        );
    }

    #[test]
    fn every_refusal_reads_as_a_noun_phrase() {
        let all = [
            Unrepresentable::NaN,
            Unrepresentable::Infinity,
            Unrepresentable::NegativeInfinity,
            Unrepresentable::TooDeep,
            Unrepresentable::Unsupported,
        ];
        let said: Vec<_> = all.iter().map(ToString::to_string).collect();
        assert_eq!(
            said,
            [
                "NaN",
                "infinity",
                "-infinity",
                "a value nested too deep",
                "a value with no JSON form"
            ]
        );
    }

    #[test]
    fn a_float_is_refused_by_what_it_is() {
        assert_eq!(
            Unrepresentable::of_float(f64::NAN),
            Some(Unrepresentable::NaN)
        );
        assert_eq!(
            Unrepresentable::of_float(f64::NEG_INFINITY),
            Some(Unrepresentable::NegativeInfinity)
        );
        assert_eq!(Unrepresentable::of_float(1.5), None);
    }
}
