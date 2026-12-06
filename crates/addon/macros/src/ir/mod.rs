//! The one model every derive of the crate builds from its input: the item, its fields and
//! variants, and every key their attributes state, read once by `parse`, held to its rules by
//! `validate` and read by the emitters under `emit`. Each node keeps the errors its attributes
//! gave when they were read, for the validation pass to report in place.

pub(crate) mod attrs;
pub(crate) mod component;
pub(crate) mod ty;

use crate::rename::RenameRule;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Attribute, DeriveInput, Ident, Member, Type, Visibility};

pub(crate) use self::attrs::{
    BoundDecl, ContainerAttrs, DefaultDecl, Entry, FieldAttrs, LimitDecl, Op, Place, VariantAttrs,
};
pub(crate) use self::component::{ComponentAttrs, Role, Row, Version};

/// Which derive builds the model: what it reads, and what the validation holds it to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    /// `#[derive(Json)]`: the JSON shape alone; an add-on key is an error.
    Json,
    /// `#[derive(Schema)]`: the JSON shape and the add-on's keys.
    Schema,
    /// `#[derive(MolangFields)]`: the walk alone, over the JSON shape's keys (as `Json` reads them).
    Molang,
    /// `#[derive(Components)]`: a family's component enum and its `#[component]` rows.
    Components,
}

/// The item a derive is on.
pub(crate) struct Item<'a> {
    pub input: &'a DeriveInput,
    pub attrs: ContainerAttrs,
    pub body: Body<'a>,
}

/// A struct or an enum (a union is refused while the model is built).
pub(crate) enum Body<'a> {
    Struct(Struct<'a>),
    Enum(Enum<'a>),
}

/// A struct's fields, every one (a `skip` one included), in declaration order.
pub(crate) struct Struct<'a> {
    pub syn: &'a syn::Fields,
    pub fields: Vec<Field<'a>>,
}

/// How an enum's JSON names its variants.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Repr {
    /// Unit variants alone: the enum is one of its names.
    Names,
    /// `untagged`: the variant is the arm the value's shape picks.
    Untagged,
    /// `{"name": payload}`, a unit variant its name.
    External,
    /// `tag = ".."`: the variant named by that member, its members beside it.
    Internal(String),
    /// `tag` and `content`: the variant named by one member, its payload in the other.
    Adjacent(String, String),
}

/// An enum's variants, in declaration order, and for a component enum its `#[component]` keys.
pub(crate) struct Enum<'a> {
    pub repr: Repr,
    pub variants: Vec<Variant<'a>>,
    pub components: Option<Box<ComponentAttrs>>,
}

/// One variant.
pub(crate) struct Variant<'a> {
    pub syn: &'a syn::Variant,
    pub ident: &'a Ident,
    pub attrs: VariantAttrs,
    /// The JSON name: its `rename`, else the enum's `rename_all`.
    pub json: String,
    /// Its fields, named by its own `rename_all`; a newtype's one field is inline.
    pub fields: Vec<Field<'a>>,
    /// A component enum's: the variant's role and its rows.
    pub component: Option<component::VariantRows<'a>>,
}

impl Variant<'_> {
    /// Whether it holds a tuple of several values, which no JSON form the derives read has.
    pub(crate) fn is_tuple(&self) -> bool {
        matches!(&self.syn.fields, syn::Fields::Unnamed(unnamed) if unnamed.unnamed.len() != 1)
    }

    /// The fields the derives read and walk: every one but a `skip` one.
    pub(crate) fn read(&self) -> Vec<&Field<'_>> {
        self.fields.iter().filter(|f| !f.attrs.skipped()).collect()
    }
}

/// Where a field's value is, for the emitted code: `self.x` in a struct, `(*__f0)` for a
/// variant's field bound in its arm.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Owner {
    Struct,
    Variant,
}

/// One field.
pub(crate) struct Field<'a> {
    pub syn: &'a syn::Field,
    /// Its place among the fields of its struct or variant.
    pub index: usize,
    /// `self.<member>`.
    pub member: Member,
    /// The Rust name.
    pub rust: String,
    /// The JSON key; empty for an inline field.
    pub json: String,
    /// A transparent newtype's field, a newtype variant's or a flattened one: it shares its
    /// owner's object, so the walks take no step into it.
    pub inline: bool,
    pub ty: &'a Type,
    /// `T` of an `Option<T>` field.
    pub option: Option<&'a Type>,
    pub vis: &'a Visibility,
    pub ident: Option<&'a Ident>,
    pub attrs: FieldAttrs,
    pub owner: Owner,
}

impl Field<'_> {
    /// The place expression of the field's value: `self.x` in a struct, `(*__f0)` for a
    /// variant's bound field.
    pub(crate) fn access(&self) -> TokenStream {
        match self.owner {
            Owner::Struct => {
                let member = &self.member;
                quote!(self.#member)
            }
            Owner::Variant => {
                let binding = binding(self.index);
                quote!((*#binding))
            }
        }
    }

    /// The type a bound compares: `T` of an `Option<T>`, or the field's.
    pub(crate) fn value_ty(&self) -> &Type {
        self.option.unwrap_or(self.ty)
    }

    /// The element type of a `[T; N]` or `Vec<T>` field (below its `Option`): a bound on such a
    /// field is the bound of each element.
    pub(crate) fn element_ty(&self) -> Option<&Type> {
        ty::elements(self.value_ty()).or_else(|| ty::map_values(self.value_ty()))
    }

    /// Whether the field is a map: a bound on it is the bound of each value, at the value's key.
    pub(crate) fn is_map(&self) -> bool {
        ty::map_values(self.value_ty()).is_some()
    }

    pub(crate) fn required(&self) -> bool {
        self.option.is_none() && self.attrs.default.is_none()
    }

    /// Whether the read takes it: not an `UnknownMembers` field (it holds the unknown members).
    pub(crate) fn taken(&self) -> bool {
        !ty::is_named(self.ty, "UnknownMembers")
    }

    /// The bound on the lower side (`min`, `above`) or the upper one (`max`, `below`).
    pub(crate) fn side_bound(&self, low: bool) -> Option<&BoundDecl> {
        self.attrs
            .bounds
            .iter()
            .find(|b| matches!(b.op, Op::Min | Op::Above) == low)
    }
}

/// The binding of a variant's field `index` in its arm.
pub(crate) fn binding(index: usize) -> Ident {
    format_ident!("__f{index}")
}

/// The JSON key of a field or variant named `rust`: `rename`, else `rename_all`.
pub(crate) fn json_name(
    rust: &str,
    rename: Option<&String>,
    rename_all: Option<RenameRule>,
) -> String {
    let rust = rust.strip_prefix("r#").unwrap_or(rust);
    match (rename, rename_all) {
        (Some(rename), _) => rename.clone(),
        (None, Some(rule)) => rule.apply(rust),
        (None, None) => rust.to_owned(),
    }
}

impl<'a> Item<'a> {
    /// The enum, for a component enum's emitters (the model of a `Components` derive is one).
    pub(crate) fn as_enum(&self) -> Option<&Enum<'a>> {
        match &self.body {
            Body::Enum(data) => Some(data),
            Body::Struct(_) => None,
        }
    }
}

/// The attributes named `name` among `attrs`.
pub(crate) fn attributes<'a>(
    attrs: &'a [Attribute],
    name: &'a str,
) -> impl Iterator<Item = &'a Attribute> {
    attrs.iter().filter(move |attr| attr.path().is_ident(name))
}
