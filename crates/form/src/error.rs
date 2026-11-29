use bedrock_addon_json::{EncodeError, JsonPath, JsonType, parse::Fault};
use thiserror::Error;

/// Why a form could not be read from JSON or written as JSON.
///
/// Every read failure names the [`JsonPath`] of the member that caused it.
#[derive(Error, Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum FormError {
    /// The text is not JSON.
    #[error("the text is not JSON: {0}")]
    Syntax(#[from] Fault),
    /// A member holds another kind of value than the form takes there.
    #[error("expected {expected} at `{at}`, found {found}")]
    WrongType {
        /// Where in the document.
        at: JsonPath,
        /// What the form takes there.
        expected: &'static str,
        /// What the document holds there.
        found: JsonType,
    },
    /// A number the member cannot hold: a fraction or a value out of range for an `i32`.
    #[error("the number at `{at}` is not a whole number that fits an i32")]
    NotAnI32 {
        /// Where in the document.
        at: JsonPath,
    },
    /// A member the form requires is absent.
    #[error("missing member `{key}` at `{at}`")]
    MissingMember {
        /// The object that lacks it.
        at: JsonPath,
        /// The member's name.
        key: &'static str,
    },
    /// A member the form has no place for.
    #[error("unknown member `{key}` at `{at}`")]
    UnknownMember {
        /// The object that holds it.
        at: JsonPath,
        /// The member's name.
        key: String,
    },
    /// A `type` that names none of the variants.
    #[error("unknown type `{found}` at `{at}`, expected one of {expected:?}")]
    UnknownVariant {
        /// The `type` member.
        at: JsonPath,
        /// What the document holds there.
        found: String,
        /// The names the member takes.
        expected: &'static [&'static str],
    },
    /// The form cannot be written as JSON (a slider value that is not finite).
    #[error("the form cannot be written: {0}")]
    Write(#[from] EncodeError),
}
