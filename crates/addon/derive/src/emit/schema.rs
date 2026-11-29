//! What `#[derive(Schema)]` emits: for a struct, `impl Schema` (`check`,
//! `trigger_members`), `impl MolangFields`, `impl Default` when no field is required, and a
//! getter per `Option` field with a `fallback`; for a unit-only enum, `ALL`, `NAMES`,
//! `EXPECTED`, `name`, `from_name`, `parse_name`, `Display`, an empty `impl Schema` and an
//! empty Molang walk; for an untagged or tagged enum with data, `impl Schema` and `impl
//! MolangFields` over the active variant. For each, `impl FromJson`, the read (`read`).

use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote, quote_spanned};
use syn::{Expr, Fields, Ident, Lit, Member, Type};

use super::{Target, core, read, typed, version_option};
use crate::ir::{
    Body, BoundDecl, ContainerAttrs, DefaultDecl, Enum, Field, Item, LimitDecl, Op, Repr, Struct,
    Variant, binding, ty,
};
use crate::parse::attr;

/// What `#[derive(Schema)]` emits for the validated `item`.
pub(super) fn emit(item: &Item) -> TokenStream {
    match &item.body {
        Body::Struct(data) => emit_struct(item, data),
        Body::Enum(data) => match data.repr {
            Repr::Names => emit_string_enum(item, data),
            Repr::Untagged => emit_untagged(item, data),
            _ => emit_tagged(item, data),
        },
    }
}

/// Whether a limit is a number literal written with the `f64` suffix (`179.9_f64`): the bound
/// is a double the field's value is widened to, where an unsuffixed one is the field's type.
fn is_f64_limit(bound: Option<&BoundDecl>) -> bool {
    fn suffixed(expr: &Expr) -> bool {
        match expr {
            Expr::Lit(lit) => matches!(&lit.lit, Lit::Float(float) if float.suffix() == "f64"),
            Expr::Unary(unary) => suffixed(&unary.expr),
            _ => false,
        }
    }
    bound.is_some_and(|b| matches!(&b.limit, LimitDecl::Num(expr) if suffixed(expr)))
}

