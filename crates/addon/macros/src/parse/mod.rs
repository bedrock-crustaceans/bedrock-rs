//! The one parser: a derive's input and every attribute on it, read once into the model of
//! `ir`. The `#[schema(..)]` lists are read by `attr` and a component enum's
//! `#[component(..)]` ones by `component`; what a key's value gave when it was read stays in
//! its node, for `validate` to report.

pub(crate) mod attr;
pub(crate) mod component;

use crate::rename::RenameRule;
use syn::{Data, DeriveInput, Error, Fields, Member, Result};

use crate::ir::{
    Body, ComponentAttrs, ContainerAttrs, Enum, Field, FieldAttrs, Item, Mode, Owner, Place, Repr,
    Role, Struct, Variant, VariantAttrs, component::VariantRows, json_name, ty,
};

/// The attribute whose list holds the keys of a type's JSON shape and the add-on's keys:
/// `#[schema(rename = "a", min = 0)]`.
pub(crate) const ATTRIBUTE: &str = "schema";

/// The model of `input` for the derive `mode`. A target the derive does not apply to (a union,
/// or anything but an enum for `Components`) is the one error returned here; every other one
/// stays in the model for the validation.
pub(crate) fn item(input: &DeriveInput, mode: Mode) -> Result<Item<'_>> {
    let body = match (&input.data, mode) {
        (Data::Union(data), Mode::Components) => {
            return Err(Error::new(
                data.union_token.span,
                "`#[derive(Components)]` applies to a family's component enum, not a union",
            ));
        }
        (Data::Union(data), _) => {
            let message = if mode == Mode::Json {
                "`#[derive(Json)]` applies to a struct or an enum, not a union"
            } else if mode == Mode::Molang {
                "`#[derive(MolangFields)]` applies to a struct or an enum, not a union"
            } else {
                "`#[derive(Schema)]` applies to a struct or a string enum, not a union"
            };
            return Err(Error::new(data.union_token.span, message));
        }
        (Data::Struct(data), Mode::Components) => {
            return Err(Error::new(
                data.struct_token.span,
                "`#[derive(Components)]` applies to a family's component enum, not a struct",
            ));
        }
        (Data::Struct(data), _) => {
            let attrs = ContainerAttrs::read(attr::entries(&input.attrs), Place::Struct);
            let fields = fields(
                &data.fields,
                attrs.rename_all,
                attrs.transparent,
                Owner::Struct,
            );
            let body = Body::Struct(Struct {
                syn: &data.fields,
                fields,
            });
            return Ok(Item { input, attrs, body });
        }
        (Data::Enum(data), _) => data,
    };
    let has_data = body
        .variants
        .iter()
        .any(|variant| !matches!(variant.fields, Fields::Unit));
    let entries = attr::entries(&input.attrs);
    let (place, variant_place) = if !has_data {
        (Place::Enum, Place::Variant)
    } else if attr::is_untagged(&entries) {
        (Place::Untagged, Place::UntaggedVariant)
    } else {
        (Place::Tagged, Place::TaggedVariant)
    };
    let attrs = ContainerAttrs::read(entries, place);
    let repr = match (place, &attrs.tag, &attrs.content) {
        (Place::Enum, ..) => Repr::Names,
        (Place::Untagged, ..) => Repr::Untagged,
        (_, Some(tag), Some((content, _))) => Repr::Adjacent(tag.clone(), content.clone()),
        (_, Some(tag), None) => Repr::Internal(tag.clone()),
        (_, None, _) => Repr::External,
    };
    let components =
        (mode == Mode::Components).then(|| Box::new(ComponentAttrs::read(&input.attrs)));
    let variants = body
        .variants
        .iter()
        .map(|variant| {
            let named = matches!(variant.fields, Fields::Named(_));
            let own = VariantAttrs::read(attr::entries(&variant.attrs), variant_place, named);
            let newtype = matches!(&variant.fields, Fields::Unnamed(u) if u.unnamed.len() == 1);
            Variant {
                syn: variant,
                ident: &variant.ident,
                json: json_name(
                    &variant.ident.to_string(),
                    own.rename.as_ref(),
                    attrs.rename_all,
                ),
                fields: fields(&variant.fields, own.rename_all, newtype, Owner::Variant),
                attrs: own,
                component: components
                    .as_ref()
                    .map(|enum_attrs| rows(variant, enum_attrs)),
            }
        })
        .collect();
    let body = Body::Enum(Enum {
        repr,
        variants,
        components,
    });
    Ok(Item { input, attrs, body })
}

/// A component enum's variant: its role by the enum's keys, and the rows its `#[component]`
/// attributes state (none read in a `from_only` enum, which takes none).
fn rows<'a>(variant: &'a syn::Variant, enum_attrs: &ComponentAttrs) -> VariantRows<'a> {
    let ident = Some(&variant.ident);
    let role = if enum_attrs.custom.as_ref() == ident {
        Role::Custom
    } else if enum_attrs.unknown.as_ref() == ident {
        Role::Unknown
    } else if enum_attrs.dynamic.as_ref() == ident {
        Role::Dynamic
    } else {
        Role::Component
    };
    let attrs: Vec<_> = crate::ir::attributes(&variant.attrs, component::ATTRIBUTE).collect();
    let rows = match role {
        _ if enum_attrs.from_only.is_some() => Ok(Vec::new()),
        Role::Dynamic => component::dynamic_rows(&attrs),
        Role::Component => component::typed_row(&attrs),
        Role::Custom | Role::Unknown => Ok(Vec::new()),
    };
    VariantRows { role, attrs, rows }
}

/// The fields of a struct or a variant, each named by `rename_all` (its own `rename` first),
/// inline where `inline_all` (a transparent newtype, a newtype variant) or flattened.
fn fields(
    fields: &Fields,
    rename_all: Option<RenameRule>,
    inline_all: bool,
    owner: Owner,
) -> Vec<Field<'_>> {
    fields
        .iter()
        .enumerate()
        .map(|(index, field)| {
            let attrs = FieldAttrs::read(attr::entries(&field.attrs));
            let (member, rust) = match &field.ident {
                Some(ident) => (Member::Named(ident.clone()), ident.to_string()),
                None => (Member::Unnamed(index.into()), index.to_string()),
            };
            let inline = inline_all || attrs.flatten;
            let json = if inline {
                String::new()
            } else {
                json_name(&rust, attrs.rename.as_ref(), rename_all)
            };
            Field {
                syn: field,
                index,
                member,
                rust,
                json,
                inline,
                ty: &field.ty,
                option: ty::option_inner(&field.ty),
                vis: &field.vis,
                ident: field.ident.as_ref(),
                attrs,
                owner,
            }
        })
        .collect()
}
