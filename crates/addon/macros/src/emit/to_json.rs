//! The writer every derive emits: `ToJson` from the model, and beside it
//! `ToJsonMembers` (the members a value writes into its owner's object, for a flattened field)
//! on a named struct and on an internally or externally tagged enum, and `JsonKey` on a string
//! enum (a map keyed by it writes as an object).
//!
//! What each attribute writes:
//!
//! - a struct: its fields in declaration order under their JSON names (`rename`,
//!   `rename_all`), but a `skip` or `skip_write` field, one its `skip_write_if` holds for, an
//!   `omit_empty` one that is empty, an `Extra` marker and an `Option` that is `None` (in a
//!   struct variant too); a flattened field writes its members in its place (`ToJsonMembers`); the
//!   members of an `UnknownMembers` field come after every member of the object (by the
//!   writing's `Unknowns` rule); a transparent struct is its field, a tuple struct an
//!   array (a `None` in it `null`), a unit struct `null`;
//! - an enum: a string enum by its JSON name; an externally tagged one `"name"` or
//!   `{"name": payload}`; an internally tagged one an object with the tag first and the
//!   variant's members (a newtype variant's value's members) beside it; an adjacently tagged
//!   one `{"tag": "name", "content": payload}`; an untagged one its payload;
//! - a named member that is `None` is left out of its object, in a struct, a struct variant
//!   and a flattened variant alike; a `None` that is no named member (an element of a tuple or a
//!   list, a map's value, the root) is `null`; two members of one object that take a name
//!   (through a flattened field) are refused at the key;
//! - a container `via = P`: the value converted with `P: TryFrom<&Self>` (a failed
//!   conversion refused at the value's path) and `P` written, but a struct of one float field,
//!   which writes the float at its declared width; a field's `via` alike for the field;
//! - a container `write_with = path`: `path(self, writer)`; a field's `write_with` alike for
//!   the field's value (an `Option`'s `Some` value);
//! - a component enum: each typed variant's payload through its own `ToJson` (or the enum's
//!   `write_with` function), the custom one as its parameters, the unknown and dynamic ones as
//!   written.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Fields, Ident, Type};

use super::{Target, json};
use crate::ir::{Body, Enum, Field, Item, Mode, Repr, Struct, Variant, component::Role, ty};

/// The writer impls of the validated `item`.
pub(super) fn emit(item: &Item, mode: Mode) -> TokenStream {
    let target = Target::of(item);
    if mode == Mode::Components {
        return item
            .as_enum()
            .map_or_default(|data| components(&target, data));
    }
    if let Some(proxy) = &item.attrs.via {
        return proxied(item, &target, proxy);
    }
    if let Some(path) = &item.attrs.write_with {
        return to_json(
            &target.impl_for(&trait_path(), None),
            &quote!((#path)(self, __w)),
        );
    }
    match &item.body {
        Body::Struct(data) => structure(item, &target, data),
        Body::Enum(data) => enumeration(&target, data),
    }
}

fn trait_path() -> TokenStream {
    let json = json();
    quote!(#json::ToJson)
}

fn members_trait() -> TokenStream {
    let json = json();
    quote!(#json::ToJsonMembers)
}

fn unsupported() -> TokenStream {
    let json = json();
    quote!(#json::Unrepresentable::Unsupported)
}

/// `impl ToJson` with `header` and the body `body` (an expression of the result).
fn to_json(header: &TokenStream, body: &TokenStream) -> TokenStream {
    let json = json();
    quote! {
        #[automatically_derived]
        #header {
            #[allow(unreachable_code, reason = "generated: a refused field ends the write")]
            fn write_to(&self, __w: &mut #json::Writer) -> ::core::result::Result<(), #json::EncodeError> {
                #body
            }
        }
    }
}

/// `impl ToJsonMembers` with `header`, `KEEPS_UNKNOWN = keeps` and the statements `body`.
fn to_json_members(header: &TokenStream, keeps: &TokenStream, body: &TokenStream) -> TokenStream {
    let json = json();
    quote! {
        #[automatically_derived]
        #header {
            const KEEPS_UNKNOWN: bool = #keeps;

            #[allow(unreachable_code, reason = "generated: a refused field ends the write")]
            fn write_members<'__a>(
                &'__a self,
                __w: &mut #json::Writer,
                __m: &mut #json::Members<'__a>,
            ) -> ::core::result::Result<(), #json::EncodeError> {
                #body
                ::core::result::Result::Ok(())
            }
        }
    }
}

/// The type parameters a field flattens: a field of a bare parameter type.
fn flattened_parameters<'a>(fields: impl IntoIterator<Item = &'a Field<'a>>) -> Vec<&'a Ident> {
    fields
        .into_iter()
        .filter(|field| field.attrs.flatten && written(field))
        .filter_map(|field| match field.ty {
            Type::Path(path) if path.qself.is_none() => path.path.get_ident(),
            _ => None,
        })
        .collect()
}

/// The headers of the `ToJson` and `ToJsonMembers` impls: each type parameter `ToJson`, a
/// flattened one `ToJsonMembers` too.
fn headers<'a>(
    target: &Target,
    fields: impl IntoIterator<Item = &'a Field<'a>>,
) -> (TokenStream, TokenStream) {
    let (to_json, members) = (trait_path(), members_trait());
    let flat = flattened_parameters(fields);
    (
        target.impl_flat(&to_json, &to_json, &flat, &members),
        target.impl_flat(&members, &to_json, &flat, &members),
    )
}

