//! The wire shape of a type: what a JSON document of it looks like, as data a walk can read
//! without the type (a schema export, the reader's narrowing of untagged arms, the null-member
//! walk).
//!
//! A [`Descriptor`] holds the wire shape only: the type's Rust path, its kind (a struct, an
//! enum and its tagging, an option, a list, a map, a scalar, ...), its fields and variants in
//! declaration order with their JSON names and the constraints a document's values are held to.
//! What a crate family knows beyond the wire (the format a field arrived in, its era, the
//! markers of its reader) is that family's, linked from a field or a container by `ext`.
//!
//! The descriptors are `'static` data: a derive writes them as constants, and a link to another
//! type's descriptor is a function ([`Link`]), so a type that holds itself is described.
//! Build one with the struct-update syntax from the `EMPTY` constant of its type
//! (`Field { name: "x", ..Field::EMPTY }`), so a field the type gains later breaks no build.

mod leaves;
mod schema;

pub use schema::json_schema;

use std::any::{Any, TypeId};

/// A type that knows its wire shape.
///
/// `'static`, since a descriptor names the type by its [`TypeId`]; a borrowed type is
/// described as its owned form (`Cow<'static, str>`).
pub trait Described: 'static {
    /// The type's wire shape.
    const DESCRIPTOR: &'static Descriptor;
}

/// A link to the descriptor of a type a descriptor names (a field's, an element's): a function,
/// so a type that holds itself can be described by constants.
pub type Link = fn() -> &'static Descriptor;

/// The descriptor of `T`, as a [`Link`] (`descriptor_of::<T>`).
pub fn descriptor_of<T: Described + ?Sized>() -> &'static Descriptor {
    T::DESCRIPTOR
}

/// What a crate family links to a descriptor, a field or a variant beyond its wire shape (an
/// add-on crate's row of per-field facts), to be downcast by the family that put it there.
pub type Ext = &'static (dyn Any + Send + Sync);

/// The wire shape of one type. See the [module](self).
#[derive(Clone, Copy, Debug)]
pub struct Descriptor {
    /// The type's Rust path, as a schema names its definition (`$defs`); for a type of std or
    /// another crate its path without generic arguments (`alloc::vec::Vec`).
    pub name: &'static str,
    /// The type's identity.
    pub type_id: fn() -> TypeId,
    /// The descriptors of the type's generic arguments, in order, for a type of the add-on's
    /// own (two instances of one generic share a `name`, which has none); none for a type
    /// without parameters, and for a std type, whose `type_id` tells its instances apart.
    pub args: &'static [Link],
    /// What a document of the type looks like.
    pub kind: Kind,
    /// The type is read and written through another type (a container's `via`): `kind`,
    /// `special` and `constraints` are that type's, and a walk of the document's own structure
    /// stops here, as the type's JSON is its proxy's alone.
    pub via: bool,
    /// The leaf a walk treats apart (an untyped value, a Molang value, a field of unknown
    /// members), when the type is one.
    pub special: Option<Special>,
    /// What the type's values are held to, beside its kind (a newtype's range).
    pub constraints: Constraints,
    /// What a crate family links to the type beyond its wire shape.
    pub ext: Option<Ext>,
}

/// The type of [`Descriptor::EMPTY`], so that it is the descriptor of no type a caller knows
/// (`EMPTY.is::<()>()` is false).
struct Empty;

impl Descriptor {
    /// An opaque leaf of no name, to build a descriptor from (`..Descriptor::EMPTY`).
    pub const EMPTY: Self = Self {
        name: "",
        type_id: TypeId::of::<Empty>,
        args: &[],
        kind: Kind::Opaque,
        via: false,
        special: None,
        constraints: Constraints::NONE,
        ext: None,
    };

    /// Whether the descriptor is the one of `T`.
    pub fn is<T: Any + ?Sized>(&self) -> bool {
        (self.type_id)() == TypeId::of::<T>()
    }

    /// The fields of a struct; none for any other kind.
    pub const fn fields(&self) -> &'static [Field] {
        match self.kind {
            Kind::Struct(item) => item.fields,
            _ => &[],
        }
    }

    /// The variants of an enum; none for any other kind.
    pub const fn variants(&self) -> &'static [Variant] {
        match self.kind {
            Kind::Enum(item) => item.variants,
            _ => &[],
        }
    }
}

