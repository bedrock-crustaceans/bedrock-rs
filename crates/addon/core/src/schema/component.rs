//! The second table of `#[derive(Components)]`: per component row, the facts the version
//! chain's `ComponentMeta` does not carry (its typed version, its scalar shorthand, goal-ness
//! and the trigger members of an untyped row).

use bedrock_addon_json::descriptor::{Descriptor, Form, Kind, Repr};

use crate::version::FormatVersion;

/// What a component written as a scalar is read as: `shorthand = scalar` on the row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Shorthand {
    /// A bare number, bool or string stands for the component's one value.
    Scalar,
}

/// One row of a component enum's `SCHEMA_ROWS`, sorted by name like its `TABLE`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ComponentRow {
    /// The component's JSON key.
    pub name: &'static str,
    /// `typed = ".."`: the format version from which the game reads it with its typed struct.
    pub typed: Option<FormatVersion>,
    /// `shorthand = scalar`.
    pub shorthand: Option<Shorthand>,
    /// `goal`: the row is an AI goal.
    pub goal: bool,
    /// `triggers = [..]`: trigger members of a row whose payload is no typed struct.
    pub triggers: &'static [&'static str],
}

/// The row named `name` of `rows` (sorted by name), for the derived `schema_row`.
// hidden: emitted by the schema derives
#[doc(hidden)]
pub fn find_row(rows: &'static [ComponentRow], name: &str) -> Option<&'static ComponentRow> {
    rows.binary_search_by(|row| row.name.cmp(name))
        .ok()
        .map(|index| &rows[index])
}

/// The payloads of a component enum's `shorthand = scalar` rows, for
/// `versioning::read_component`: implemented by `#[derive(Components)]` for every component
/// enum (a `from_only` one has no rows, and so none). A family's shape test reads it through
/// [`misshapen_shorthand_rows`].
pub trait ShorthandRows {
    /// `(key, payload descriptor)` of every typed row with `shorthand = scalar`, in declaration
    /// order.
    const SHORTHAND_PAYLOADS: &'static [(&'static str, &'static Descriptor)] = &[];

    /// The key of the `shorthand = scalar` row whose payload is `payload`.
    fn shorthand_key(payload: &'static Descriptor) -> Option<&'static str> {
        Self::SHORTHAND_PAYLOADS
            .iter()
            .find(|(_, descriptor)| (descriptor.type_id)() == (payload.type_id)())
            .map(|(key, _)| *key)
    }
}

/// How a `shorthand = scalar` row's payload reads a bare scalar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ShorthandShape {
    /// A struct with one named member (`skip` fields aside): the bare scalar is that member's
    /// value, read by the reader as the member (`versioning::read_component`).
    OneField {
        /// The member's JSON key.
        key: &'static str,
    },
    /// An untagged enum: one of its arms reads the scalar itself.
    Untagged,
    /// A `#[schema(transparent)]` newtype: it reads as its one field, the scalar itself.
    Transparent,
}

/// What a bare scalar of a payload of the type `descriptor` describes is read as; `None` for a
/// type no bare scalar stands for (a struct of several members, an enum with a tag).
#[must_use]
pub fn shorthand_shape(descriptor: &'static Descriptor) -> Option<ShorthandShape> {
    if descriptor.via {
        return None;
    }
    if let Kind::Enum(item) = descriptor.kind {
        return (item.repr == Repr::Untagged).then_some(ShorthandShape::Untagged);
    }
    let Kind::Struct(item) = descriptor.kind else {
        return None;
    };
    if item.transparent {
        return Some(ShorthandShape::Transparent);
    }
    if item.form != Form::Named {
        return None;
    }
    let mut read = item.fields.iter().filter(|f| !f.skip_read);
    match (read.next(), read.next()) {
        (Some(field), None) if !field.flatten => Some(ShorthandShape::OneField { key: field.name }),
        _ => None,
    }
}

/// The keys of `C`'s `shorthand = scalar` rows whose payload no bare scalar stands for
/// ([`shorthand_shape`] is `None`): what a family's shape test holds empty.
#[must_use]
pub fn misshapen_shorthand_rows<C: ShorthandRows>() -> Vec<&'static str> {
    C::SHORTHAND_PAYLOADS
        .iter()
        .filter(|(_, descriptor)| shorthand_shape(descriptor).is_none())
        .map(|(key, _)| *key)
        .collect()
}
