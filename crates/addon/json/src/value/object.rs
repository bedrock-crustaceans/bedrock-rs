//! A JSON object: members in the order they were written.

use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::{Index, IndexMut};

use indexmap::IndexMap;

use super::Value;

/// A JSON object: its members by name, in the order they were inserted.
///
/// Inserting a name the object holds replaces the value in that member's place; removing a
/// member keeps the order of the rest. Two objects are equal when they hold the same members,
/// in any order.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Object {
    /// Boxed, so that a [`Value`] is the size of a string or an array, not of a map.
    members: Box<IndexMap<String, Value>>,
}

impl Object {
    /// An empty object.
    pub fn new() -> Self {
        Self::default()
    }

    /// An empty object with room for `capacity` members.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            members: Box::new(IndexMap::with_capacity(capacity)),
        }
    }

    /// The number of members.
    pub fn len(&self) -> usize {
        self.members.len()
    }

    /// Whether the object has no member.
    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }

    /// The value of member `key`.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.members.get(key)
    }

    /// The value of member `key`, to change.
    pub fn get_mut(&mut self, key: &str) -> Option<&mut Value> {
        self.members.get_mut(key)
    }

    /// The name and value of member `key`.
    pub fn get_key_value(&self, key: &str) -> Option<(&String, &Value)> {
        self.members.get_key_value(key)
    }

    /// Whether the object has a member `key`.
    pub fn contains_key(&self, key: &str) -> bool {
        self.members.contains_key(key)
    }

    /// Sets member `key` to `value`: in its place when the object has it (the old value is
    /// returned), else as the last member.
    pub fn insert(&mut self, key: impl Into<String>, value: impl Into<Value>) -> Option<Value> {
        self.members.insert(key.into(), value.into())
    }

    /// Removes member `key`, keeping the order of the rest, and returns its value.
    pub fn remove(&mut self, key: &str) -> Option<Value> {
        self.members.shift_remove(key)
    }

    /// Removes member `key`, keeping the order of the rest, and returns its name and value.
    pub fn remove_entry(&mut self, key: &str) -> Option<(String, Value)> {
        self.members.shift_remove_entry(key)
    }

    /// Keeps the members `keep` is true of, in their order.
    pub fn retain(&mut self, mut keep: impl FnMut(&str, &mut Value) -> bool) {
        self.members.retain(|key, value| keep(key, value));
    }

    /// Removes every member.
    pub fn clear(&mut self) {
        self.members.clear();
    }

    /// The member names, in order.
    pub fn keys(&self) -> Keys<'_> {
        Keys(self.members.keys())
    }

    /// The member values, in order.
    pub fn values(&self) -> Values<'_> {
        Values(self.members.values())
    }

    /// The member values, in order, to change.
    pub fn values_mut(&mut self) -> ValuesMut<'_> {
        ValuesMut(self.members.values_mut())
    }

    /// The members, in order.
    pub fn iter(&self) -> Iter<'_> {
        Iter(self.members.iter())
    }

    /// The members, in order, their values to change.
    pub fn iter_mut(&mut self) -> IterMut<'_> {
        IterMut(self.members.iter_mut())
    }

    /// The object with member `key` set to `value` (see [`insert`](Self::insert)): a
    /// builder step.
    #[must_use]
    pub fn with(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self {
        self.insert(key, value);
        self
    }

    /// Sets member `key` to `value` when there is one; `None` leaves the object as it is.
    pub fn put_opt<V: Into<Value>>(
        &mut self,
        key: impl Into<String>,
        value: Option<V>,
    ) -> &mut Self {
        if let Some(value) = value {
            self.insert(key, value);
        }
        self
    }

    /// Sets member `key` to `value` unless it is an empty array or object.
    pub fn put_unless_empty(
        &mut self,
        key: impl Into<String>,
        value: impl Into<Value>,
    ) -> &mut Self {
        let value = value.into();
        let empty = match &value {
            Value::Array(elements) => elements.is_empty(),
            Value::Object(members) => members.is_empty(),
            _ => false,
        };
        if !empty {
            self.insert(key, value);
        }
        self
    }
}

/// Equal objects hash alike, whatever the order of their members.
impl Hash for Object {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let mut total = 0_u64;
        for member in self.members.iter() {
            let mut hasher = std::hash::DefaultHasher::new();
            member.hash(&mut hasher);
            total = total.wrapping_add(hasher.finish());
        }
        self.members.len().hash(state);
        total.hash(state);
    }
}

