//! The writer of a typed value to a JSON `Value`: [`write_value`], the twin of
//! [`read_value`](super::read_value). The value writes itself ([`ToJson`]); this is the
//! entry point that builds the `Value` backend's result under a [`Writing`]'s float and
//! unknown-member rules.

use bedrock_addon_json::{EncodeError, ToJson, Value};

use bedrock_addon_json::Writing;

/// `value` as JSON, floats as reals.
///
/// # Errors
///
/// Returns `EncodeError::NotRepresentable` at the member that has no JSON form: a float that
/// is not finite, a value nested past `MAX_JSON_DEPTH`, a map key that is no string, a type the
/// writer has no form for.
pub fn write_value<T: ToJson + ?Sized>(value: &T) -> Result<Value, EncodeError> {
    write_value_with(value, Writing::REAL)
}

/// [`write_value`] by `writing`'s rules.
///
/// # Errors
///
/// As [`write_value`].
pub fn write_value_with<T: ToJson + ?Sized>(
    value: &T,
    writing: Writing,
) -> Result<Value, EncodeError> {
    bedrock_addon_json::to_value(value, writing)
}

#[cfg(test)]
mod tests;
