//! Writing a Molang field back as an untyped `Value`: exactly the form
//! that was read.

use bedrock_addon_json::molang::ConstToken;

use super::{JsonScalar, Molang, MolangList};
use bedrock_addon_json::Object;
use bedrock_addon_json::{Unrepresentable, Value};

/// The JSON value of `value` in the form it was read (`MolangValueRepr::write`): a `Const` as
/// the number an author writes for it (`ConstToken` of `bedrock_addon_json`: `1`, `0.1`), a `Bool` as a bool, a
/// string form as a string, an object form as `{"expression", "version"}`. A `Const` that is
/// not finite has no JSON form.
///
/// Vanilla's own writer folds constant expressions and writes every other one as the object
/// form; a writer that must match it converts first.
// hidden: Molang pass machinery of the crate family, outside SemVer
#[doc(hidden)]
pub fn write(value: &Molang) -> Result<Value, Unrepresentable> {
    scalar_value(value.write())
}

/// The JSON value of a value-or-array field: one value, or an array of the elements' values.
// hidden: Molang pass machinery of the crate family, outside SemVer
#[doc(hidden)]
pub fn write_list(list: &MolangList) -> Result<Value, Unrepresentable> {
    match list {
        MolangList::One(value) => write(value),
        MolangList::Many(elements) => elements
            .iter()
            .map(write_list)
            .collect::<Result<Vec<Value>, _>>()
            .map(Value::from),
    }
}

/// The token `token` as a `Value`. A real is the `f64` of its shortest decimal when that
/// narrows back to the same `f32` (a `Value` holds an `f64`), else the `f32` widened exactly.
fn token_value(token: ConstToken) -> Value {
    match token {
        ConstToken::Integer(n) => Value::from(i64::from(n)),
        ConstToken::Real(x) => {
            let widened = f64::from(x);
            let shortest = format!("{x:?}").parse::<f64>().unwrap_or(widened);
            #[allow(
                clippy::cast_possible_truncation,
                reason = "narrowing is the check: the text must read back as `x`"
            )]
            let reads_back = (shortest as f32).to_bits() == x.to_bits();
            Value::from(if reads_back { shortest } else { widened })
        }
    }
}

fn scalar_value(scalar: JsonScalar) -> Result<Value, Unrepresentable> {
    Ok(match scalar {
        JsonScalar::Number(x) if x.is_nan() => return Err(Unrepresentable::NaN),
        JsonScalar::Number(x) if x == f64::INFINITY => return Err(Unrepresentable::Infinity),
        JsonScalar::Number(x) if x == f64::NEG_INFINITY => {
            return Err(Unrepresentable::NegativeInfinity);
        }
        // `write` gives a `Const` widened exactly, so narrowing gives the constant back.
        #[allow(
            clippy::cast_possible_truncation,
            reason = "the number is an `f32` widened"
        )]
        JsonScalar::Number(x) => token_value(ConstToken::of(x as f32)),
        JsonScalar::Bool(b) => Value::from(b),
        JsonScalar::String(text) => Value::from(&*text),
        JsonScalar::Object {
            expression,
            version,
        } => {
            let mut object = Object::new();
            object.insert("expression", Value::from(&*expression));
            object.insert("version", Value::from(i64::from(version.0)));
            Value::from(object)
        }
        // `write` never gives another shape; a newer molang's would have no JSON form here.
        _ => return Err(Unrepresentable::Unsupported),
    })
}