fn emit_struct(item: &Item, data: &Struct) -> TokenStream {
    let container = &item.attrs;
    let fields = data.syn;
    // A tuple struct is an array, each field the element at its place.
    let positional = matches!(fields, Fields::Unnamed(_)) && !container.transparent;
    let infos: Vec<&Field> = data.fields.iter().filter(|f| !f.attrs.skipped()).collect();

    let core = core();
    let ident = &item.input.ident;
    let target = Target::of(item);
    let from_json = if positional {
        read::tuple_read(&target, container, &infos)
    } else {
        read::struct_read(&target, &data.fields, container, &infos)
    };
    let checks = infos.iter().map(|info| field_check(info, &infos)).chain(
        infos
            .iter()
            .filter_map(|info| field_cross_check(info, &infos)),
    );
    let container_rule = container
        .rule
        .as_ref()
        .map(|(rule, _)| quote!((#rule)(self, cx);));
    let molang = struct_molang(container, &infos);
    let mut triggers = trigger_calls(&infos);
    if container.trigger {
        // The struct is a trigger itself: its own path, before its fields'.
        triggers.insert(
            0,
            quote!(out.push(::std::borrow::ToOwned::to_owned(prefix));),
        );
    }

    // The empty object's test names the type: a generic one has no type to name.
    let default = (!infos.iter().any(|info| info.required())).then(|| {
        // A `required` option is told missing by `{}` and by the written default: the
        // reader's rule.
        let required = infos.iter().any(|info| info.attrs.required.is_some());
        // A member the object lacks is read all the same (`reads_absent`): neither `{}`
        // nor the written default need read as the default.
        let reads_absent = infos.iter().any(|info| info.attrs.reads_absent.is_some());
        let test = (!target.is_generic() && !reads_absent).then(|| {
            default_test(
                ident,
                !container.transparent && !positional && !required,
                required,
            )
        });
        let default = default_impl(&target, data);
        quote!(#default #test)
    });
    let getters = getters(&target, &infos);
    let schema_impl = target.schema_impl();
    let molang_impl = molang_block(&target, &molang);

    quote! {
        #[automatically_derived]
        #schema_impl {
            #[allow(unused_variables)]
            fn check(&mut self, cx: &mut #core::schema::SchemaCx<'_>) {
                #(#checks)*
                #container_rule
            }

            #[allow(unused_variables)]
            fn trigger_members(prefix: &str, out: &mut ::std::vec::Vec<::std::string::String>) {
                #(#triggers)*
            }
        }

        #molang_impl

        #default
        #getters
        #from_json
    }
}

/// `impl MolangFields` for the type, its walk `body`.
fn molang_block(target: &Target, body: &TokenStream) -> TokenStream {
    let core = core();
    let header = target.impl_for(
        &quote!(#core::molang::MolangFields),
        Some(&quote!(#core::molang::MolangFields)),
    );
    quote! {
        #[automatically_derived]
        #header {
            #[allow(unused_variables)]
            fn visit_molang(&mut self, visitor: &mut #core::molang::MolangVisitor<'_>) {
                #body
            }
        }
    }
}

/// The Molang walk of a struct: each field in turn. A spec on the struct is the default of the
/// walk below it; a walk of its own replaces the walk over the fields.
fn struct_molang(container: &ContainerAttrs, infos: &[&Field]) -> TokenStream {
    let walks = infos.iter().map(|info| field_molang(info));
    if let Some((walk, _)) = &container.molang_with {
        quote!((#walk)(self, visitor);)
    } else if let Some((spec, _)) = &container.molang {
        quote!(visitor.under(&#spec, |visitor| { #(#walks)* });)
    } else {
        quote!(#(#walks)*)
    }
}

/// What `#[derive(MolangFields)]` emits: the one impl, as `Schema` emits it for the same item.
pub(super) fn molang_only(item: &Item) -> TokenStream {
    let target = Target::of(item);
    let body = match &item.body {
        Body::Struct(data) => {
            let infos: Vec<&Field> = data.fields.iter().filter(|f| !f.attrs.skipped()).collect();
            struct_molang(&item.attrs, &infos)
        }
        Body::Enum(data) if data.repr == Repr::Names => TokenStream::new(),
        Body::Enum(data) => {
            let variants = variant_infos(data);
            // A `via` type is its proxy's JSON: its variants are not told by name.
            let steps = variant_steps(data, &variants).filter(|_| item.attrs.via.is_none());
            molang_arms(&variants, steps.as_deref())
        }
    };
    molang_block(&target, &body)
}

/// `trigger_members`' calls: one per field that is no `foreign_event`, below the field's key
/// (or at the owner's for an inline field).
fn trigger_calls(infos: &[&Field]) -> Vec<TokenStream> {
    let core = core();
    infos
        .iter()
        .filter(|info| info.attrs.foreign_event.is_none())
        .map(|info| {
            let ty = info.ty;
            if info.inline {
                quote!(<#ty as #core::schema::SchemaFields>::trigger_members(prefix, out);)
            } else {
                let json = &info.json;
                quote!(<#ty as #core::schema::SchemaFields>::trigger_members(&#core::schema::member(prefix, #json), out);)
            }
        })
        .collect()
}

/// The value a failed member takes from its own declaration, `None` when it keeps its value
/// (a required field): an `Option` becomes absent (its fallback is what absence stands for and
/// is never written into the data), a plain field takes its `default`.
fn own_reset(info: &Field) -> Option<TokenStream> {
    if info.option.is_some() {
        return Some(quote!(::core::option::Option::None));
    }
    let default = info.attrs.default.as_ref()?;
    Some(default.value.as_ref().map_or_else(
        || quote!(::core::default::Default::default()),
        |expr| typed(expr, info.value_ty()),
    ))
}

/// Whether a bound of the field names another field: its check runs after every field's own.
fn is_cross(info: &Field) -> bool {
    info.attrs
        .bounds
        .iter()
        .any(|b| matches!(b.limit, LimitDecl::Field(_)))
}

/// The limit of a bound as an `Option<T>`, typed by the field: a number, or the sibling's value
/// (what it stands for where it is an absent `Option` with a fallback; no side where it is
/// absent without one).
fn limit_expr(bound: Option<&BoundDecl>, value_ty: &Type, all: &[&Field]) -> TokenStream {
    let Some(bound) = bound else {
        return quote!({ let __limit: ::core::option::Option<#value_ty> = ::core::option::Option::None; __limit });
    };
    let limit = match &bound.limit {
        LimitDecl::Num(expr) => quote!(::core::option::Option::Some(#expr)),
        LimitDecl::Field(other) => match all.iter().find(|f| *other == f.rust) {
            None => quote!(::core::option::Option::None),
            Some(sibling) => {
                let access = &sibling.access();
                match (&sibling.option, &sibling.attrs.fallback) {
                    (None, _) => quote!(::core::option::Option::Some(#access)),
                    (Some(inner), Some((fallback, _))) => {
                        let fallback = typed(fallback, inner);
                        quote!(::core::option::Option::Some(::core::option::Option::unwrap_or(#access, #fallback)))
                    }
                    (Some(_), None) => quote!(#access),
                }
            }
        },
    };
    // The limit typed by the field: a literal of another type is the compiler's error at it.
    let span = bound.span;
    quote_spanned!(span=> { let __limit: ::core::option::Option<#value_ty> = #limit; __limit })
}

/// What the member takes when `side` failed under `DefaultAndTell`: the other member where the
/// side names one, else its own reset; nothing for a required field.
fn side_reset(info: &Field, bound: Option<&BoundDecl>, limit: &TokenStream) -> TokenStream {
    let access = &info.access();
    if bound.is_some_and(|b| matches!(b.limit, LimitDecl::Field(_))) {
        let value = if info.option.is_some() {
            quote!(::core::option::Option::Some(__other))
        } else {
            quote!(__other)
        };
        return quote! {
            if let ::core::option::Option::Some(__other) = #limit {
                #access = #value;
            }
        };
    }
    match own_reset(info) {
        Some(value) => quote!(#access = #value;),
        None => TokenStream::new(),
    }
}

/// A field's bounds and its step: one range, one finding, whichever side the value broke, and
/// the step (`multiple_of`) checked only for a value inside the range; empty where the
/// field states neither.
fn field_bounds(info: &Field, all: &[&Field]) -> TokenStream {
    let range = field_range(info, all);
    let Some(multiple) = field_multiple(info) else {
        return range.map_or_else(TokenStream::new, |range| quote!(let _ = #range;));
    };
    match range {
        Some(range) => quote! {
            if !#range {
                #multiple
            }
        },
        None => multiple,
    }
}

/// A field's step (`multiple_of`): a value that is no multiple of it is one finding,
/// graded and reset as a broken bound is.
fn field_multiple(info: &Field) -> Option<TokenStream> {
    let (step, _) = info.attrs.multiple_of?;
    let core = core();
    let access = &info.access();
    let value = if info.option.is_some() {
        quote!(#access)
    } else {
        quote!(::core::option::Option::Some(#access))
    };
    let reset = own_reset(info);
    let resettable = reset.is_some();
    let apply = reset.map_or_else(
        || quote!(let _ = __verdict;),
        |reset| {
            quote! {
                if __verdict == #core::schema::Verdict::Reset {
                    #access = #reset;
                }
            }
        },
    );
    Some(quote! {
        if let ::core::option::Option::Some(__value) = #value {
            let __value = #core::schema::Number::to_f64(__value);
            if __value % #step != 0.0 {
                let __verdict = cx.multiple(__value, #step, #resettable);
                #apply
            }
        }
    })
}

/// What a broken side does under `DefaultAndTell`: the member takes what `side_reset` says for
/// the side that broke.
fn side_apply(info: &Field, low: Option<&BoundDecl>, high: Option<&BoundDecl>) -> TokenStream {
    let core = core();
    let low_reset = side_reset(info, low, &quote!(__sides.low));
    let high_reset = side_reset(info, high, &quote!(__sides.high));
    if low_reset.is_empty() && high_reset.is_empty() {
        quote!(let _ = (__verdict, __side);)
    } else {
        quote! {
            if __verdict == #core::schema::Verdict::Reset {
                match __side {
                    #core::schema::Side::Low => { #low_reset }
                    #core::schema::Side::High => { #high_reset }
                }
            }
        }
    }
}

/// What a field says its broken bounds are told as (`low_code`, `high_code`, `kept`):
/// the static of the rules, and the call that tells a broken bound `found` (an expression), with
/// `__side` and `__resettable` in scope. No rules: no static, `cx.found`.
fn bound_rules(info: &Field) -> (TokenStream, impl Fn(&TokenStream) -> TokenStream + use<>) {
    let core = core();
    let attrs = &info.attrs;
    let ruled = attrs.low_code.is_some() || attrs.high_code.is_some() || attrs.kept.is_some();
    let maker = |maker: &Option<(Expr, Span)>| {
        maker.as_ref().map_or_else(
            || quote!(::core::option::Option::None),
            |(expr, _)| {
                quote!(::core::option::Option::Some(|| -> #core::diagnostic::Code { #expr }))
            },
        )
    };
    let statics = if ruled {
        let (low, high) = (maker(&attrs.low_code), maker(&attrs.high_code));
        let kept = attrs.kept.is_some();
        quote! {
            static __BOUND: #core::schema::BoundRules = #core::schema::BoundRules {
                low: #low,
                high: #high,
                kept: #kept,
            };
        }
    } else {
        TokenStream::new()
    };
    let call = move |found: &TokenStream| {
        if ruled {
            quote!(cx.found_by(#found, __side, &__BOUND, __resettable))
        } else {
            quote!(cx.found(#found, __resettable))
        }
    };
    (statics, call)
}

/// A field's range, as an expression that is whether the value broke it: one finding,
/// whichever side the value broke; `None` where the field states no bound.
#[allow(
    clippy::too_many_lines,
    reason = "one emission for each shape a bound applies to: a number, a list, a map"
)]
fn field_range(info: &Field, all: &[&Field]) -> Option<TokenStream> {
    if info.attrs.bounds.is_empty() {
        return None;
    }
    let core = core();
    let access = &info.access();
    let elements = info.element_ty();
    let (low, high) = (info.side_bound(true), info.side_bound(false));
    // A limit written as a double (`179.9_f64`) is compared with the value widened to one.
    let precise = is_f64_limit(low) || is_f64_limit(high);
    let double: Type = syn::parse_quote!(f64);
    // The number a bound compares: the value's own, or what a wrapper or a range holds
    // (`Bounded`); a double where the limit is one.
    let held: Type = {
        let holder = elements.unwrap_or_else(|| info.value_ty());
        syn::parse_quote!(<#holder as #core::schema::Bounded>::Number)
    };
    let value_ty = if precise { &double } else { &held };
    let widen = |value: TokenStream| {
        if precise {
            quote!(#core::schema::Number::to_f64(#value))
        } else {
            value
        }
    };
    let number = widen(quote!(__number));
    let exclusive =
        |bound: Option<&BoundDecl>| bound.is_some_and(|b| matches!(b.op, Op::Above | Op::Below));
    let (low_exclusive, high_exclusive) = (exclusive(low), exclusive(high));
    let (low_limit, high_limit) = (
        limit_expr(low, value_ty, all),
        limit_expr(high, value_ty, all),
    );
    let apply = side_apply(info, low, high);
    // A side resets where it names another member or the field has its own reset.
    let resettable = |bound: Option<&BoundDecl>| {
        bound.is_some_and(|b| matches!(b.limit, LimitDecl::Field(_))) || own_reset(info).is_some()
    };
    let (low_resettable, high_resettable) = (resettable(low), resettable(high));
    // What the field says its broken bounds are told as: its codes, and whether the game keeps
    // the value; `cx.found` otherwise.
    let (rules, found_call) = bound_rules(info);
    let value = if info.option.is_some() {
        quote!(#access)
    } else {
        quote!(::core::option::Option::Some(#access))
    };
    if info.is_map() {
        // The bound of each value: every one outside is told, at its key.
        let map = if info.option.is_some() {
            quote!(#access.as_ref())
        } else {
            quote!(::core::option::Option::Some(&#access))
        };
        let found = found_call(&quote!(__found));
        return Some(quote! {{
            #rules
            let __sides = #core::schema::Sides::<#value_ty> {
                low: #low_limit,
                low_exclusive: #low_exclusive,
                high: #high_limit,
                high_exclusive: #high_exclusive,
            };
            let mut __outside = ::std::vec::Vec::new();
            if let ::core::option::Option::Some(__map) = #map {
                for (__key, __value) in __map.iter() {
                    for (__end, __number) in #core::schema::Bounded::numbers(__value) {
                        let __number = #number;
                        if let ::core::option::Option::Some(__side) = __sides.broken(__number) {
                            __outside.push((
                                ::std::string::ToString::to_string(__key),
                                __side,
                                __sides.found(__end, __number),
                            ));
                            break;
                        }
                    }
                }
            }
            let __broken = !__outside.is_empty();
            for (__key, __side, __found) in __outside {
                let __resettable = match __side {
                    #core::schema::Side::Low => #low_resettable,
                    #core::schema::Side::High => #high_resettable,
                };
                cx.enter(&__key);
                let __verdict = #found;
                cx.leave();
                #apply
            }
            __broken
        }});
    }
    if elements.is_some() {
        // The bound of each element: the first one outside is the one finding, at its index.
        let list = if info.option.is_some() {
            quote!(#access.as_ref())
        } else {
            quote!(::core::option::Option::Some(&#access))
        };
        let found = found_call(&quote!(__found.clone()));
        return Some(quote! {{
            #rules
            let __sides = #core::schema::Sides::<#value_ty> {
                low: #low_limit,
                low_exclusive: #low_exclusive,
                high: #high_limit,
                high_exclusive: #high_exclusive,
            };
            let __first = #list.and_then(|__list| {
                __list.iter().enumerate().find_map(|(__index, __value)| {
                    #core::schema::Bounded::numbers(__value).into_iter().find_map(|(__end, __number)| {
                        let __number = #number;
                        __sides.broken(__number).map(|__side| (__index, __side, __sides.found(__end, __number)))
                    })
                })
            });
            if let ::core::option::Option::Some((__index, __side, __found)) = __first.as_ref() {
                let __side = *__side;
                let __resettable = match __side {
                    #core::schema::Side::Low => #low_resettable,
                    #core::schema::Side::High => #high_resettable,
                };
                cx.enter_index(*__index);
                let __verdict = #found;
                cx.leave();
                #apply
            }
            __first.is_some()
        }});
    }
    let found = found_call(&quote!(__sides.found(__end, __number)));
    Some(quote! {{
        #rules
        let __sides = #core::schema::Sides::<#value_ty> {
            low: #low_limit,
            low_exclusive: #low_exclusive,
            high: #high_limit,
            high_exclusive: #high_exclusive,
        };
        let mut __broken = false;
        if let ::core::option::Option::Some(__value) = #value {
            for (__end, __number) in #core::schema::Bounded::numbers(&__value) {
                let __number = #number;
                if let ::core::option::Option::Some(__side) = __sides.broken(__number) {
                    __broken = true;
                    let __resettable = match __side {
                        #core::schema::Side::Low => #low_resettable,
                        #core::schema::Side::High => #high_resettable,
                    };
                    let __verdict = #found;
                    #apply
                    break;
                }
            }
        }
        __broken
    }})
}

/// The index of a tuple struct's field, which its path steps by in place of a key.
fn place(info: &Field) -> Option<usize> {
    match &info.member {
        Member::Unnamed(index) if !info.inline => Some(index.index as usize),
        _ => None,
    }
}

/// `body` at the field's path: inside `enter`/`leave` (a tuple struct's field at its index),
/// or at the owner's for an inline field.
fn at_field(info: &Field, body: TokenStream) -> TokenStream {
    if info.inline {
        return body;
    }
    let enter = place(info).map_or_else(
        || {
            let json = &info.json;
            quote!(cx.enter(#json);)
        },
        |index| quote!(cx.enter_index(#index);),
    );
    quote! {
        #enter
        #body
        cx.leave();
    }
}

/// A field's length bounds (`min_len`, `max_len`), as an expression that is
/// whether the field broke them: one finding, whichever side it broke, graded as a broken bound
/// is; `None` where the field states none.
fn field_len(info: &Field) -> Option<TokenStream> {
    let min = info.attrs.min_len.map(|(count, _)| count);
    let max = info.attrs.max_len.map(|(count, _)| count);
    if min.is_none() && max.is_none() {
        return None;
    }
    let access = &info.access();
    let reset = own_reset(info);
    let resettable = reset.is_some();
    let apply = reset.map_or_else(
        || quote!(let _ = __verdict;),
        |reset| {
            quote! {
                if __verdict == ::bedrock_addon_core::schema::Verdict::Reset {
                    #access = #reset;
                }
            }
        },
    );
    let min = min.map_or_else(
        || quote!(::core::option::Option::<usize>::None),
        |count| quote!(::core::option::Option::Some(#count)),
    );
    let max = max.map_or_else(
        || quote!(::core::option::Option::<usize>::None),
        |count| quote!(::core::option::Option::Some(#count)),
    );
    let len = if info.option.is_some() {
        quote!(#access.as_ref().map(|__list| __list.len()))
    } else {
        quote!(::core::option::Option::Some(#access.len()))
    };
    Some(quote! {
        if let ::core::option::Option::Some(__len) = #len {
            let (__min, __max) = (#min, #max);
            if __min.is_some_and(|__min| __len < __min) || __max.is_some_and(|__max| __len > __max) {
                let __verdict = cx.length(__len, __min, __max, #resettable);
                #apply
            }
        }
    })
}

/// A field's own part of `check`: `since_engine` and `until_engine` (the member the pack's
/// engine has not got, or no longer has),
/// its bounds (unless one names another field), its length bounds, then the walk into it, or
/// the field's `check_with`.
fn field_check(info: &Field, all: &[&Field]) -> TokenStream {
    let core = core();
    let access = &info.access();
    let bounds = if is_cross(info) {
        TokenStream::new()
    } else {
        field_bounds(info, all)
    };
    let len = field_len(info);
    let since_engine = info.attrs.since_engine.map(|_| {
        let since = version_option(info.attrs.since_engine);
        let present = if info.option.is_some() {
            quote!(#access.is_some())
        } else {
            quote!(true)
        };
        quote! {
            if let ::core::option::Option::Some(__since) = #since {
                cx.since_engine(__since, #present);
            }
        }
    });
    let until_engine = info.attrs.until_engine.map(|_| {
        let until = version_option(info.attrs.until_engine);
        let present = if info.option.is_some() {
            quote!(#access.is_some())
        } else {
            quote!(true)
        };
        quote! {
            if let ::core::option::Option::Some(__until) = #until {
                cx.until_engine(__until, #present);
            }
        }
    });
    let walk = match &info.attrs.check_with {
        Some((with, _)) if info.option.is_some() => quote! {
            if let ::core::option::Option::Some(__value) = &mut #access {
                (#with)(__value, cx);
            }
        },
        Some((with, _)) => quote!((#with)(&mut #access, cx);),
        None => quote!(#core::schema::SchemaFields::check_fields(&mut #access, cx);),
    };
    at_field(info, quote!(#since_engine #until_engine #bounds #len #walk))
}

/// A field's cross-field bounds, which run after every field's own check, so they compare with
/// the other member as that check left it.
fn field_cross_check(info: &Field, all: &[&Field]) -> Option<TokenStream> {
    is_cross(info).then(|| at_field(info, field_bounds(info, all)))
}

/// A field's part of the Molang walk: under the spec the first era the walk's format is in
/// states (`era(.., molang = SPEC)`), else under the field's own.
fn field_molang(info: &Field) -> TokenStream {
    let core = core();
    let own = info.attrs.molang.as_ref().map(|(spec, _)| spec);
    let base = field_molang_under(info, own);
    let eras = &info.attrs.eras;
    if eras.iter().all(|era| era.molang.is_none()) {
        return base;
    }
    let arms = eras.iter().map(|era| {
        let walk = field_molang_under(info, era.molang.as_ref().or(own));
        let expr = &era.era;
        quote!(if #core::schema::VersionRange::holds(#expr, visitor.format()) { #walk } else)
    });
    quote!(#(#arms)* { #base })
}

/// A field's part of the Molang walk under `spec`, the field's own when `None`.
fn field_molang_under(info: &Field, spec: Option<&syn::Expr>) -> TokenStream {
    let core = core();
    let access = &info.access();
    // The step into the field: its key, or a tuple struct's index.
    let json = place(info).map_or_else(
        || {
            let json = &info.json;
            quote!(#core::molang::Step::Key(#json))
        },
        |index| quote!(#core::molang::Step::Index(#index)),
    );
    if let Some((walk, _)) = &info.attrs.molang_with {
        return if info.inline {
            quote!((#walk)(&mut #access, visitor);)
        } else {
            quote! {
                visitor.enter(#json);
                (#walk)(&mut #access, visitor);
                visitor.leave();
            }
        };
    }
    if ty::is_molang_slot(info.ty) {
        return match (info.inline, spec) {
            (false, Some(spec)) => quote!(visitor.field(#json, &#spec, &mut #access);),
            (false, None) => quote!(visitor.field_default(#json, &mut #access);),
            (true, Some(spec)) => {
                quote!(#core::molang::MolangSlot::visit_slot(&mut #access, &#spec, visitor);)
            }
            (true, None) => quote! {
                let __spec = *visitor.default_spec();
                #core::molang::MolangSlot::visit_slot(&mut #access, &__spec, visitor);
            },
        };
    }
    // A spec on a nested walk is that walk's default.
    match (info.inline, spec) {
        (true, None) => quote!(#core::molang::MolangFields::visit_molang(&mut #access, visitor);),
        (false, None) => quote!(visitor.nested(#json, &mut #access);),
        (true, Some(spec)) => quote! {
            visitor.under(&#spec, |visitor| {
                #core::molang::MolangFields::visit_molang(&mut #access, visitor);
            });
        },
        (false, Some(spec)) => quote!(visitor.nested_under(#json, &#spec, &mut #access);),
    }
}

/// The test beside the emitted `Default`: it is the value `{}` reads (unless the struct is a
/// transparent newtype, which no object spells) and it reads back unchanged from what the
/// writer makes of it; for a struct with a required option, that neither reads. A module of its own per struct, so that the test's path names the type.
fn default_test(ident: &Ident, empty_object: bool, required: bool) -> TokenStream {
    let core = core();
    let check = if required {
        quote!(#core::schema::default_refused::<super::#ident>())
    } else {
        quote!(#core::schema::default_round_trip::<super::#ident>(#empty_object))
    };
    let module = format_ident!("__schema_{}", ident);
    quote! {
        #[cfg(test)]
        #[doc(hidden)]
        #[allow(non_snake_case, reason = "the module is named after the type it tests")]
        mod #module {
            #[test]
            fn default_is_the_empty_object_and_round_trips() {
                if let ::core::result::Result::Err(fault) = #check {
                    ::core::panic!("{}: {fault:?}", ::core::any::type_name::<super::#ident>());
                }
            }
        }
    }
}

/// `impl Default`: an `Option` field `None`, a plain field its `default`, a `skip`
/// field its type's `Default`.
fn default_impl(target: &Target, data: &Struct) -> TokenStream {
    let inits = data.fields.iter().map(|field| {
        let value = match (&field.attrs.default, field.option) {
            _ if field.attrs.skipped() => quote!(::core::default::Default::default()),
            (_, Some(_)) => quote!(::core::option::Option::None),
            (
                Some(DefaultDecl {
                    value: Some(expr), ..
                }),
                None,
            ) => typed(expr, field.ty),
            _ => quote!(::core::default::Default::default()),
        };
        match &field.member {
            member @ Member::Named(_) => quote!(#member: #value),
            Member::Unnamed(_) => value,
        }
    });
    let body = match data.syn {
        Fields::Named(_) => quote!(Self { #(#inits),* }),
        Fields::Unnamed(_) => quote!(Self(#(#inits),*)),
        Fields::Unit => quote!(Self),
    };
    let header = target.impl_for(
        &quote!(::core::default::Default),
        Some(&quote!(::core::default::Default)),
    );
    quote! {
        #[automatically_derived]
        #header {
            fn default() -> Self {
                #body
            }
        }
    }
}

/// A getter per named `Option` field with a `fallback`.
fn getters(target: &Target, infos: &[&Field]) -> TokenStream {
    let getters: Vec<TokenStream> = infos
        .iter()
        .filter_map(|info| {
            let (fallback, _) = info.attrs.fallback.as_ref()?;
            let name = info.ident?;
            let inner = info.option?;
            let vis = info.vis;
            // A named fallback is often a private const of the family, which the doc of a
            // public getter cannot name: it says what the const is instead.
            let doc = if matches!(fallback, syn::Expr::Path(_)) {
                format!("`{name}`, or the family's default where the document has none.")
            } else {
                format!(
                    "`{name}`, or `{}` where the document has none.",
                    attr::text(fallback)
                )
            };
            let core = core();
            let (answer, some, none) = match fallback {
                // A text: the member's own, lent.
                syn::Expr::Lit(syn::ExprLit {
                    lit: Lit::Str(_), ..
                }) => (
                    quote!(&str),
                    quote!(::core::convert::AsRef::<str>::as_ref(value)),
                    quote!(#fallback),
                ),
                // A pair of ends: the ends the member resolves to.
                syn::Expr::Tuple(pair) if pair.elems.len() == 2 => {
                    let (low, high) = (&pair.elems[0], &pair.elems[1]);
                    let end = quote!(<#inner as #core::shared::Resolve>::End);
                    (
                        quote!((#end, #end)),
                        quote!(#core::shared::Resolve::resolve_ends(value, #low, #high)),
                        quote!((#low, #high)),
                    )
                }
                _ => (
                    quote!(#inner),
                    quote!(::core::clone::Clone::clone(value)),
                    typed(fallback, inner),
                ),
            };
            Some(quote! {
                #[doc = #doc]
                #[must_use]
                #[allow(clippy::clone_on_copy)]
                #vis fn #name(&self) -> #answer {
                    match &self.#name {
                        ::core::option::Option::Some(value) => #some,
                        ::core::option::Option::None => #none,
                    }
                }
            })
        })
        .collect();
    if getters.is_empty() {
        return TokenStream::new();
    }
    let header = target.inherent();
    quote! {
        #[automatically_derived]
        #header {
            #(#getters)*
        }
    }
}

fn emit_string_enum(item: &Item, data: &Enum) -> TokenStream {
    let container = &item.attrs;
    let variants: Vec<(&Ident, String)> = data
        .variants
        .iter()
        .map(|variant| (variant.ident, variant.json.clone()))
        .collect();
    let core = core();
    let ident = &item.input.ident;
    // An enum in the game's order states its own `ALL`.
    let all = (!container.order_game).then(|| {
        let all = variants.iter().map(|(v, _)| quote!(Self::#v));
        quote! {
            /// Every value, in declaration order.
            pub const ALL: &'static [Self] = &[#(#all),*];
        }
    });
    let all_check = container
        .order_game
        .then(|| game_order_check(ident, &variants));
    let names: Vec<&String> = variants.iter().map(|(_, n)| n).collect();
    let expected = format!(
        "one of: {}",
        names
            .iter()
            .map(|n| n.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    );
    let name_arms = variants.iter().map(|(v, n)| quote!(Self::#v => #n,));
    let from_arms = variants
        .iter()
        .map(|(v, n)| quote!(#n => ::core::option::Option::Some(Self::#v),));
    let from_json = read::unit_enum_read(ident, container.string_only);
    let molang = molang_block(&Target::of(item), &TokenStream::new());
    quote! {
        #from_json

        #[automatically_derived]
        impl #ident {
            #all
            /// The JSON names, in declaration order (an enum in the game's order states its
            /// own `ALL` in that order; `NAMES` and `EXPECTED` keep the declaration's).
            pub const NAMES: &'static [&'static str] = &[#(#names),*];
            /// What the enum takes, in words: the error of a name it does not know.
            pub const EXPECTED: &'static str = #expected;

            /// The JSON name.
            pub const fn name(&self) -> &'static str {
                match self {
                    #(#name_arms)*
                }
            }

            /// The value spelt `name`.
            pub fn from_name(name: &str) -> ::core::option::Option<Self> {
                match name { #(#from_arms)* _ => ::core::option::Option::None }
            }

            /// The value spelt `name`, or the error naming what the enum takes.
            pub fn parse_name(name: &str) -> ::core::result::Result<Self, #core::schema::UnknownName> {
                Self::from_name(name).ok_or_else(|| #core::schema::UnknownName {
                    expected: Self::EXPECTED,
                    found: ::std::borrow::ToOwned::to_owned(name),
                })
            }
        }

        #all_check

        #[automatically_derived]
        impl ::core::fmt::Display for #ident {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.write_str(self.name())
            }
        }

        #[automatically_derived]
        impl #core::schema::Schema for #ident {

            fn check(&mut self, _: &mut #core::schema::SchemaCx<'_>) {}

            fn trigger_members(_: &str, _: &mut ::std::vec::Vec<::std::string::String>) {}
        }

        #molang
    }
}

/// The compile-time check of an enum's own `ALL` (`order = "game"`): a list of `Self`
/// naming every variant once.
fn game_order_check(ident: &Ident, variants: &[(&Ident, String)]) -> TokenStream {
    let count = variants.len();
    let indices = variants
        .iter()
        .enumerate()
        .map(|(index, (v, _))| quote!(#ident::#v => #index,));
    quote! {
        #[automatically_derived]
        const _: () = {
            let all: &[#ident] = &#ident::ALL;
            let mut seen = [false; #count];
            let mut at = 0;
            while at < all.len() {
                let index = match &all[at] {
                    #(#indices)*
                };
                assert!(
                    !seen[index],
                    "`order = \"game\"`: the enum's `ALL` names a variant twice"
                );
                seen[index] = true;
                at += 1;
            }
            assert!(
                all.len() == #count,
                "`order = \"game\"`: the enum's `ALL` leaves out a variant"
            );
        };
    }
}

/// One variant of an enum with data, for its walks and its read: its arm's pattern and the
/// fields bound in it.
pub(super) struct VariantInfo<'v> {
    pub variant: &'v Variant<'v>,
    /// `Self::V { a: __f0, .. }`, `Self::V(__f0)` or `Self::V`.
    pub pattern: TokenStream,
    /// Its fields but the `skip` ones.
    pub fields: Vec<&'v Field<'v>>,
}

/// The variants the walks and the read take (the validation refuses a tuple of several).
fn variant_infos<'v>(data: &'v Enum<'v>) -> Vec<VariantInfo<'v>> {
    data.variants
        .iter()
        .filter(|variant| !variant.is_tuple())
        .map(|variant| {
            let v = variant.ident;
            let fields = variant.read();
            let pattern = match &variant.syn.fields {
                Fields::Unit => quote!(Self::#v),
                Fields::Unnamed(_) if fields.is_empty() => quote!(Self::#v(..)),
                Fields::Unnamed(_) => quote!(Self::#v(__f0)),
                Fields::Named(_) => {
                    let binds = fields.iter().filter_map(|info| {
                        let (name, binding) = (info.ident?, binding(info.index));
                        Some(quote!(#name: #binding))
                    });
                    quote!(Self::#v { #(#binds,)* .. })
                }
            };
            VariantInfo {
                variant,
                pattern,
                fields,
            }
        })
        .collect()
}

/// An untagged enum with data: `impl Schema` (`check` and the Molang
/// walk of the active variant's fields at the owner's path, every variant's trigger members).
/// A newtype variant's value is the enum's (no step); a struct variant's members are the
/// object's. No `Default`: no variant is the default one.
fn emit_untagged(item: &Item, data: &Enum) -> TokenStream {
    let variants = variant_infos(data);
    let target = Target::of(item);
    let impls = untagged_impls(&target, &variants, None);
    let from_json = read::untagged_read(&target, item.attrs.invalid.as_ref(), &variants);
    quote!(#impls #from_json)
}

/// A tagged enum with data: internally (`tag = ".."`, the variant named by that member, its
/// members beside it) or externally (`{"name": payload}`, a unit variant its name). `impl
/// Schema` and `impl MolangFields` as an untagged enum's (an externally tagged variant's
/// fields one key down), and its read.
fn emit_tagged(item: &Item, data: &Enum) -> TokenStream {
    let container = &item.attrs;
    let variants = variant_infos(data);
    let tag = match &data.repr {
        Repr::Internal(tag) | Repr::Adjacent(tag, _) => Some(tag.as_str()),
        _ => None,
    };
    let steps = variant_steps(data, &variants);
    let target = Target::of(item);
    let impls = untagged_impls(&target, &variants, steps.as_deref());
    let from_json = match tag {
        Some(tag) => read::tagged_read(
            &target,
            tag,
            container.invalid.as_ref(),
            container.tag_with.as_ref(),
            container.after_read.as_ref(),
            &variants,
        ),
        None => read::external_read(
            &target,
            container.invalid.as_ref(),
            container.tag_with.as_ref(),
            container.after_read.as_ref(),
            &variants,
        ),
    };
    quote!(#impls #from_json)
}

/// The key each variant's fields are one step down under, for an externally tagged enum; none for
/// any other (an internally or adjacently tagged variant's members are the object's own, an
/// untagged one's the value).
fn variant_steps(data: &Enum, variants: &[VariantInfo]) -> Option<Vec<String>> {
    matches!(data.repr, Repr::External)
        .then(|| variants.iter().map(|v| v.variant.json.clone()).collect())
}

/// The Molang walk of an enum over its read `variants`: the active one's fields; with `steps`,
/// one key down, under the variant's name.
fn molang_arms(variants: &[VariantInfo], steps: Option<&[String]>) -> TokenStream {
    let core = core();
    let arms = variants.iter().enumerate().map(|(index, variant)| {
        let pattern = &variant.pattern;
        let molang = variant.fields.iter().map(|info| field_molang(info));
        if let Some(name) = steps.and_then(|steps| steps.get(index)) {
            quote! {
                #pattern => {
                    visitor.enter(#core::molang::Step::Key(#name));
                    #(#molang)*
                    visitor.leave();
                }
            }
        } else {
            quote!(#pattern => { #(#molang)* })
        }
    });
    quote! {
        match self {
            #(#arms)*
        }
    }
}

/// The impls of an untagged enum over its read `variants`; with `steps`, each variant's
/// fields one key down, under its name (an externally tagged enum).
fn untagged_impls(
    target: &Target,
    variants: &[VariantInfo],
    steps: Option<&[String]>,
) -> TokenStream {
    let core = core();
    let step = |index: usize| steps.and_then(|steps| steps.get(index));
    let check_arms = variants.iter().enumerate().map(|(index, variant)| {
        let pattern = &variant.pattern;
        let checks = variant
            .fields
            .iter()
            .map(|info| field_check(info, &variant.fields))
            .chain(
                variant
                    .fields
                    .iter()
                    .filter_map(|info| field_cross_check(info, &variant.fields)),
            );
        if let Some(name) = step(index) {
            quote!(#pattern => { cx.enter(#name); #(#checks)* cx.leave(); })
        } else {
            quote!(#pattern => { #(#checks)* })
        }
    });
    let triggers: Vec<TokenStream> = variants
        .iter()
        .enumerate()
        .map(|(index, variant)| {
            let calls = trigger_calls(&variant.fields);
            if let Some(name) = step(index) {
                quote! {{
                    let prefix: &str = &#core::schema::member(prefix, #name);
                    #(#calls)*
                }}
            } else {
                quote!(#(#calls)*)
            }
        })
        .collect();

    let schema_impl = target.schema_impl();
    let molang_impl = molang_block(target, &molang_arms(variants, steps));
    quote! {
        #[automatically_derived]
        #schema_impl {
            /// An untagged enum is no one object: it has no rows of its own.

            #[allow(unused_variables)]
            fn check(&mut self, cx: &mut #core::schema::SchemaCx<'_>) {
                match self {
                    #(#check_arms)*
                }
            }

            #[allow(unused_variables)]
            fn trigger_members(prefix: &str, out: &mut ::std::vec::Vec<::std::string::String>) {
                // Every variant's, a member two of them share once.
                let mut __all = ::std::vec::Vec::new();
                {
                    let out = &mut __all;
                    #(#triggers)*
                }
                let __start = out.len();
                for __member in __all {
                    if !out[__start..].contains(&__member) {
                        out.push(__member);
                    }
                }
            }
        }

        #molang_impl
    }
}
