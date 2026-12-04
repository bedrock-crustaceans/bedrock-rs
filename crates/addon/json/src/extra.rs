//! `Extra`, the marker of a struct that keeps its unknown members, and `UnknownMembers`, the
//! members a hand reader keeps itself; beside the [`Unknown`](crate::Unknown) table they fill.

use std::any::TypeId;

use indexmap::IndexMap;

use crate::descriptor::{Kind, Special};
use crate::{Described, Descriptor, EncodeError, ToJson, Value, Writer, descriptor_of};

/// The mark of a struct whose unknown members are kept for write-back: a struct that keeps
/// them has `#[schema(skip)] pub extra: Extra`. It holds nothing (zero
/// bytes): the reader puts each unknown member of such a struct into the document's
/// [`Unknown`](crate::Unknown) table by the path of its object, and the writer
/// writes them from there after the object's known members. A struct without the field
/// reports its unknown members and does not keep them.
///
/// Braced and without a field, so that `Extra::default()` is how a struct gets one.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Extra {}

/// As a value: the empty object. A struct that keeps its unknown members never writes the mark
/// (its writer skips it); one written on its own has no member.
impl ToJson for Extra {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        w.begin_object()?;
        w.end_object()
    }
}

impl Described for Extra {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "bedrock_addon_json::Extra",
        type_id: TypeId::of::<Self>,
        special: Some(Special::Extra),
        ..Descriptor::EMPTY
    };
}

/// Unknown members a hand reader keeps itself, at their level, for its own writer: a newtype
/// over `IndexMap<String, json::Value>` in document order. The reader never fills it (a
/// struct it reads marks itself with [`Extra`] and its members go to the document's
/// table); a reader that walks a `Value` by hand does, and its writer emits them after the
/// known members.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UnknownMembers(IndexMap<String, Value>);

impl UnknownMembers {
    /// The unknown member `key`.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.0.get(key)
    }

    /// Inserts an unknown member, or replaces it in place; returns the replaced value.
    pub fn insert(&mut self, key: String, value: Value) -> Option<Value> {
        self.0.insert(key, value)
    }

    /// Removes an unknown member, keeping the order of the others.
    pub fn remove(&mut self, key: &str) -> Option<Value> {
        self.0.shift_remove(key)
    }

    /// The unknown members in document order.
    #[allow(clippy::iter_without_into_iter)] // read through `iter`, not by `IntoIterator`
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Value)> + '_ {
        self.0.iter().map(|(key, value)| (key.as_str(), value))
    }

    /// Puts the members in the order of `place`, the place of a member's name.
    #[doc(hidden)]
    pub fn sort_by_place(&mut self, mut place: impl FnMut(&str) -> usize) {
        self.0.sort_by_cached_key(|key, _| place(key));
    }

    /// Adds the members to `object`, after its own, in document order; a member of a key the
    /// object holds replaces it in place.
    pub fn append_to(&self, object: &mut crate::Object) {
        object.extend(
            self.0
                .iter()
                .map(|(key, value)| (key.as_str(), value.clone())),
        );
    }

    /// How many unknown members.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// No unknown members.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl FromIterator<(String, Value)> for UnknownMembers {
    fn from_iter<I: IntoIterator<Item = (String, Value)>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}

impl Extend<(String, Value)> for UnknownMembers {
    fn extend<I: IntoIterator<Item = (String, Value)>>(&mut self, iter: I) {
        self.0.extend(iter);
    }
}

/// As a value: the map of the members, an object, in order.
impl ToJson for UnknownMembers {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        w.begin_object()?;
        for (key, value) in self.iter() {
            w.member(key, value)?;
        }
        w.end_object()
    }
}

impl Described for UnknownMembers {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "bedrock_addon_json::UnknownMembers",
        type_id: TypeId::of::<Self>,
        kind: Kind::Map {
            key: descriptor_of::<String>,
            value: descriptor_of::<Value>,
        },
        special: Some(Special::UnknownMembers),
        ..Descriptor::EMPTY
    };
}
