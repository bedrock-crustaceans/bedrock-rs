//! `ToJson` for the types of std and the crates the add-on types hold: scalars, strings,
//! options, sequences, maps, pointers, and the untyped `Value`.
//!
//! No impl for `HashMap` or `HashSet`: their order is no order, so a written document would
//! change from one run to the next. A field that is written holds an `IndexMap` or a
//! `BTreeMap`.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use indexmap::{IndexMap, IndexSet};

use super::{ToJson, Writer};
use crate::value::Integer;
use crate::{EncodeError, Unrepresentable, Value};

/// A map key: the string a member of the written object is named by.
///
/// Implemented for the string types; a type whose JSON form is a string (an identifier, a
/// unit enum, a `via` type) implements it with the same text, so a map keyed by it writes as
/// an object.
pub trait JsonKey {
    /// The member name.
    fn json_key(&self) -> Cow<'_, str>;
}

impl JsonKey for str {
    fn json_key(&self) -> Cow<'_, str> {
        Cow::Borrowed(self)
    }
}

impl JsonKey for String {
    fn json_key(&self) -> Cow<'_, str> {
        Cow::Borrowed(self)
    }
}

impl JsonKey for Box<str> {
    fn json_key(&self) -> Cow<'_, str> {
        Cow::Borrowed(self)
    }
}

impl JsonKey for Arc<str> {
    fn json_key(&self) -> Cow<'_, str> {
        Cow::Borrowed(self)
    }
}

impl JsonKey for Cow<'_, str> {
    fn json_key(&self) -> Cow<'_, str> {
        Cow::Borrowed(self)
    }
}

impl<K: JsonKey + ?Sized> JsonKey for &K {
    fn json_key(&self) -> Cow<'_, str> {
        (**self).json_key()
    }
}

impl<T: ToJson + ?Sized> ToJson for &T {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        (**self).write_to(w)
    }
}

impl ToJson for () {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        w.null()
    }
}

impl ToJson for bool {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        w.bool(*self)
    }
}

/// The integers that widen to `i64` or `u64` without loss.
macro_rules! integers {
    ($($t:ty => $method:ident),* $(,)?) => {$(
        impl ToJson for $t {
            fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
                w.$method((*self).into())
            }
        }
    )*};
}

integers!(
    i8 => i64, i16 => i64, i32 => i64, i64 => i64, i128 => i128,
    u8 => u64, u16 => u64, u32 => u64, u64 => u64, u128 => u128,
);

impl ToJson for isize {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        // An `isize` is at most 64 bits on every target Rust has.
        w.i128((*self) as i128)
    }
}

impl ToJson for usize {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        // A `usize` is at most 64 bits on every target Rust has.
        w.u128((*self) as u128)
    }
}

impl ToJson for f32 {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        w.f32(*self)
    }
}

impl ToJson for f64 {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        w.f64(*self)
    }
}

impl ToJson for char {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        w.str(self.encode_utf8(&mut [0; 4]))
    }
}

impl ToJson for str {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        w.str(self)
    }
}

impl ToJson for String {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        w.str(self)
    }
}

/// A path as its text; one that is not UTF-8 has no JSON form.
impl ToJson for Path {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        match self.to_str() {
            Some(text) => w.str(text),
            None => Err(w.refuse(Unrepresentable::Unsupported)),
        }
    }
}

impl ToJson for PathBuf {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        self.as_path().write_to(w)
    }
}

/// A UUID in its hyphenated lower-case form (`8-4-4-4-12` hex digits).
impl ToJson for uuid::Uuid {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        w.str(
            self.hyphenated()
                .encode_lower(&mut uuid::Uuid::encode_buffer()),
        )
    }
}

/// `None` is `null`: an element, a map's value or a root has its place. A named member that is
/// `None` is left out by its struct ([`Writer::member_opt`]).
impl<T: ToJson> ToJson for Option<T> {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        match self {
            Some(value) => value.write_to(w),
            None => w.null(),
        }
    }
}

/// The elements of `items` as an array.
fn array<'i, T: ToJson + 'i>(
    w: &mut Writer,
    items: impl IntoIterator<Item = &'i T>,
) -> Result<(), EncodeError> {
    w.begin_array()?;
    for item in items {
        w.write(item)?;
    }
    w.end_array()
}

/// The members of `members` as an object, in their order.
fn object<'m, K: JsonKey + 'm, V: ToJson + 'm>(
    w: &mut Writer,
    members: impl IntoIterator<Item = (&'m K, &'m V)>,
) -> Result<(), EncodeError> {
    w.begin_object()?;
    for (key, value) in members {
        w.member(&key.json_key(), value)?;
    }
    w.end_object()
}

impl<T: ToJson> ToJson for [T] {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        array(w, self)
    }
}

impl<T: ToJson, const N: usize> ToJson for [T; N] {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        array(w, self)
    }
}

impl<T: ToJson> ToJson for Vec<T> {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        array(w, self)
    }
}

impl<T: ToJson, S> ToJson for IndexSet<T, S> {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        array(w, self)
    }
}

impl<T: ToJson> ToJson for BTreeSet<T> {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        array(w, self)
    }
}

impl<K: JsonKey, V: ToJson, S> ToJson for IndexMap<K, V, S> {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        object(w, self)
    }
}

impl<K: JsonKey, V: ToJson> ToJson for BTreeMap<K, V> {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        object(w, self)
    }
}

/// The bytes as an array of numbers, as a list of `u8`.
impl ToJson for bytes::Bytes {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        array(w, self.as_ref())
    }
}

impl<T: ToJson + ?Sized> ToJson for Box<T> {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        (**self).write_to(w)
    }
}

impl<T: ToJson + ?Sized> ToJson for Arc<T> {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        (**self).write_to(w)
    }
}

impl<B: ToJson + ToOwned + ?Sized> ToJson for Cow<'_, B> {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        (**self).write_to(w)
    }
}

/// A tuple as an array of its fields.
macro_rules! tuples {
    ($(($($t:ident $i:tt),+))*) => {$(
        impl<$($t: ToJson),+> ToJson for ($($t,)+) {
            fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
                w.begin_array()?;
                $(w.write(&self.$i)?;)+
                w.end_array()
            }
        }
    )*};
}

tuples! {
    (A 0)
    (A 0, B 1)
    (A 0, B 1, C 2)
    (A 0, B 1, C 2, D 3)
    (A 0, B 1, C 2, D 3, E 4)
    (A 0, B 1, C 2, D 3, E 4, F 5)
    (A 0, B 1, C 2, D 3, E 4, F 5, G 6)
    (A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7)
    (A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8)
    (A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9)
    (A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10)
    (A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11)
}

/// The value as it is, a number with its int / real tag (a real `1.0` stays `1.0`). A real
/// that is not finite is refused at its path.
impl ToJson for Value {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        match self {
            Self::Null => w.null(),
            Self::Bool(flag) => w.bool(*flag),
            Self::Number(number) => match number.integer() {
                Some(Integer::I64(n)) => w.i64(n),
                Some(Integer::U64(n)) => w.u64(n),
                None if w.writing().expanded_reals => w.expanded_real(number.as_f64()),
                None => w.f64(number.as_f64()),
            },
            Self::String(text) => w.str(text),
            Self::Array(elements) => {
                w.begin_array()?;
                for element in elements {
                    w.write(element)?;
                }
                w.end_array()
            }
            Self::Object(members) => {
                w.begin_object()?;
                for (key, member) in members {
                    w.member(key, member)?;
                }
                w.end_object()
            }
        }
    }
}