/// What a document of a type looks like.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum Kind {
    /// A struct: an object of its named fields, an array of its tuple fields, or (a
    /// transparent one) its one field.
    Struct(Struct),
    /// An enum, by its tagging.
    Enum(Enum),
    /// A value or its absence (`null` where it has a place).
    Option(Link),
    /// An array of any length.
    List(Link),
    /// An array of distinct elements.
    Set(Link),
    /// An object of keys and values, in order.
    Map {
        /// The keys' type (written as strings).
        key: Link,
        /// The values' type.
        value: Link,
    },
    /// An array of a fixed length.
    Array {
        /// The elements' type.
        element: Link,
        /// The number of elements.
        len: usize,
    },
    /// An array of the tuple's fields, each of its own type.
    Tuple(&'static [Link]),
    /// A pointer (`Box`, `Arc`, `Cow`): the type it points to.
    Pointer(Link),
    /// A JSON scalar.
    Scalar(Scalar),
    /// Any JSON value.
    Value,
    /// A leaf whose JSON form the descriptor does not say (it reads and writes itself).
    Opaque,
}

/// A struct's shape.
#[derive(Clone, Copy, Debug)]
pub struct Struct {
    /// Named, tuple or unit.
    pub form: Form,
    /// The fields in declaration order.
    pub fields: &'static [Field],
    /// The struct is its one field on the wire (a newtype).
    pub transparent: bool,
}

impl Struct {
    /// A named struct without fields (`..Struct::EMPTY`).
    pub const EMPTY: Self = Self {
        form: Form::Named,
        fields: &[],
        transparent: false,
    };
}

/// The form of a struct or of an enum's variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Form {
    /// Named fields: an object.
    Named,
    /// Tuple fields: an array, or the one field of a newtype.
    Tuple,
    /// No fields.
    Unit,
}

/// An enum's shape.
#[derive(Clone, Copy, Debug)]
pub struct Enum {
    /// How a variant is told on the wire.
    pub repr: Repr,
    /// The variants in declaration order.
    pub variants: &'static [Variant],
}

/// How an enum tells its variant on the wire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Repr {
    /// A unit variant as its name, any other as `{"name": payload}`.
    External,
    /// An object whose member `tag` names the variant, beside the variant's members.
    Internal {
        /// The tag's key.
        tag: &'static str,
    },
    /// An object of the members `tag` (the variant's name) and `content` (its payload).
    Adjacent {
        /// The tag's key.
        tag: &'static str,
        /// The payload's key.
        content: &'static str,
    },
    /// The variant's payload alone; a reader tells the variant by its shape.
    Untagged,
}

/// One variant of an enum.
#[derive(Clone, Copy, Debug)]
pub struct Variant {
    /// Its JSON name.
    pub name: &'static str,
    /// Its Rust name.
    pub rust_name: &'static str,
    /// Other names a reader takes for it. No key of the derive gives a variant an alias (a
    /// variant is renamed, not aliased), so a derived variant has none.
    pub aliases: &'static [&'static str],
    /// Named, tuple or unit.
    pub form: Form,
    /// Its fields in declaration order.
    pub fields: &'static [Field],
    /// What a crate family links to the variant beyond its wire shape.
    pub ext: Option<Ext>,
}

impl Variant {
    /// A unit variant of no name (`..Variant::EMPTY`).
    pub const EMPTY: Self = Self {
        name: "",
        rust_name: "",
        aliases: &[],
        form: Form::Unit,
        fields: &[],
        ext: None,
    };
}

