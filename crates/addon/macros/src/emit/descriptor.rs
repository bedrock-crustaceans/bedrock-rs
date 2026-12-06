//! What every derive emits beside its own impls: `impl Described`, the wire shape of the type as
//! one `Descriptor` constant (`bedrock_addon_json::descriptor`). It holds what a document of the
//! type looks like (the kind, the variants and their tagging, each field's JSON name, aliases,
//! flattening, skips, presence and constraints, and a link to its type's descriptor) and none of
//! the add-on's facts, which the `Schema` rows keep.
//!
//! A field the JSON never carries (`skip`) or whose value is written by a function
//! (`write_with`) links to the opaque leaf instead of its type, so the type need not implement
//! `Described`. A container `via` is described as the type it is written through: its kind,
//! special and constraints are that type's, its name and identity its own. A container written
//! by a function is opaque.

use crate::rename::RenameRule;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Expr, ExprLit, ExprUnary, Lit, Type, UnOp};

use super::{Target, core, json, unknown_option, version_option};
use crate::ir::{
    Body, Field, Item, LimitDecl, Op, Repr, Struct, Variant, Version, component::Role, json_name,
};

/// The `impl Described` of the item.
pub(super) fn emit(item: &Item) -> TokenStream {
    let json = json();
    let target = Target::of(item);
    let described = quote!(#json::Described);
    // An opaque type links no field and a proxied one only its proxy: neither bounds its
    // parameters by more than the trait's `'static`, as they need not be wire types (an
    // identifier's kind).
    let header = if let Some(proxy) = &item.attrs.via {
        target.impl_where(
            &described,
            Some(&quote!('static)),
            Some(&quote!(#proxy: #described)),
        )
    } else if item.attrs.write_with.is_some() {
        target.impl_for(&described, Some(&quote!('static)))
    } else {
        target.impl_for(&described, Some(&described))
    };
    let ident = target.ident.to_string();
    let name = quote!(::core::concat!(::core::module_path!(), "::", #ident));
    let shape = shape(item);
    // The arguments of a generic type, where the impl bounds them by `Described`.
    let args = (item.attrs.via.is_none() && item.attrs.write_with.is_none()).then(|| {
        let args = item.input.generics.type_params().map(|param| &param.ident);
        quote!(args: &[#(#json::descriptor::descriptor_of::<#args>),*],)
    });
    quote! {
        #header {
            #[allow(
                clippy::needless_update,
                reason = "a field that states every member leaves the update with nothing to add"
            )]
            const DESCRIPTOR: &'static #json::descriptor::Descriptor =
                &#json::descriptor::Descriptor {
                    name: #name,
                    type_id: ::core::any::TypeId::of::<Self>,
                    #args
                    #shape
                    ..#json::descriptor::Descriptor::EMPTY
                };
        }
    }
}

/// The members of the descriptor that say what the item is: `kind`, and where the type has
/// them `special` and `constraints`.
fn shape(item: &Item) -> TokenStream {
    let json = json();
    if let Some(proxy) = &item.attrs.via {
        let target = quote!(<#proxy as #json::Described>::DESCRIPTOR);
        return quote! {
            via: true,
            kind: #target.kind,
            special: #target.special,
            constraints: #target.constraints,
        };
    }
    if item.attrs.write_with.is_some() {
        return TokenStream::new();
    }
    match &item.body {
        Body::Struct(data) => structure(item, data),
        Body::Enum(data) => {
            let repr = repr(&data.repr);
            let variants = data
                .variants
                .iter()
                .map(|variant| self::variant(item, variant));
            let names = (data.repr == Repr::Names).then(|| {
                let names = data.variants.iter().map(|variant| &variant.json);
                quote!(constraints: #json::descriptor::Constraints {
                    names: &[#(#names),*],
                    ..#json::descriptor::Constraints::NONE
                },)
            });
            quote! {
                kind: #json::descriptor::Kind::Enum(#json::descriptor::Enum {
                    repr: #repr,
                    variants: &[#(#variants),*],
                }),
                #names
            }
        }
    }
}

/// The kind of a struct, and for a transparent one its field's constraints as its own.
fn structure(item: &Item, data: &Struct) -> TokenStream {
    let json = json();
    let form = form(data.syn);
    let rename_all = item.attrs.rename_all;
    let fields = data
        .fields
        .iter()
        .map(|field| self::field(field, rename_all, item.attrs.default.is_some()));
    let transparent = item.attrs.transparent;
    let constraints = transparent
        .then(|| data.fields.first())
        .flatten()
        .filter(|field| !hidden(field))
        .map(|field| {
            let constraints = constraints(field);
            quote!(constraints: #constraints,)
        });
    quote! {
        kind: #json::descriptor::Kind::Struct(#json::descriptor::Struct {
            form: #form,
            fields: &[#(#fields),*],
            transparent: #transparent,
        }),
        #constraints
    }
}

/// `Form` of a struct's or a variant's fields.
fn form(fields: &syn::Fields) -> TokenStream {
    let json = json();
    match fields {
        syn::Fields::Named(_) => quote!(#json::descriptor::Form::Named),
        syn::Fields::Unnamed(_) => quote!(#json::descriptor::Form::Tuple),
        syn::Fields::Unit => quote!(#json::descriptor::Form::Unit),
    }
}

/// An enum's `Repr`. A unit-only enum is externally tagged (a name per variant).
fn repr(repr: &Repr) -> TokenStream {
    let json = json();
    match repr {
        Repr::Names | Repr::External => quote!(#json::descriptor::Repr::External),
        Repr::Untagged => quote!(#json::descriptor::Repr::Untagged),
        Repr::Internal(tag) => quote!(#json::descriptor::Repr::Internal { tag: #tag }),
        Repr::Adjacent(tag, content) => {
            quote!(#json::descriptor::Repr::Adjacent { tag: #tag, content: #content })
        }
    }
}

/// One variant. In a component enum a typed variant is named by its component's key.
fn variant(item: &Item, variant: &Variant) -> TokenStream {
    let json = json();
    let name = match variant.component.as_ref() {
        Some(component) if component.role == Role::Component => component
            .rows
            .as_ref()
            .ok()
            .and_then(|rows| rows.first())
            .map_or_else(|| variant.json.clone(), |row| row.name.value()),
        _ => variant.json.clone(),
    };
    let rust = variant.ident.to_string();
    let form = form(&variant.syn.fields);
    let rename_all = variant.attrs.rename_all;
    let default = item.attrs.default.is_some();
    let fields = variant
        .fields
        .iter()
        .map(|field| self::field(field, rename_all, default));
    let ext = facts(engines(
        variant.attrs.since_engine,
        variant.attrs.until_engine,
    ));
    quote! {
        #json::descriptor::Variant {
            name: #name,
            rust_name: #rust,
            form: #form,
            fields: &[#(#fields),*],
            #ext
            ..#json::descriptor::Variant::EMPTY
        }
    }
}

/// The `ext` of a variant or a field: the `Facts` its keys state beyond its wire shape, none
/// where it states none. `facts` are the members of the literal, the rest `Facts::NONE`.
fn facts(facts: impl IntoIterator<Item = TokenStream>) -> Option<TokenStream> {
    let core = core();
    let facts: Vec<_> = facts.into_iter().collect();
    (!facts.is_empty()).then(|| {
        quote! {
            ext: ::core::option::Option::Some(
                &#core::schema::Facts { #(#facts,)* ..#core::schema::Facts::NONE }
            ),
        }
    })
}

/// The `engines` member of `Facts` for a `since_engine` and an `until_engine`, where either is
/// stated.
fn engines(since: Option<Version>, until: Option<Version>) -> Option<TokenStream> {
    let core = core();
    (since.is_some() || until.is_some()).then(|| {
        let (since, until) = (version_option(since), version_option(until));
        quote!(engines: #core::schema::VersionRange { since: #since, until: #until })
    })
}

/// Whether the descriptor has nothing to say of the field's type: the JSON never carries it,
/// or a function writes it.
fn hidden(field: &Field) -> bool {
    field.attrs.skip || field.attrs.write_with.is_some()
}

/// One field.
fn field(field: &Field, rename_all: Option<RenameRule>, container_default: bool) -> TokenStream {
    let json = json();
    let name = if field.json.is_empty() {
        json_name(&field.rust, field.attrs.rename.as_ref(), rename_all)
    } else {
        field.json.clone()
    };
    let rust = &field.rust;
    let attrs = &field.attrs;
    let aliases = attrs.alias.iter();
    let flatten = attrs.flatten;
    let skip_read = attrs.skipped();
    let skip_write = attrs.unwritten();
    let presence = if skip_read || attrs.default.is_some() {
        quote!(Default)
    } else if attrs.required.is_some() {
        quote!(Required)
    } else if field.option.is_some() {
        quote!(Optional)
    } else if container_default {
        quote!(Default)
    } else {
        quote!(Required)
    };
    let default = attrs
        .default
        .as_ref()
        .and_then(|default| literal_json(default.value.as_ref()?))
        .map(|text| quote!(default: ::core::option::Option::Some(#text),));
    let via = attrs.via.is_some();
    let link = if hidden(field) {
        None
    } else {
        let ty: &Type = attrs.via.as_ref().unwrap_or(field.ty);
        Some(quote!(descriptor: #json::descriptor::descriptor_of::<#ty>,))
    };
    let constraints = constraints(field);
    let ext = facts(field_facts(field));
    quote! {
        #json::descriptor::Field {
            name: #name,
            rust_name: #rust,
            aliases: &[#(#aliases),*],
            flatten: #flatten,
            skip_read: #skip_read,
            skip_write: #skip_write,
            presence: #json::descriptor::Presence::#presence,
            #default
            via: #via,
            #link
            constraints: #constraints,
            #ext
            ..#json::descriptor::Field::EMPTY
        }
    }
}

/// The members of the `Facts` a field's keys state: the add-on's, which the wire shape does not
/// hold.
fn field_facts(field: &Field) -> Vec<TokenStream> {
    let attrs = &field.attrs;
    let mut facts: Vec<TokenStream> = engines(attrs.since_engine, attrs.until_engine)
        .into_iter()
        .collect();
    if attrs.since_format.is_some() {
        let since = version_option(attrs.since_format);
        facts.push(quote!(since_format: #since));
    }
    if attrs.unknown.is_some() {
        let rule = unknown_option(attrs.unknown.as_ref());
        facts.push(quote!(unknown: #rule));
    }
    if attrs.foreign_event.is_some() {
        facts.push(quote!(foreign_event: true));
    }
    if let Some((names, _)) = &attrs.read_by {
        facts.push(quote!(read_by: &[#(#names),*]));
    }
    if let Some((getter, _)) = &attrs.getter {
        facts.push(quote!(getter: ::core::option::Option::Some(#getter)));
    }
    let bounds = attrs.bounds.iter().filter_map(|bound| match &bound.limit {
        LimitDecl::Field(other) => {
            let (key, other) = (bound.op.key(), other.to_string());
            Some(quote!((#key, #other)))
        }
        LimitDecl::Num(_) => None,
    });
    let bounds: Vec<_> = bounds.collect();
    if !bounds.is_empty() {
        facts.push(quote!(field_bounds: &[#(#bounds),*]));
    }
    facts
}

/// The constraints a field's keys state: the bounds that are numbers (one that names a sibling
/// field is the add-on's), `multiple_of`, the lengths and the fallback.
fn constraints(field: &Field) -> TokenStream {
    let json = json();
    let attrs = &field.attrs;
    let mut members = Vec::new();
    for bound in &attrs.bounds {
        let LimitDecl::Num(expr) = &bound.limit else {
            continue;
        };
        let member = match bound.op {
            Op::Min => quote!(min),
            Op::Max => quote!(max),
            Op::Above => quote!(above),
            Op::Below => quote!(below),
        };
        members.push(quote!(#member: ::core::option::Option::Some((#expr) as f64)));
    }
    if let Some((step, _)) = &attrs.multiple_of {
        members.push(quote!(multiple_of: ::core::option::Option::Some(#step)));
    }
    if let Some((len, _)) = &attrs.min_len {
        members.push(quote!(min_len: ::core::option::Option::Some(#len)));
    }
    if let Some((len, _)) = &attrs.max_len {
        members.push(quote!(max_len: ::core::option::Option::Some(#len)));
    }
    if let Some(text) = attrs
        .fallback
        .as_ref()
        .and_then(|(expr, _)| literal_json(expr))
    {
        members.push(quote!(fallback: ::core::option::Option::Some(#text)));
    }
    quote!(#json::descriptor::Constraints { #(#members,)* ..#json::descriptor::Constraints::NONE })
}

/// The JSON text of a fallback written as a literal (a number, a bool or a string, a number
/// possibly negated or in parentheses); any other expression is a value only Rust can compute.
fn literal_json(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Paren(paren) => literal_json(&paren.expr),
        Expr::Group(group) => literal_json(&group.expr),
        Expr::Unary(ExprUnary {
            op: UnOp::Neg(_),
            expr,
            ..
        }) => match &**expr {
            Expr::Lit(lit) => number(&lit.lit).map(|text| format!("-{text}")),
            Expr::Paren(_) | Expr::Group(_) => literal_json(expr).map(|text| format!("-{text}")),
            _ => None,
        },
        Expr::Lit(ExprLit { lit, .. }) => match lit {
            Lit::Bool(flag) => Some(flag.value.to_string()),
            Lit::Str(text) => Some(quote_json(&text.value())),
            lit => number(lit),
        },
        _ => None,
    }
}

/// A number literal as JSON text.
fn number(lit: &Lit) -> Option<String> {
    match lit {
        Lit::Int(int) => Some(int.base10_digits().to_owned()),
        Lit::Float(float) => float
            .base10_parse::<f64>()
            .ok()
            .filter(|value| value.is_finite())
            .map(|value| format!("{value:?}")),
        _ => None,
    }
}

/// `text` as a JSON string, spelled as `bedrock_addon_json::write_escaped` spells it (a macro
/// cannot call it; a test holds the two equal): `"` and `\` escaped, `\n`, `\r`, `\t`, `\b`
/// and `\f` by their letters, every other control character and DEL as `\u00xx`.
fn quote_json(text: &str) -> String {
    use std::fmt::Write;
    let mut out = String::from('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if u32::from(c) < 0x20 || c == '\u{7f}' => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::quote_json;

    /// The fallback text is what the JSON crate's escaper writes, for every ASCII character and
    /// a few beyond it.
    #[test]
    fn a_fallback_string_is_escaped_as_the_writer_escapes_it() {
        let text: String = ('\0'..='\u{7f}').chain(['é', '\u{2028}', '😀']).collect();
        let mut written = Vec::new();
        bedrock_addon_json::write_escaped(&mut written, &text);
        assert_eq!(quote_json(&text).as_bytes(), written);
    }
}
