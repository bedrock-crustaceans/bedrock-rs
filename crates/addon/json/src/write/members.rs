//! What a derived writer needs beside [`ToJson`]: the members a value writes into an object
//! its owner holds open (a flattened field: a struct's members, a tagged enum's tag and its
//! variant's members, a map's entries), and the unknown members an object writes after its
//! own. The derive of `bedrock_addon_macros` emits the impls and the calls; hidden, and not
//! covered by semantic versioning.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashSet};

use indexmap::IndexMap;

use super::{JsonKey, ToJson, Unknowns, Writer};
use crate::{EncodeError, Unrepresentable};

/// A value whose JSON form is members of an object: what a field flattened into its owner's
/// object writes there.
///
/// The impl writes keys and values ([`Members::key`], then one value) into the object the
/// caller opened, and nothing else: no brace, no second value for a key.
pub trait ToJsonMembers {
    /// Whether the object a value of the type writes into must keep the names of the members
    /// it writes: the value may hold unknown members ([`Members::unknown`]), whose rule is
    /// [`Writing::unknown`](super::Writing::unknown), or it flattens other members into the
    /// object, which may take a name another has taken ([`Members::key`] refuses it).
    const KEEPS_UNKNOWN: bool = false;

    /// Writes the members of the value into the open object of `w`, recorded in `object`.
    ///
    /// # Errors
    ///
    /// The error of the first member that has no JSON form, at its path.
    fn write_members<'a>(
        &'a self,
        w: &mut Writer,
        object: &mut Members<'a>,
    ) -> Result<(), EncodeError>;
}

/// The members one object writes: the names written so far (kept when a value written into it
/// may hold unknown members or flattens members into the object) and the unknown members to
/// write after its own.
pub struct Members<'a> {
    keeps: bool,
    written: HashSet<Cow<'a, str>>,
    unknown: Vec<(&'a str, &'a dyn ToJson)>,
}

impl<'a> Members<'a> {
    /// The members of an object just opened; `keeps_unknown`: a value written into it may
    /// hold unknown members or flatten members into it ([`ToJsonMembers::KEEPS_UNKNOWN`]), so
    /// the names it writes are kept.
    pub fn new(keeps_unknown: bool) -> Self {
        Self {
            keeps: keeps_unknown,
            written: HashSet::new(),
            unknown: Vec::new(),
        }
    }

    /// Writes the key of the object's next member; its value follows.
    ///
    /// # Errors
    ///
    /// As [`Writer::key`]; `Unsupported` at the key where the object keeps its names and a
    /// member of that name was written already: the text backend would write the key twice
    /// and the `Value` one only the last value, and a text that repeats a key is no document
    /// the readers of the crate family agree on.
    pub fn key(&mut self, w: &mut Writer, key: &'a str) -> Result<(), EncodeError> {
        self.entry_key(w, Cow::Borrowed(key))
    }

    /// [`Members::key`] for a key a map's entry names.
    ///
    /// # Errors
    ///
    /// As [`Members::key`].
    pub fn entry_key(&mut self, w: &mut Writer, key: Cow<'a, str>) -> Result<(), EncodeError> {
        w.key(&key)?;
        if self.keeps && !self.written.insert(key) {
            return Err(w.refuse(Unrepresentable::Unsupported));
        }
        Ok(())
    }

    /// Keeps the unknown members `members` for [`Members::finish`], after the object's own.
    ///
    /// The object must have been made with `keeps_unknown` set: the names written before this
    /// call are not recorded otherwise, and `finish` could not tell which an unknown member
    /// shadows.
    pub fn unknown<V: ToJson + 'a>(&mut self, members: impl IntoIterator<Item = (&'a str, &'a V)>) {
        debug_assert!(
            self.keeps,
            "unknown members need an object made with `keeps_unknown`"
        );
        self.unknown.extend(
            members
                .into_iter()
                .map(|(key, value)| (key, value as &dyn ToJson)),
        );
    }

    /// Writes the unknown members after the object's own, as the writing's rule says
    /// ([`Unknowns`]): under `KnownWins` each whose name no member of the object took, in
    /// their order; under `NoneNamedKnown` the same, one named like a member written or like
    /// one of `declared` (the names of the owner's own fields, written or not) refused at its
    /// key; under `Refused` each refused at its key. A name two unknown members share is
    /// written once, the first's, under `KnownWins`; under `NoneNamedKnown` the second is
    /// named like a member written (the first), so it is refused at its key, not dropped.
    ///
    /// # Errors
    ///
    /// `Unsupported` at the key of an unknown member the writing refuses; the error of an
    /// unknown member's value.
    pub fn finish(mut self, w: &mut Writer, declared: &[&str]) -> Result<(), EncodeError> {
        for (key, value) in std::mem::take(&mut self.unknown) {
            let taken = self.written.contains(key);
            let refused = match w.writing().unknown {
                Unknowns::KnownWins => false,
                Unknowns::NoneNamedKnown => taken || declared.contains(&key),
                // `Refused`, and a rule this writer does not know: refused.
                _ => true,
            };
            if refused {
                w.key(key)?;
                return Err(w.refuse(Unrepresentable::Unsupported));
            }
            if taken {
                continue;
            }
            w.key(key)?;
            w.write(value)?;
            self.written.insert(Cow::Borrowed(key));
        }
        Ok(())
    }
}