/// One field of a struct or a variant.
#[derive(Clone, Copy, Debug)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is one attribute of the field, stated or not"
)]
pub struct Field {
    /// Its JSON name (the member's key); a tuple field's index as text.
    pub name: &'static str,
    /// Its Rust name; a tuple field's index as text.
    pub rust_name: &'static str,
    /// Other keys a reader takes for it.
    pub aliases: &'static [&'static str],
    /// Its members are the struct's own, in its place (`flatten`).
    pub flatten: bool,
    /// The reader does not read it (it takes its default).
    pub skip_read: bool,
    /// The writer does not write it.
    pub skip_write: bool,
    /// What a document without it means.
    pub presence: Presence,
    /// The value a document without it means, as JSON text, when the field states it as a
    /// literal (`default = 55`); none for the type's own default and for any other expression.
    pub default: Option<&'static str>,
    /// It is read and written through another type (`via`): `descriptor` is that type's.
    pub via: bool,
    /// The descriptor of its type on the wire (its `via` type's, when it has one).
    pub descriptor: Link,
    /// What its values are held to.
    pub constraints: Constraints,
    /// What a crate family links to the field beyond its wire shape.
    pub ext: Option<Ext>,
}

impl Field {
    /// A required field of no name, of an opaque type (`..Field::EMPTY`).
    pub const EMPTY: Self = Self {
        name: "",
        rust_name: "",
        aliases: &[],
        flatten: false,
        skip_read: false,
        skip_write: false,
        presence: Presence::Required,
        default: None,
        via: false,
        descriptor: descriptor_of::<Opaque>,
        constraints: Constraints::NONE,
        ext: None,
    };

    /// The descriptor of the field's type on the wire.
    pub fn descriptor(&self) -> &'static Descriptor {
        (self.descriptor)()
    }
}

/// What a document without a field means.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Presence {
    /// The document must have it.
    Required,
    /// Absent, it takes its default.
    Default,
    /// Absent, it is absent (an `Option` that is `None`).
    Optional,
}

/// What a value is held to on the wire, beside its type. Every bound is the JSON number's.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Constraints {
    /// The least value allowed.
    pub min: Option<f64>,
    /// The greatest value allowed.
    pub max: Option<f64>,
    /// A value it must be greater than.
    pub above: Option<f64>,
    /// A value it must be less than.
    pub below: Option<f64>,
    /// The fewest elements (characters, for a string).
    pub min_len: Option<usize>,
    /// The most elements (characters, for a string).
    pub max_len: Option<usize>,
    /// A number its value is a whole multiple of.
    pub multiple_of: Option<f64>,
    /// The value a reader takes where the document's is refused, as JSON text.
    pub fallback: Option<&'static str>,
    /// The names a string may be (an enum's, a closed list).
    pub names: &'static [&'static str],
}

impl Constraints {
    /// No constraint (`..Constraints::NONE`).
    pub const NONE: Self = Self {
        min: None,
        max: None,
        above: None,
        below: None,
        min_len: None,
        max_len: None,
        multiple_of: None,
        fallback: None,
        names: &[],
    };
}

/// A JSON scalar, by the Rust type that holds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Scalar {
    /// `()`, written as `null`.
    Unit,
    /// A bool.
    Bool,
    /// One character, as a string.
    Char,
    /// A string.
    String,
    /// `u8`.
    U8,
    /// `u16`.
    U16,
    /// `u32`.
    U32,
    /// `u64`.
    U64,
    /// `u128`.
    U128,
    /// `usize`.
    Usize,
    /// `i8`.
    I8,
    /// `i16`.
    I16,
    /// `i32`.
    I32,
    /// `i64`.
    I64,
    /// `i128`.
    I128,
    /// `isize`.
    Isize,
    /// `f32`.
    F32,
    /// `f64`.
    F64,
}

/// A leaf a walk treats apart from its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Special {
    /// The untyped JSON value.
    Value,
    /// A Molang value: a number, a bool, a string or the object form.
    Molang,
    /// A Molang source: a string or the object form.
    MolangSource,
    /// A Molang value or an array of them, nested (core's `MolangList`).
    MolangList,
    /// The marker of a struct whose unknown members a document keeps (core's `Extra`): no
    /// member of its own.
    Extra,
    /// A struct's field of the unknown members it was read with (core's `UnknownMembers`):
    /// written inline, after the struct's own members.
    UnknownMembers,
}

/// The stand-in type of [`Field::EMPTY`]'s descriptor: an opaque leaf.
struct Opaque;

impl Described for Opaque {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "bedrock_addon_json::descriptor::Opaque",
        type_id: TypeId::of::<Self>,
        ..Descriptor::EMPTY
    };
}

#[cfg(test)]
mod tests;
