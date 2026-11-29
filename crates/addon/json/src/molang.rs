//! `ToJson` and `Described` for the molang crate's JSON types, and the token a Molang constant
//! is written as.
//!
//! A Molang value is written in the form it was read: a constant as the number an author
//! writes for it ([`ConstToken`]), a bool as a bool (refused where the writing says so,
//! [`Writing::refuse_molang_bools`](crate::Writing::refuse_molang_bools)), an expression as its
//! string or as the object form `{"expression", "version"}`.

use std::any::TypeId;

use molang::json::{MolangSource, MolangValueRepr, SourceForm};
use molang::version::RawVersion;

use crate::descriptor::{Described, Descriptor, Field, Form, Kind, Special, Struct};
use crate::{EncodeError, Floats, ToJson, Unrepresentable, Writer, descriptor_of};

/// How a finite Molang constant is written: the token an author writes for the value, as far
/// as the constant (an `f32`) holds it.
///
/// A constant does not keep its spelling, so the writer picks the one that leaves the most
/// documents as they were written: an integral value is an integer (`1`, not `1.0`), any other
/// the shortest decimal that reads back as the same `f32` (`0.1`, not the widened
/// `0.10000000149011612`). `1.0` is therefore rewritten `1` and `0.10` rewritten `0.1`; the
/// value never changes.
// Vanilla reads a Molang number as a number whatever its token: the int / real tag of the
// token is not looked at, unlike a plain float member's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ConstToken {
    /// An integer token: an integral value an `f32` holds exactly as an integer (below 2^24
    /// in magnitude), except negative zero.
    Integer(i32),
    /// A real token: the shortest decimal of the `f32`, with `.0` when it is integral.
    Real(f32),
}

impl ConstToken {
    /// The first integer magnitude an `f32` does not hold next to all its neighbours.
    const EXACT_INTEGERS: f32 = 16_777_216.0;

    /// The token of the finite constant `x`.
    pub fn of(x: f32) -> Self {
        let integral = x.fract() == 0.0 && x.abs() < Self::EXACT_INTEGERS;
        let negative_zero = x == 0.0 && x.is_sign_negative();
        if integral && !negative_zero {
            #[allow(
                clippy::cast_possible_truncation,
                reason = "integral and below 2^24 in magnitude"
            )]
            Self::Integer(x as i32)
        } else {
            Self::Real(x)
        }
    }
}

impl ToJson for ConstToken {
    /// A real token is a real whatever the writing's float rule: the rule is a plain float
    /// member's, and a constant's form is its own.
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        match *self {
            Self::Integer(n) => w.i64(i64::from(n)),
            Self::Real(x) => w.f32_with(x, Floats::Real),
        }
    }
}

/// A constant as its token (one that is not finite refused as the float it is), a bool as a
/// bool (refused under `refuse_molang_bools`), an expression as [`MolangSource`] writes it.
impl ToJson for MolangValueRepr {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        match self {
            Self::Const(x) => match Unrepresentable::of_float(f64::from(*x)) {
                Some(what) => Err(w.refuse(what)),
                None => ConstToken::of(*x).write_to(w),
            },
            Self::Bool(_) if w.writing().refuse_molang_bools => {
                Err(w.refuse(Unrepresentable::Unsupported))
            }
            Self::Bool(flag) => w.bool(*flag),
            Self::Expr(source) => source.write_to(w),
            // A form a newer molang has: no JSON form here.
            _ => Err(w.refuse(Unrepresentable::Unsupported)),
        }
    }
}

/// A string form as its string, the object form as `{"expression": .., "version": ..}`.
impl ToJson for MolangSource {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        match self.form() {
            SourceForm::String { .. } => w.str(self.as_str()),
            SourceForm::Object { version } => {
                w.begin_object()?;
                w.member("expression", self.as_str())?;
                w.member("version", &version)?;
                w.end_object()
            }
            // A form a newer molang has: no JSON form here.
            _ => Err(w.refuse(Unrepresentable::Unsupported)),
        }
    }
}

/// The version number.
impl ToJson for RawVersion {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        w.i64(i64::from(self.0))
    }
}

impl Described for MolangValueRepr {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "molang::json::MolangValueRepr",
        type_id: TypeId::of::<Self>,
        special: Some(Special::Molang),
        ..Descriptor::EMPTY
    };
}

impl Described for MolangSource {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "molang::json::MolangSource",
        type_id: TypeId::of::<Self>,
        special: Some(Special::MolangSource),
        ..Descriptor::EMPTY
    };
}