/// `None` writes no member; `Some` its value's.
impl<T: ToJsonMembers> ToJsonMembers for Option<T> {
    const KEEPS_UNKNOWN: bool = T::KEEPS_UNKNOWN;

    fn write_members<'a>(
        &'a self,
        w: &mut Writer,
        object: &mut Members<'a>,
    ) -> Result<(), EncodeError> {
        match self {
            Some(value) => value.write_members(w, object),
            None => Ok(()),
        }
    }
}

impl<T: ToJsonMembers + ?Sized> ToJsonMembers for Box<T> {
    const KEEPS_UNKNOWN: bool = T::KEEPS_UNKNOWN;

    fn write_members<'a>(
        &'a self,
        w: &mut Writer,
        object: &mut Members<'a>,
    ) -> Result<(), EncodeError> {
        (**self).write_members(w, object)
    }
}

/// The entries, each a member, in the map's order; a `None` value is `null` (an entry is no
/// named field).
impl<K: JsonKey, V: ToJson, S> ToJsonMembers for IndexMap<K, V, S> {
    fn write_members<'a>(
        &'a self,
        w: &mut Writer,
        object: &mut Members<'a>,
    ) -> Result<(), EncodeError> {
        entries(w, object, self)
    }
}

impl<K: JsonKey, V: ToJson> ToJsonMembers for BTreeMap<K, V> {
    fn write_members<'a>(
        &'a self,
        w: &mut Writer,
        object: &mut Members<'a>,
    ) -> Result<(), EncodeError> {
        entries(w, object, self)
    }
}

fn entries<'a, K: JsonKey + 'a, V: ToJson + 'a>(
    w: &mut Writer,
    object: &mut Members<'a>,
    entries: impl IntoIterator<Item = (&'a K, &'a V)>,
) -> Result<(), EncodeError> {
    for (key, value) in entries {
        object.entry_key(w, key.json_key())?;
        w.write(value)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Value, WriteStyle, Writing, to_text_with};

    /// An object of one member `a`, a flattened map and unknown members, as a derive writes
    /// one.
    struct Owner {
        a: i32,
        flat: Option<IndexMap<String, i32>>,
        unknown: Vec<(String, Value)>,
    }

    impl ToJsonMembers for Owner {
        const KEEPS_UNKNOWN: bool = true;

        fn write_members<'a>(
            &'a self,
            w: &mut Writer,
            object: &mut Members<'a>,
        ) -> Result<(), EncodeError> {
            object.key(w, "a")?;
            w.write(&self.a)?;
            self.flat.write_members(w, object)?;
            object.unknown(self.unknown.iter().map(|(k, v)| (k.as_str(), v)));
            Ok(())
        }
    }

    impl ToJson for Owner {
        fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
            w.begin_object()?;
            let mut object = Members::new(Self::KEEPS_UNKNOWN);
            self.write_members(w, &mut object)?;
            object.finish(w, &["a", "b"])?;
            w.end_object()
        }
    }

    fn owner(flat: &[(&str, i32)], unknown: &[(&str, i64)]) -> Owner {
        Owner {
            a: 1,
            flat: Some(flat.iter().map(|(k, v)| ((*k).to_owned(), *v)).collect()),
            unknown: unknown
                .iter()
                .map(|(k, v)| ((*k).to_owned(), Value::from(*v)))
                .collect(),
        }
    }

    fn written(owner: &Owner, writing: Writing) -> Result<String, EncodeError> {
        to_text_with(owner, WriteStyle::COMPACT, writing)
    }

    #[test]
    fn unknown_members_follow_the_own_ones_and_a_taken_name_keeps_the_member() {
        let owner = owner(&[("m", 2)], &[("a", 9), ("z", 3), ("m", 9), ("z", 4)]);
        assert_eq!(
            written(&owner, Writing::REAL).unwrap(),
            r#"{"a":1,"m":2,"z":3}"#
        );
    }

    #[test]
    fn none_named_known_refuses_a_declared_name_at_its_key() {
        let owner = owner(&[], &[("z", 3), ("b", 4)]);
        let refused = written(&owner, Writing::REAL.unknown(Unknowns::NoneNamedKnown));
        let Err(EncodeError::NotRepresentable { at, what }) = refused else {
            panic!("written: {refused:?}");
        };
        assert_eq!(
            (at.to_string(), what),
            ("b".to_owned(), Unrepresentable::Unsupported)
        );
    }

    #[test]
    fn refused_refuses_every_unknown_member() {
        let owner = owner(&[], &[("z", 3)]);
        assert!(matches!(
            written(&owner, Writing::REAL.unknown(Unknowns::Refused)),
            Err(EncodeError::NotRepresentable {
                what: Unrepresentable::Unsupported,
                ..
            })
        ));
        assert_eq!(
            written(&owner, Writing::REAL.unknown(Unknowns::NoneNamedKnown)).unwrap(),
            r#"{"a":1,"z":3}"#
        );
    }

    #[test]
    fn an_absent_flattened_value_writes_no_member() {
        let owner = Owner {
            flat: None,
            ..owner(&[], &[])
        };
        assert_eq!(written(&owner, Writing::REAL).unwrap(), r#"{"a":1}"#);
    }
}