/// Whether the writer writes the field at all: not `skip`, not `skip_write`.
fn written(field: &Field) -> bool {
    !field.attrs.unwritten()
}

/// The value of `field` at `place`, at the writer's position: through the field's `via` or its
/// `write_with`, else its own `ToJson`.
fn value(field: &Field, place: &TokenStream) -> TokenStream {
    let unsupported = unsupported();
    if let Some(path) = &field.attrs.write_with {
        quote!((#path)(&#place, __w)?;)
    } else if let Some(proxy) = &field.attrs.via {
        quote! {{
            let __proxy: #proxy = ::core::convert::TryFrom::try_from(&#place)
                .map_err(|_| __w.refuse(#unsupported))?;
            __w.write(&__proxy)?;
        }}
    } else {
        quote!(__w.write(&#place)?;)
    }
}

/// The statements writing `field` as a member of the object `__m` (a `&mut Members`) records.
fn member(field: &Field) -> TokenStream {
    if !written(field) || ty::is_named(field.ty, "Extra") {
        return TokenStream::new();
    }
    let place = field.access();
    let members = members_trait();
    let body = if ty::is_named(field.ty, "UnknownMembers") {
        quote!(__m.unknown(#place.iter());)
    } else if field.attrs.flatten {
        quote!(#members::write_members(&#place, __w, __m)?;)
    } else {
        let key = &field.json;
        match (field.option, &field.attrs.via) {
            // A `None` is no member; `Some` writes its value.
            (Some(_), None) => {
                let value = value(field, &quote!((*__v)));
                quote! {
                    if let ::core::option::Option::Some(__v) = &#place {
                        __m.key(__w, #key)?;
                        #value
                    }
                }
            }
            // The proxy converts the field's `Option` itself.
            (Some(_), Some(_)) => {
                let value = value(field, &place);
                quote! {
                    if ::core::option::Option::is_some(&#place) {
                        __m.key(__w, #key)?;
                        #value
                    }
                }
            }
            _ => {
                let value = value(field, &place);
                quote!(__m.key(__w, #key)?; #value)
            }
        }
    };
    let body = match &field.attrs.skip_write_if {
        Some(path) => quote!(if !(#path)(&#place) { #body }),
        None => body,
    };
    if field.attrs.omit_empty {
        quote!(if !#place.is_empty() { #body })
    } else {
        body
    }
}

/// Whether the object of `fields` must keep the names it writes: it may hold unknown members
/// (an `UnknownMembers` field, or a flattened value whose type may), or it flattens a value,
/// whose members may take a name of the object's own.
fn keeps(fields: &[Field]) -> TokenStream {
    let keeps = fields
        .iter()
        .filter(|field| written(field))
        .any(|field| ty::is_named(field.ty, "UnknownMembers") || field.attrs.flatten);
    quote!(#keeps)
}

/// The JSON names of the owner's own fields: what `Unknowns::NoneNamedKnown` refuses an unknown
/// member to be named like, written or not. A `skip` or `skip_write` field is the owner's
/// still, so its name stays declared; the field that holds the unknown members and the `Extra`
/// marker take no name of their own, and a flattened or newtype field shares its owner's object.
fn declared<'a>(fields: &'a [Field]) -> Vec<&'a str> {
    fields
        .iter()
        .filter(|field| {
            !field.inline
                && !ty::is_named(field.ty, "UnknownMembers")
                && !ty::is_named(field.ty, "Extra")
        })
        .map(|field| field.json.as_str())
        .collect()
}

/// The statements writing an object of `fields`, its unknown members last; `declared`: the
/// names of the owner's own fields, which `Unknowns::NoneNamedKnown` refuses for an unknown
/// member.
fn object(fields: &[Field], declared: &[&str]) -> TokenStream {
    let json = json();
    let keeps = keeps(fields);
    let members = fields.iter().map(member);
    quote! {
        __w.begin_object()?;
        {
            let mut __object = #json::Members::new(#keeps);
            {
                let __m = &mut __object;
                #(#members)*
            }
            __object.finish(__w, &[#(#declared),*])?;
        }
        __w.end_object()?;
    }
}

/// The statements writing `fields` as an array, each a value (a `None` is `null`).
fn array(fields: &[Field]) -> TokenStream {
    let elements = fields
        .iter()
        .filter(|field| written(field))
        .map(|field| value(field, &field.access()));
    quote! {
        __w.begin_array()?;
        #(#elements)*
        __w.end_array()?;
    }
}

/// A container `via = P`: the value converted and `P` written; a struct of one float field
/// writes the float at its declared width (the proxy would widen an `f32`).
fn proxied(item: &Item, target: &Target, proxy: &Type) -> TokenStream {
    if let Body::Struct(data) = &item.body
        && let [field] = data.fields.as_slice()
        && ty::name(field.ty).is_some_and(|name| name == "f32" || name == "f64")
    {
        let place = field.access();
        return to_json(
            &target.impl_for(&trait_path(), None),
            &quote!(__w.write(&#place)),
        );
    }
    let to_json_path = trait_path();
    let ty = target.ty();
    let header = target.impl_where(
        &to_json_path,
        None,
        Some(&quote!(for<'__p> #proxy: ::core::convert::TryFrom<&'__p #ty> + #to_json_path)),
    );
    let unsupported = unsupported();
    to_json(
        &header,
        &quote! {
            let __proxy: #proxy = ::core::convert::TryFrom::try_from(self)
                .map_err(|_| __w.refuse(#unsupported))?;
            __w.write(&__proxy)
        },
    )
}

/// A struct: transparent, unit, tuple or named.
fn structure(item: &Item, target: &Target, data: &Struct) -> TokenStream {
    let (header, members_header) = headers(target, &data.fields);
    if item.attrs.transparent {
        let body = data
            .fields
            .iter()
            .find(|field| written(field))
            .map(|field| value(field, &field.access()));
        return to_json(&header, &quote!(#body ::core::result::Result::Ok(())));
    }
    match data.syn {
        Fields::Unit => to_json(&header, &quote!(__w.null())),
        Fields::Unnamed(_) => {
            let array = array(&data.fields);
            to_json(&header, &quote!(#array ::core::result::Result::Ok(())))
        }
        Fields::Named(_) => {
            let (json, members) = (json(), members_trait());
            let declared = declared(&data.fields);
            let write = to_json(
                &header,
                &quote! {
                    __w.begin_object()?;
                    let mut __object = #json::Members::new(<Self as #members>::KEEPS_UNKNOWN);
                    #members::write_members(self, __w, &mut __object)?;
                    __object.finish(__w, &[#(#declared),*])?;
                    __w.end_object()
                },
            );
            let keeps = keeps(&data.fields);
            let body = data.fields.iter().map(member);
            let members_impl = to_json_members(&members_header, &keeps, &quote!(#(#body)*));
            quote!(#write #members_impl)
        }
    }
}

/// The pattern of `variant` binding each of its fields (`__f0`, ..), by reference.
fn pattern(variant: &Variant) -> TokenStream {
    let ident = variant.ident;
    let bindings = variant
        .fields
        .iter()
        .map(|field| crate::ir::binding(field.index));
    match &variant.syn.fields {
        Fields::Unit => quote!(Self::#ident),
        Fields::Unnamed(_) => quote!(Self::#ident(#(#bindings),*)),
        Fields::Named(_) => {
            let names = variant.fields.iter().map(|field| field.ident);
            quote!(Self::#ident { #(#names: #bindings),* })
        }
    }
}

/// Whether the variant is a newtype: one unnamed field.
fn is_newtype(variant: &Variant) -> bool {
    matches!(&variant.syn.fields, Fields::Unnamed(unnamed) if unnamed.unnamed.len() == 1)
}

/// The statements writing the variant's payload as one value: a newtype's value, a tuple's
/// array, a struct variant's object (none for a unit variant).
fn payload(variant: &Variant) -> TokenStream {
    match &variant.syn.fields {
        Fields::Unit => TokenStream::new(),
        Fields::Unnamed(_) if is_newtype(variant) => {
            let field = &variant.fields[0];
            value(field, &field.access())
        }
        Fields::Unnamed(_) => array(&variant.fields),
        Fields::Named(_) => object(&variant.fields, &declared(&variant.fields)),
    }
}

/// `match self { arms }`, or the match of no arm for an enum without variants.
fn matching(data: &Enum, arms: impl Iterator<Item = TokenStream>) -> TokenStream {
    if data.variants.is_empty() {
        quote!(match *self {})
    } else {
        quote!(match self { #(#arms)* })
    }
}

/// An enum, by its representation.
fn enumeration(target: &Target, data: &Enum) -> TokenStream {
    let (header, members_header) = headers(
        target,
        data.variants.iter().flat_map(|variant| &variant.fields),
    );
    let ok = quote!(::core::result::Result::Ok(()));
    match &data.repr {
        Repr::Names => {
            let names = data.variants.iter().map(|variant| {
                let (pattern, name) = (pattern(variant), &variant.json);
                quote!(#pattern => #name,)
            });
            let names = matching(data, names);
            let json = json();
            let key = target.impl_for(&quote!(#json::JsonKey), None);
            let write = to_json(&header, &quote!(__w.str(#names)));
            quote! {
                #write
                #[automatically_derived]
                #key {
                    fn json_key(&self) -> ::std::borrow::Cow<'_, str> {
                        ::std::borrow::Cow::Borrowed(#names)
                    }
                }
            }
        }
        Repr::External => {
            let arms = data.variants.iter().map(|variant| {
                let (pattern, name) = (pattern(variant), &variant.json);
                if matches!(variant.syn.fields, Fields::Unit) {
                    return quote!(#pattern => __w.str(#name)?,);
                }
                let payload = payload(variant);
                quote!(#pattern => {
                    __w.begin_object()?;
                    __w.key(#name)?;
                    #payload
                    __w.end_object()?;
                })
            });
            let write = matching(data, arms);
            // Flattened: the variant's one member, a unit variant none.
            let member_arms = data.variants.iter().map(|variant| {
                let (pattern, name) = (pattern(variant), &variant.json);
                if matches!(variant.syn.fields, Fields::Unit) {
                    return quote!(#pattern => {},);
                }
                let payload = payload(variant);
                quote!(#pattern => {
                    __m.key(__w, #name)?;
                    #payload
                })
            });
            let members = matching(data, member_arms);
            let write = to_json(&header, &quote!(#write #ok));
            let members = to_json_members(&members_header, &quote!(false), &members);
            quote!(#write #members)
        }
        Repr::Internal(tag) => internal(data, tag, &header, &members_header),
        Repr::Adjacent(tag, content) => {
            let arms = data.variants.iter().map(|variant| {
                let (pattern, payload) = (pattern(variant), payload(variant));
                if matches!(variant.syn.fields, Fields::Unit) {
                    return quote!(#pattern => {},);
                }
                quote!(#pattern => {
                    __w.key(#content)?;
                    #payload
                })
            });
            let names = data.variants.iter().map(|variant| {
                let (ident, name) = (variant.ident, &variant.json);
                quote!(Self::#ident { .. } => #name,)
            });
            let names = matching(data, names);
            let arms = matching(data, arms);
            to_json(
                &header,
                &quote! {
                    __w.begin_object()?;
                    __w.key(#tag)?;
                    __w.str(#names)?;
                    #arms
                    __w.end_object()
                },
            )
        }
        Repr::Untagged => {
            let arms = data.variants.iter().map(|variant| {
                let (pattern, name) = (pattern(variant), &variant.json);
                if matches!(variant.syn.fields, Fields::Unit) {
                    return quote!(#pattern => __w.str(#name)?,);
                }
                let payload = payload(variant);
                quote!(#pattern => { #payload })
            });
            let arms = matching(data, arms);
            to_json(&header, &quote!(#arms #ok))
        }
    }
}

/// An internally tagged enum: `ToJson` as the object of its `ToJsonMembers` (the tag, then the
/// variant's members, a newtype variant's value's), its unknown members last. A variant of
/// several unnamed fields has no members to put beside the tag and is refused at the enum.
fn internal(
    data: &Enum,
    tag: &str,
    header: &TokenStream,
    members_header: &TokenStream,
) -> TokenStream {
    let (json, members) = (json(), members_trait());
    let unsupported = unsupported();
    let tuples: Vec<TokenStream> = data
        .variants
        .iter()
        .filter(|variant| matches!(variant.syn.fields, Fields::Unnamed(_)) && !is_newtype(variant))
        .map(|variant| {
            let ident = variant.ident;
            quote!(Self::#ident(..))
        })
        .collect();
    let refuse = (!tuples.is_empty()).then(|| {
        quote! {
            if let #(#tuples)|* = self {
                return ::core::result::Result::Err(__w.refuse(#unsupported));
            }
        }
    });
    // The names the unknown members may not take: the written variant's own fields.
    let declared_arms: Vec<TokenStream> = data
        .variants
        .iter()
        .filter(|variant| matches!(variant.syn.fields, Fields::Named(_)))
        .map(|variant| {
            let (ident, names) = (variant.ident, declared(&variant.fields));
            quote!(Self::#ident { .. } => &[#(#names),*],)
        })
        .collect();
    let write = to_json(
        header,
        &quote! {
            #refuse
            __w.begin_object()?;
            let mut __object = #json::Members::new(<Self as #members>::KEEPS_UNKNOWN);
            #members::write_members(self, __w, &mut __object)?;
            let __declared: &[&str] = match self {
                #(#declared_arms)*
                #[allow(unreachable_patterns, reason = "generated: every variant may be named")]
                _ => &[],
            };
            __object.finish(__w, __declared)?;
            __w.end_object()
        },
    );
    let mut keeps = vec![quote!(false)];
    let arms: Vec<TokenStream> = data
        .variants
        .iter()
        .map(|variant| {
            let (pattern, name) = (pattern(variant), &variant.json);
            let tagged = quote! {
                __m.key(__w, #tag)?;
                __w.str(#name)?;
            };
            match &variant.syn.fields {
                Fields::Unit => quote!(#pattern => { #tagged }),
                Fields::Named(_) => {
                    keeps.push(self::keeps(&variant.fields));
                    let body = variant.fields.iter().map(member);
                    quote!(#pattern => { #tagged #(#body)* })
                }
                Fields::Unnamed(_) if is_newtype(variant) => {
                    let ty = variant.fields[0].ty;
                    keeps.push(quote!(<#ty as #members>::KEEPS_UNKNOWN));
                    let binding = crate::ir::binding(0);
                    quote!(#pattern => {
                        #tagged
                        #members::write_members(#binding, __w, __m)?;
                    })
                }
                Fields::Unnamed(_) => {
                    quote!(#pattern => {
                        return ::core::result::Result::Err(__w.refuse(#unsupported));
                    })
                }
            }
        })
        .collect();
    let body = matching(data, arms.into_iter());
    let members_impl = to_json_members(members_header, &quote!(#(#keeps)||*), &body);
    quote!(#write #members_impl)
}

/// A component enum: each typed variant's payload through its `ToJson` (or the enum's
/// `write_with` function, its error put below the writer's path), the custom one as its
/// parameters, the unknown and dynamic ones as written.
fn components(target: &Target, data: &Enum) -> TokenStream {
    let write_with = data
        .components
        .as_ref()
        .and_then(|attrs| attrs.write_with.as_ref());
    let arms = data.variants.iter().filter_map(|variant| {
        let role = variant.component.as_ref()?.role;
        let ident = variant.ident;
        let binding = format_ident!("__payload");
        Some(match (role, write_with) {
            (Role::Component, Some(path)) => quote! {
                Self::#ident(#binding) => {
                    let __value = (#path)(#binding).map_err(|__error| __error.below(&__w.value_path()))?;
                    __w.write(&__value)
                }
            },
            (Role::Custom, _) => quote!(Self::#ident(#binding) => __w.write(&#binding.parameters),),
            _ => quote!(Self::#ident(#binding) => __w.write(#binding),),
        })
    });
    let body = matching(data, arms);
    to_json(&target.impl_for(&trait_path(), None), &body)
}