impl Described for RawVersion {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "molang::version::RawVersion",
        type_id: TypeId::of::<Self>,
        kind: Kind::Struct(Struct {
            form: Form::Tuple,
            fields: &[Field {
                name: "0",
                rust_name: "0",
                descriptor: descriptor_of::<i16>,
                ..Field::EMPTY
            }],
            transparent: true,
        }),
        ..Descriptor::EMPTY
    };
}

/// The molang crate's name for the same type.
impl From<crate::JsonType> for molang::json::JsonType {
    fn from(kind: crate::JsonType) -> Self {
        match kind {
            crate::JsonType::Null => Self::Null,
            crate::JsonType::Bool => Self::Bool,
            crate::JsonType::Number => Self::Number,
            crate::JsonType::String => Self::String,
            crate::JsonType::Array => Self::Array,
            crate::JsonType::Object => Self::Object,
        }
    }
}

#[cfg(test)]
mod tests {
    use molang::json::{MolangSource, MolangValueRepr};
    use molang::version::RawVersion;

    use super::ConstToken;
    use crate::{EncodeError, Unrepresentable, WriteStyle, Writing, to_text_with, to_value};

    fn text(value: &MolangValueRepr, writing: Writing) -> String {
        to_text_with(value, WriteStyle::COMPACT, writing).unwrap()
    }

    #[test]
    fn a_constant_is_written_as_the_token_an_author_writes() {
        assert_eq!(text(&MolangValueRepr::Const(1.0), Writing::REAL), "1");
        assert_eq!(text(&MolangValueRepr::Const(-3.0), Writing::REAL), "-3");
        assert_eq!(text(&MolangValueRepr::Const(0.1), Writing::REAL), "0.1");
        assert_eq!(text(&MolangValueRepr::Const(-0.0), Writing::REAL), "-0.0");
        assert_eq!(
            text(&MolangValueRepr::Const(16_777_216.0), Writing::REAL),
            "16777216.0"
        );
    }

    #[test]
    fn a_real_token_stays_a_real_under_the_whole_float_rule() {
        assert_eq!(
            text(&MolangValueRepr::Const(16_777_216.0), Writing::WHOLE),
            "16777216.0"
        );
        assert_eq!(ConstToken::of(16_777_216.0), ConstToken::Real(16_777_216.0));
    }

    #[test]
    fn a_constant_that_is_not_finite_is_refused_as_its_float() {
        let error = to_text_with(
            &MolangValueRepr::Const(f32::NAN),
            WriteStyle::COMPACT,
            Writing::REAL,
        );
        assert!(matches!(
            error,
            Err(EncodeError::NotRepresentable {
                what: Unrepresentable::NaN,
                ..
            })
        ));
    }

    #[test]
    fn a_bool_is_a_bool_unless_the_writing_refuses_it() {
        assert_eq!(text(&MolangValueRepr::Bool(true), Writing::REAL), "true");
        let refused = to_text_with(
            &vec![MolangValueRepr::Const(1.0), MolangValueRepr::Bool(false)],
            WriteStyle::COMPACT,
            Writing::REAL.refusing_molang_bools(),
        );
        match refused {
            Err(EncodeError::NotRepresentable { at, what }) => {
                assert_eq!(
                    (at.to_string(), what),
                    ("1".into(), Unrepresentable::Unsupported)
                );
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn an_expression_is_its_string_or_the_object_form() {
        let string = MolangValueRepr::Expr(MolangSource::string("q.x", 3));
        assert_eq!(text(&string, Writing::REAL), r#""q.x""#);
        let object = MolangValueRepr::Expr(MolangSource::object("q.x", -5));
        assert_eq!(
            text(&object, Writing::REAL),
            r#"{"expression":"q.x","version":-5}"#
        );
        assert_eq!(
            to_text_with(&RawVersion(12), WriteStyle::COMPACT, Writing::REAL).unwrap(),
            "12"
        );
    }

    #[test]
    fn the_value_backend_writes_what_the_text_reads_as() {
        for value in [
            MolangValueRepr::Const(0.1),
            MolangValueRepr::Const(7.0),
            MolangValueRepr::Expr(MolangSource::object("a", 1)),
        ] {
            let tree = to_value(&value, Writing::REAL).unwrap();
            assert_eq!(
                to_text_with(&tree, WriteStyle::COMPACT, Writing::REAL).unwrap(),
                text(&value, Writing::REAL)
            );
        }
    }
}
