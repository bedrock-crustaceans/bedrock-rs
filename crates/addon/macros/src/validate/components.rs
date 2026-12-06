//! The rules of a component enum: its keys, each variant's shape and rows, the names of the
//! rows, and the keys that fill the second table and its dispatches.

use std::collections::HashSet;

use syn::spanned::Spanned;
use syn::{Error, Fields, Variant as SynVariant};

use crate::ir::{ComponentAttrs, Item, Role, Row};
use crate::parse::component::names_key;

/// The component enum's errors: every one of the enum and its variants.
pub(super) fn validate(item: &Item, errors: &mut Vec<Error>) {
    let Some(data) = item.as_enum() else {
        return;
    };
    let Some(attrs) = &data.components else {
        return;
    };
    if !item.input.generics.params.is_empty() {
        errors.push(Error::new_spanned(
            &item.input.generics,
            "a component enum has no generic parameters",
        ));
    }
    errors.extend(attrs.errors.iter().cloned());
    match (&attrs.from_only, &attrs.family) {
        (None, None) => errors.push(Error::new(
            item.input.ident.span(),
            "missing `#[component(family = …)]` on the component enum: the family whose \
             `ComponentTable` it fills",
        )),
        (Some(_), Some(family)) => errors.push(Error::new_spanned(
            family,
            "a `from_only` enum has no component table, so no `family`",
        )),
        _ => {}
    }
    for named in [&attrs.custom, &attrs.unknown, &attrs.dynamic]
        .into_iter()
        .flatten()
    {
        if !data.variants.iter().any(|v| *v.ident == *named) {
            errors.push(Error::new(
                named.span(),
                format!("no variant `{named}` in this enum"),
            ));
        }
    }
    let from_only = attrs.from_only.is_some();
    let mut rows: Vec<&Row> = Vec::new();
    let mut dynamic: Vec<&Row> = Vec::new();
    for variant in &data.variants {
        let Some(component) = &variant.component else {
            continue;
        };
        if from_only && let Some(attr) = component.attrs.first() {
            let message = if names_key(attr, "molang") {
                "a `from_only` enum gets no `MolangFields` impl, so no `molang`: implement \
                 `MolangFields` for it by hand"
            } else {
                "a `from_only` enum takes no `#[component]` attribute on its variants"
            };
            errors.push(Error::new_spanned(attr, message));
            continue;
        }
        if let Err(error) = newtype(variant.syn, component.role) {
            errors.push(error);
            continue;
        }
        let read = match (component.role, &component.rows) {
            (_, Err(error)) => Err(error.clone()),
            (Role::Custom | Role::Unknown, Ok(_)) => match component.attrs.first() {
                Some(attr) => Err(Error::new_spanned(
                    attr,
                    format!(
                        "the `{}` variant takes no `#[component]` attribute",
                        component.role.name()
                    ),
                )),
                None => Ok(()),
            },
            (Role::Dynamic, Ok(own)) => {
                dynamic.extend(own);
                Ok(())
            }
            (Role::Component, Ok(own)) if own.is_empty() && !from_only => Err(Error::new(
                variant.ident.span(),
                "missing `#[component(name = \"minecraft:…\", parse = …)]`: every variant other \
                 than the `custom`, `unknown` and `dynamic` ones is a typed component",
            )),
            (Role::Component, Ok(own)) => {
                rows.extend(own);
                Ok(())
            }
        };
        if let Err(error) = read {
            errors.push(error);
        }
    }
    let mut seen = HashSet::new();
    for row in rows.iter().chain(&dynamic) {
        let name = row.name.value();
        if !seen.insert(name.clone()) {
            errors.push(Error::new(
                row.name.span(),
                format!("duplicate component name `{name}`"),
            ));
        }
    }
    table_rules(attrs, &rows, errors);
}

/// The rules of the keys that fill the second table and its dispatches: no such key on a
/// `from_only` enum, one write dispatch, and a goal row's typed version and parse.
fn table_rules(attrs: &ComponentAttrs, rows: &[&Row], errors: &mut Vec<Error>) {
    if attrs.from_only.is_some() {
        let spans = [
            attrs.write_with.as_ref().map(Spanned::span),
            attrs.versioned.as_ref().map(Spanned::span),
            attrs.typed_table.as_ref().map(Spanned::span),
            attrs.triggers,
        ];
        for span in spans.into_iter().flatten() {
            errors.push(Error::new(
                span,
                "a `from_only` enum has no rows: `write_with`, `versioned`, \
                 `typed_table` and `triggers` belong to the family's newest enum",
            ));
        }
    }
    for row in rows {
        let Some(goal) = row.goal else {
            continue;
        };
        if row.typed.is_none() {
            errors.push(Error::new(
                goal,
                "a `goal` row states the goal's typed version: `typed = \"major.minor.patch\"`",
            ));
        }
        if attrs.versioned.is_none() {
            errors.push(Error::new(
                goal,
                "a `goal` row needs the enum's `versioned = path`: the goal parse its \
                 `VERSIONED` entry instantiates",
            ));
        }
    }
}

/// The one unnamed field of `variant`, or the error naming the variant's `role`.
fn newtype(variant: &SynVariant, role: Role) -> syn::Result<()> {
    let ident = &variant.ident;
    match &variant.fields {
        Fields::Unnamed(fields) if fields.unnamed.len() == 1 => Ok(()),
        fields => {
            let message = match role {
                Role::Custom => format!(
                    "the `custom` variant has exactly one unnamed field: `{ident}(CustomComponent)`"
                ),
                Role::Unknown | Role::Dynamic => {
                    format!(
                        "the `{}` variant has exactly one unnamed field: `{ident}(Value)`",
                        role.name()
                    )
                }
                Role::Component => format!(
                    "a component variant has exactly one unnamed field, the component type: \
                     `{ident}({ident})`"
                ),
            };
            Err(match fields {
                Fields::Unit => Error::new(ident.span(), message),
                fields => Error::new_spanned(fields, message),
            })
        }
    }
}
