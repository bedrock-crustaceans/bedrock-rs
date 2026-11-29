//! The reads of the forms from a [`Value`]: private helpers that check one kind of member and
//! tell the path of what they refuse.

use bedrock_addon_json::{JsonPath, Object, Value};

use crate::error::FormError;

/// A type read from a member of a document.
pub(crate) trait FromValue: Sized {
    /// Reads the value found at `at`.
    fn from_value(value: &Value, at: &JsonPath) -> Result<Self, FormError>;
}

/// A form type that is an object of known members.
pub(crate) trait Members: Sized {
    /// The names of its members.
    const KEYS: &'static [&'static str];

    /// Reads the members of `object`, the one found at `at`.
    fn from_members(object: &Object, at: &JsonPath) -> Result<Self, FormError>;
}

impl<T: Members> FromValue for T {
    fn from_value(value: &Value, at: &JsonPath) -> Result<Self, FormError> {
        T::from_members(object(value, at, T::KEYS)?, at)
    }
}

/// `value` as an object whose members are all among `known`.
pub(crate) fn object<'a>(
    value: &'a Value,
    at: &JsonPath,
    known: &[&str],
) -> Result<&'a Object, FormError> {
    let object = as_object(value, at)?;
    deny_unknown(object, at, known)?;
    Ok(object)
}

/// `value` as an object.
pub(crate) fn as_object<'a>(value: &'a Value, at: &JsonPath) -> Result<&'a Object, FormError> {
    match value {
        Value::Object(object) => Ok(object),
        other => Err(wrong_type(at, "an object", other)),
    }
}

/// The members of `object` read as the variant `T`, beside the `type` that names it.
pub(crate) fn variant<T: Members>(object: &Object, at: &JsonPath) -> Result<T, FormError> {
    let known: Vec<&str> = T::KEYS.iter().copied().chain(["type"]).collect();
    deny_unknown(object, at, &known)?;
    T::from_members(object, at)
}

/// Refuses the first member of `object` that is not in `known`.
pub(crate) fn deny_unknown(
    object: &Object,
    at: &JsonPath,
    known: &[&str],
) -> Result<(), FormError> {
    match object.keys().find(|key| !known.contains(&key.as_str())) {
        Some(key) => Err(FormError::UnknownMember {
            at: at.clone(),
            key: key.clone(),
        }),
        None => Ok(()),
    }
}

fn wrong_type(at: &JsonPath, expected: &'static str, found: &Value) -> FormError {
    FormError::WrongType {
        at: at.clone(),
        expected,
        found: found.json_type(),
    }
}

/// The member `key` of `object`, which the form requires.
fn required<'a>(
    object: &'a Object,
    at: &JsonPath,
    key: &'static str,
) -> Result<&'a Value, FormError> {
    object.get(key).ok_or_else(|| FormError::MissingMember {
        at: at.clone(),
        key,
    })
}

/// The string member `key`.
pub(crate) fn str(object: &Object, at: &JsonPath, key: &'static str) -> Result<String, FormError> {
    match required(object, at, key)? {
        Value::String(text) => Ok(text.clone()),
        other => Err(wrong_type(&at.child(key), "a string", other)),
    }
}

/// The number member `key`; a whole number is as good as a real.
pub(crate) fn f64(object: &Object, at: &JsonPath, key: &'static str) -> Result<f64, FormError> {
    let value = required(object, at, key)?;
    value
        .as_f64()
        .ok_or_else(|| wrong_type(&at.child(key), "a number", value))
}

/// The member `key` as an `i32`: a whole number that fits (`2.0` is `2`).
pub(crate) fn i32(object: &Object, at: &JsonPath, key: &'static str) -> Result<i32, FormError> {
    let value = required(object, at, key)?;
    let Value::Number(number) = value else {
        return Err(wrong_type(&at.child(key), "a number", value));
    };
    number
        .as_i32()
        .ok_or_else(|| FormError::NotAnI32 { at: at.child(key) })
}

/// The boolean member `key`.
pub(crate) fn bool(object: &Object, at: &JsonPath, key: &'static str) -> Result<bool, FormError> {
    let value = required(object, at, key)?;
    value
        .as_bool()
        .ok_or_else(|| wrong_type(&at.child(key), "a boolean", value))
}

/// The member `key` read as a `T`; `None` where it is absent or `null`.
pub(crate) fn opt<T: FromValue>(
    object: &Object,
    at: &JsonPath,
    key: &'static str,
) -> Result<Option<T>, FormError> {
    match object.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => T::from_value(value, &at.child(key)).map(Some),
    }
}

/// The member `key` read as a `T`.
pub(crate) fn member<T: FromValue>(
    object: &Object,
    at: &JsonPath,
    key: &'static str,
) -> Result<T, FormError> {
    T::from_value(required(object, at, key)?, &at.child(key))
}

/// The array member `key`, each element read as a `T`.
pub(crate) fn list<T: FromValue>(
    object: &Object,
    at: &JsonPath,
    key: &'static str,
) -> Result<Vec<T>, FormError> {
    let value = required(object, at, key)?;
    let here = at.child(key);
    let Value::Array(items) = value else {
        return Err(wrong_type(&here, "an array", value));
    };
    items
        .iter()
        .enumerate()
        .map(|(index, item)| T::from_value(item, &here.index(index)))
        .collect()
}

/// The `type` member of `object`: which of `names` the object is.
pub(crate) fn tag(
    object: &Object,
    at: &JsonPath,
    names: &'static [&'static str],
) -> Result<&'static str, FormError> {
    let here = at.child("type");
    match required(object, at, "type")? {
        Value::String(found) => names
            .iter()
            .find(|name| **name == found)
            .copied()
            .ok_or_else(|| FormError::UnknownVariant {
                at: here,
                found: found.clone(),
                expected: names,
            }),
        other => Err(wrong_type(&here, "a string", other)),
    }
}

impl FromValue for String {
    fn from_value(value: &Value, at: &JsonPath) -> Result<Self, FormError> {
        match value {
            Value::String(text) => Ok(text.clone()),
            other => Err(wrong_type(at, "a string", other)),
        }
    }
}

/// Implements the public `TryFrom<&Value>` of a form type through its [`FromValue`].
macro_rules! try_from_value {
    ($($ty:ty),+ $(,)?) => {$(
        impl TryFrom<&bedrock_addon_json::Value> for $ty {
            type Error = $crate::error::FormError;

            fn try_from(value: &bedrock_addon_json::Value) -> Result<Self, Self::Error> {
                <$ty as $crate::read::FromValue>::from_value(value, &bedrock_addon_json::JsonPath::new())
            }
        }
    )+};
}
pub(crate) use try_from_value;