/// The members as a map, in order.
impl fmt::Debug for Object {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.members.iter()).finish()
    }
}

/// The value of member `key`, or `null` when the object has none.
impl Index<&str> for Object {
    type Output = Value;

    fn index(&self, key: &str) -> &Value {
        self.get(key).unwrap_or(&Value::NULL)
    }
}

/// The value of member `key`, to change.
///
/// # Panics
///
/// When the object has no member `key`.
impl IndexMut<&str> for Object {
    fn index_mut(&mut self, key: &str) -> &mut Value {
        match self.members.get_mut(key) {
            Some(value) => value,
            None => panic!("no member `{key}` in the object"),
        }
    }
}

impl<K: Into<String>, V: Into<Value>> FromIterator<(K, V)> for Object {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(members: I) -> Self {
        let mut object = Self::new();
        object.extend(members);
        object
    }
}

impl<K: Into<String>, V: Into<Value>> Extend<(K, V)> for Object {
    fn extend<I: IntoIterator<Item = (K, V)>>(&mut self, members: I) {
        for (key, value) in members {
            self.insert(key, value);
        }
    }
}

impl From<IndexMap<String, Value>> for Object {
    fn from(members: IndexMap<String, Value>) -> Self {
        Self {
            members: Box::new(members),
        }
    }
}

impl From<Object> for IndexMap<String, Value> {
    fn from(object: Object) -> Self {
        *object.members
    }
}

impl IntoIterator for Object {
    type Item = (String, Value);
    type IntoIter = IntoIter;

    fn into_iter(self) -> IntoIter {
        IntoIter(self.members.into_iter())
    }
}

impl<'a> IntoIterator for &'a Object {
    type Item = (&'a String, &'a Value);
    type IntoIter = Iter<'a>;

    fn into_iter(self) -> Iter<'a> {
        self.iter()
    }
}

impl<'a> IntoIterator for &'a mut Object {
    type Item = (&'a String, &'a mut Value);
    type IntoIter = IterMut<'a>;

    fn into_iter(self) -> IterMut<'a> {
        self.iter_mut()
    }
}

macro_rules! iterator {
    ($(#[$doc:meta])* $name:ident<$a:lifetime> = $inner:ty => $item:ty) => {
        $(#[$doc])*
        #[derive(Debug)]
        pub struct $name<$a>($inner);

        impl<$a> Iterator for $name<$a> {
            type Item = $item;

            fn next(&mut self) -> Option<$item> {
                self.0.next()
            }

            fn size_hint(&self) -> (usize, Option<usize>) {
                self.0.size_hint()
            }
        }

        impl<$a> DoubleEndedIterator for $name<$a> {
            fn next_back(&mut self) -> Option<$item> {
                self.0.next_back()
            }
        }

        impl<$a> ExactSizeIterator for $name<$a> {}

        impl<$a> std::iter::FusedIterator for $name<$a> {}
    };
}

iterator!(
    /// The members of an object, in order ([`Object::iter`]).
    Iter<'a> = indexmap::map::Iter<'a, String, Value> => (&'a String, &'a Value)
);
iterator!(
    /// The members of an object, in order, values to change ([`Object::iter_mut`]).
    IterMut<'a> = indexmap::map::IterMut<'a, String, Value> => (&'a String, &'a mut Value)
);
iterator!(
    /// The member names of an object, in order ([`Object::keys`]).
    Keys<'a> = indexmap::map::Keys<'a, String, Value> => &'a String
);
iterator!(
    /// The member values of an object, in order ([`Object::values`]).
    Values<'a> = indexmap::map::Values<'a, String, Value> => &'a Value
);
iterator!(
    /// The member values of an object, in order, to change ([`Object::values_mut`]).
    ValuesMut<'a> = indexmap::map::ValuesMut<'a, String, Value> => &'a mut Value
);

/// The members of an object by ownership, in order.
#[derive(Debug)]
pub struct IntoIter(indexmap::map::IntoIter<String, Value>);

impl Iterator for IntoIter {
    type Item = (String, Value);

    fn next(&mut self) -> Option<(String, Value)> {
        self.0.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

impl DoubleEndedIterator for IntoIter {
    fn next_back(&mut self) -> Option<(String, Value)> {
        self.0.next_back()
    }
}

impl ExactSizeIterator for IntoIter {}

impl std::iter::FusedIterator for IntoIter {}
