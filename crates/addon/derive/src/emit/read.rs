//! What `#[derive(Schema)]` emits for the read: `impl FromJson` (core's `schema::FromJson`) and,
//! for a struct, `impl Fields` (the read of its fields from an object it may share with the
//! struct that flattens it). The emitted code is a slot per field, a match arm per JSON name and
//! one call per field that says what absence and failure make of it; the rest is core's
//! `schema::derive_support`.

use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{Fields, Ident, Member, Type};

use super::schema::VariantInfo;
use super::{Target, core, json, typed, unknown_option, version};
use crate::ir::{ContainerAttrs, DefaultDecl, Field, ty};

/// The paths the emitted read names.
struct Paths {
    node: TokenStream,
    read: TokenStream,
    from_json: TokenStream,
    fields: TokenStream,
    object: TokenStream,
    reader: TokenStream,
    expected: TokenStream,
}

fn paths() -> Paths {
    let core = core();
    Paths {
        node: quote!(#core::read::Node),
        read: quote!(#core::read::Read),
        from_json: quote!(#core::schema::FromJson),
        fields: quote!(#core::schema::derive_support::Fields),
        object: quote!(#core::schema::derive_support::Object),
        reader: quote!(#core::schema::derive_support),
        expected: quote!(#core::read::Expected),
    }
}

/// The value a field the read does not take is built with: a `skip` field's `default`
/// (its type's `Default` without one), the struct's kept unknown members for an
/// `UnknownMembers` field that is not `skip` (a `skip` one holds nothing the read keeps), the
/// object as written for a `Written` one, and for a `Present` one the `names` (the JSON names
/// of the struct's fields) the object wrote, `null` ones included.
fn untaken_value(field: &Field, names: &[&String]) -> TokenStream {
    let ty = field.ty;
    if ty::is_named(ty, "UnknownMembers") && !field.attrs.skipped() {
        return quote!(__extra);
    }
    if ty::is_named(ty, "Present") {
        return quote!(::core::convert::From::from(::core::option::Option::Some(
            [#(#names),*]
                .into_iter()
                .filter(|__name: &&'static str| __object
                    .node()
                    .value()
                    .as_object()
                    .is_some_and(|__members| __members.contains_key(*__name)))
                .collect::<::std::vec::Vec<&'static str>>()
        )));
    }
    if ty::is_named(ty, "Written") {
        return quote!(::core::convert::From::from(::core::option::Option::Some(
            ::core::clone::Clone::clone(__object.node().value())
        )));
    }
    let default = field.attrs.default.as_ref();
    default
        .and_then(|default| default.value.as_ref())
        .map_or_else(
            || quote!(::core::default::Default::default()),
            |expr| typed(expr, ty),
        )
}

/// Whether the fields keep their unknown members by a mark: a `skip` field of type `Extra`, or
/// a field of type `UnknownMembers`.
fn marked(fields: &[Field]) -> bool {
    fields.iter().any(|field| {
        (field.attrs.skipped() && ty::is_named(field.ty, "Extra"))
            || ty::is_named(field.ty, "UnknownMembers")
    })
}

/// Whether the fields have an `UnknownMembers` field, which holds the kept unknown members.
fn has_extra(fields: &[Field]) -> bool {
    fields
        .iter()
        .any(|field| ty::is_named(field.ty, "UnknownMembers"))
}

/// The field that holds the kept unknown members (an `UnknownMembers` field that is not
/// `skip`), by its member.
fn extra_member(infos: &[&Field]) -> Option<TokenStream> {
    infos
        .iter()
        .find(|info| !info.taken() && !info.attrs.skipped())
        .map(|info| {
            let member = &info.member;
            quote!(#member)
        })
}

/// The JSON names a field is read by: the members it is fed by (`members`), else its
/// own name and its alias.
fn json_names<'a>(info: &'a Field<'_>) -> Vec<&'a String> {
    match &info.attrs.members {
        Some((names, _)) => names.iter().collect(),
        None => std::iter::once(&info.json)
            .chain(info.attrs.alias.as_ref())
            .collect(),
    }
}

/// `knows`: the JSON names of the fields, a flattened struct's included, of the member
/// `__key`. A read (`dynamic`) asks the flattened types what they know of its object
/// (`__object`), where an internally tagged enum knows the members of the variant it read.
pub(super) fn knows(infos: &[&Field], dynamic: bool) -> TokenStream {
    let p = paths();
    let fields = &p.fields;
    let names: Vec<&String> = infos
        .iter()
        .filter(|info| info.taken() && !info.inline)
        .flat_map(|info| json_names(info))
        .fold(Vec::new(), |mut names, name| {
            if !names.contains(&name) {
                names.push(name);
            }
            names
        });
    let own = if names.is_empty() {
        quote!(false)
    } else {
        quote!(::core::matches!(__key, #(#names)|*))
    };
    let flattened = infos
        .iter()
        .filter(|info| info.inline && info.taken())
        .map(|info| {
            let ty = info.ty;
            if dynamic {
                quote_spanned!(ty.span()=> || <#ty as #fields>::knows_given(__object, __key))
            } else {
                quote_spanned!(ty.span()=> || <#ty as #fields>::knows(__key))
            }
        });
    quote!(#own #(#flattened)*)
}

/// What the read emits for one field it takes by name: its slot, its match arm and the
/// finish that says what absence and failure make of it.
struct FieldRead {
    /// The read of a `reads_absent` member a read in file order did not meet.
    absent_after: Option<TokenStream>,
    slot: TokenStream,
    arm: TokenStream,
    /// The keep of a value it could not read (`or_kept`), after the members.
    kept: Option<TokenStream>,
    finish: TokenStream,
}

/// The read of a `reads_absent` field's member the object lacks, as the `null` jsoncpp gives
/// for it: the field's `read_with`, or its type's read.
fn absent_read(info: &Field, held: &syn::Type) -> Option<TokenStream> {
    info.attrs.reads_absent.map(|_| {
        info.attrs.read_with.as_ref().map_or_else(
            || quote_spanned!(held.span()=> <#held as ::bedrock_addon_core::schema::FromJson>::from_json),
            |(with, _)| quote!(#with),
        )
    })
}

/// `read_call` where the field reads a member of another JSON kind than its type takes as absent
/// (`if_kind`): run only when the member is of that kind.
fn if_kind(info: &Field, read_call: TokenStream) -> TokenStream {
    if info.attrs.if_kind.is_none() {
        return read_call;
    }
    let reader = paths().reader;
    let held = info.option.unwrap_or(info.ty);
    quote! {
        if #reader::of_kind::<#held>(__member) {
            #read_call
        }
    }
}

/// A rule at the member's place (`guard`): `false` ends the struct's read there.
fn field_guard(info: &Field) -> Option<TokenStream> {
    info.attrs.guard.as_ref().map(|(guard, _)| {
        quote! {
            if !(#guard)(__object.node(), __read) {
                __guarded.set(true);
                return true;
            }
        }
    })
}

/// The read of the field `info`, its value bound to `__v{index}`. The calls that need the
/// field's type to have a read are spanned at the type, so a type without one is the error
/// there.
fn field_read(info: &Field, index: usize, extra_arg: &TokenStream) -> FieldRead {
    let slot = format_ident!("__s{index}");
    let rules = member_rules(info);
    let value = format_ident!("__v{index}");
    let held = info.option.unwrap_or(info.ty);
    let read_call = if_kind(info, member_read(info, &slot));
    let json = &info.json;
    let names = info
        .attrs
        .alias
        .iter()
        .fold(quote!(#json), |names, alias| quote!(#names | #alias));
    let finish = if info.option.is_some() && info.attrs.required.is_none() {
        quote!(let #value = #slot.optional(__read, &mut __ok);)
    } else if let Some(default) = &info.attrs.default {
        let value_expr = default.value.as_ref().map_or_else(
            || quote!(::core::default::Default::default()),
            |expr| typed(expr, info.ty),
        );
        quote!(let #value = #slot.or_default(__read, &mut __ok, || #value_expr);)
    } else {
        // A plain field, or an `Option` the document must write (`required`): its value
        // is the field's own, `Some(..)` for the `Option`.
        quote!(let #value = #slot.required(__object, #json, __read, &mut __ok);)
    };
    let new_slot = new_slot(info, held, rules);
    // A required field with one name tells its absence where a read in declared order asks for
    // the member.
    let required = !(info.option.is_some() && info.attrs.required.is_none())
        && info.attrs.default.is_none()
        && info.attrs.alias.is_none();
    let absent_read = absent_read(info, held);
    let absent_after = absent_read
        .as_ref()
        .map(|with| quote!(#slot.read_absent_after(__object, #json, __read, #with);));
    let (absent_told, finish) = era_absence(info, &slot, required, finish);
    let missing_now = if let Some(with) = &absent_read {
        quote!(#slot.read_absent(__object, #json, __read, #with);)
    } else if required {
        quote!(#slot.missing_now(__object, #json, __read);)
    } else {
        absent_told
    };
    // A member the object lacks is asked of the field's `absent_with` fn: in its place where the
    // read asks for it (declared order, or a `null` read as absent), else after the members.
    let absent = info
        .attrs
        .absent_with
        .as_ref()
        .map(|(with, _)| quote!(#slot.absent_with(__object, __read, #with);));
    let when_absent = quote!(#missing_now #absent);
    let scope = scope_put(info, &slot);
    let guard = field_guard(info);
    // A field that reads a `null` as a value reads it, whatever the reading does with a `null`
    // member of the others (it is not absent for it).
    let present = if info.attrs.reads_null.is_some() {
        read_call
    } else {
        quote! {
            if __object.absent(__member, __read) {
                #absent
            } else {
                #read_call
            }
        }
    };
    FieldRead {
        absent_after,
        slot: quote!(let mut #slot = #new_slot;),
        arm: quote! {
            #names => {
                #guard
                let ::core::option::Option::Some(__member) = __member else {
                    #when_absent
                    #scope
                    return true;
                };
                #present
                #scope
                true
            }
        },
        kept: info.attrs.or_kept.map(|_| {
            quote! {
                if let ::core::option::Option::Some(__kept) = #slot.take_kept() {
                    __object.keep(#json, __kept, __read, #extra_arg);
                }
            }
        }),
        finish: quote!(#absent #finish),
    }
}

/// The read of a field fed by several members of the object (`members`), its value
/// bound to `__v{index}`: read once, where the first of its names is asked for (or met in the
/// file), else after the members, by its `read_with` or its type's `FromMembers`, given each
/// member as written and the field's default. Its arm is not its own: a member may feed several
/// fields, so the arms are by name ([`member_arms`]), each reading every field it feeds that is
/// not read yet; `.1` is the field's slot and its read, for them.
fn members_read(info: &Field, index: usize, names: &[String]) -> (FieldRead, (Ident, TokenStream)) {
    let core = core();
    let slot = format_ident!("__s{index}");
    let value = format_ident!("__v{index}");
    let ty = info.ty;
    let count = names.len();
    let default = match &info.attrs.default {
        Some(DefaultDecl {
            value: Some(expr), ..
        }) => typed(expr, ty),
        Some(_) => quote!(<#ty as ::core::default::Default>::default()),
        None => quote!(::core::option::Option::None),
    };
    let with = info.attrs.read_with.as_ref().map_or_else(
        || quote_spanned!(ty.span()=> <#ty as #core::schema::FromMembers<#count>>::from_members),
        |(with, _)| quote!(#with),
    );
    let read_now = quote! {{
        let __members = [#(__object.member(#names)),*];
        (#with)(__object.node(), &__members, #default, __read)
    }};
    let read = FieldRead {
        absent_after: None,
        slot: quote! {
            let mut #slot: ::core::option::Option<::core::option::Option<#ty>> =
                ::core::option::Option::None;
        },
        arm: TokenStream::new(),
        kept: None,
        finish: quote! {
            let #value = match #slot {
                ::core::option::Option::Some(__read_value) => __read_value,
                ::core::option::Option::None => #read_now,
            };
            if #value.is_none() {
                __ok = false;
            }
        },
    };
    (read, (slot.clone(), read_now))
}

/// The arms of the members that feed fields (`members`): one per name, reading each
/// field it feeds that is not read yet, in declaration order. `fed` is each such field's names,
/// slot and read.
fn member_arms(fed: &[(&[String], Ident, TokenStream)]) -> Vec<TokenStream> {
    let mut names: Vec<&String> = Vec::new();
    for (own, _, _) in fed {
        for name in *own {
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    names
        .into_iter()
        .map(|name| {
            let reads =
                fed.iter()
                    .filter(|(own, _, _)| own.contains(name))
                    .map(|(_, slot, read_now)| {
                        quote! {
                            if #slot.is_none() {
                                #slot = ::core::option::Option::Some(#read_now);
                            }
                        }
                    });
            quote! {
                #name => {
                    #(#reads)*
                    true
                }
            }
        })
        .collect()
}

/// What a `scope` field puts in scope once its member is read or found absent: the value
/// read, else the field's `default` (for an `Option`, the value read or nothing).
fn scope_put(info: &Field, slot: &Ident) -> Option<TokenStream> {
    info.attrs.scope?;
    let json = &info.json;
    let fallback = if let (Some(default), None) = (&info.attrs.default, info.option) {
        let value = default.value.as_ref().map_or_else(
            || quote!(::core::default::Default::default()),
            |expr| typed(expr, info.ty),
        );
        quote!(::core::option::Option::Some(#value))
    } else {
        quote!(::core::option::Option::None)
    };
    Some(quote! {
        if let ::core::option::Option::Some(__scoped) =
            #slot.value().cloned().or_else(|| #fallback)
        {
            __read.put_in_scope(#json, __scoped);
        }
    })
}

/// The call that reads the member of field `info` into its slot: the field's `read_with`, the
/// read of a list it iterates (`iterated`), or its type's; a value it
/// cannot read kept as written where it says `or_kept`.
fn member_read(info: &Field, slot: &Ident) -> TokenStream {
    let reader = paths().reader;
    let held = info.option.unwrap_or(info.ty);
    let field_rule = unknown_option(info.attrs.unknown.as_ref());
    let p = paths();
    let (node, read) = (&p.node, &p.read);
    // What the type says of its `null`. A `read_with` fn never sees one (the null rule
    // reads it first), so the type's `HOLDS_NULL` is not for it: a member that fn reads refuses a
    // `null` as every other member does.
    let kind = if info.attrs.read_with.is_some() || info.attrs.read_beside.is_some() {
        quote! {{
            #[allow(unused_imports)]
            use #reader::{KindOfNone as _, KindOfRead as _};
            #reader::Kind { holds_null: false, ..(&#reader::Probe::<#held>::NEW).kind() }
        }}
    } else {
        quote! {{
            #[allow(unused_imports)]
            use #reader::{KindOfNone as _, KindOfRead as _};
            (&#reader::Probe::<#held>::NEW).kind()
        }}
    };
    // The field's own read: its `read_with`, a list it iterates, or none (its type's).
    let iterated = info.attrs.iterated.is_some();
    let dropping = info.attrs.drop.is_some();
    let list = (iterated || dropping)
        .then(|| ty::elements(held))
        .flatten()
        .map(|element| {
            quote! {
                |__node: &#node<'_>, __read: &mut #read<'_>| {
                    #reader::list::<#element>(__node, __read, #iterated, #dropping)
                }
            }
        });
    // A map read by its key rule: each name its pattern takes, the value its type's read.
    let keyed = info.attrs.keys.as_ref().and_then(|(keys, _)| {
        let value = ty::map_values(held)?;
        let core = core();
        Some(quote_spanned! {value.span()=>
            |__node: &#node<'_>, __read: &mut #read<'_>| {
                #core::schema::read_keyed(
                    __node,
                    __read,
                    &#keys,
                    <#value as #core::schema::FromJson>::from_json,
                )
            }
        })
    });
    // A read given the object the member is in: what its siblings say decides it.
    let beside = info.attrs.read_beside.as_ref().map(|(beside, _)| {
        quote! {
            |__node: &#node<'_>, __read: &mut #read<'_>| (#beside)(__node, __object.node(), __read)
        }
    });
    let with = info
        .attrs
        .read_with
        .as_ref()
        .map(|(with, _)| quote!(#with))
        .or(beside)
        .or(list)
        .or(keyed);
    match (info.attrs.or_kept, with, info.option.is_some()) {
        // A value it cannot read is kept as written.
        (Some((told, _)), with, _) => {
            let with = with.unwrap_or_else(|| {
                quote_spanned!(held.span()=> <#held as ::bedrock_addon_core::schema::FromJson>::from_json)
            });
            let reads_null = info.attrs.reads_null.is_some();
            let ends = info.attrs.ends.is_some();
            quote!(#slot.read_or_kept(__member, __read, #field_rule, #kind, #told, #reads_null, #ends, #with);)
        }
        // An iterated list reads a `null` as a value that is no array, a `reads_null` field as
        // a value.
        (None, Some(with), true) if !iterated && info.attrs.reads_null.is_none() => {
            quote!(#slot.read_option_with(__member, __read, #field_rule, #kind, #with);)
        }
        (None, Some(with), _) => quote!(#slot.read_with(__member, __read, #field_rule, #with);),
        (None, None, true) if info.attrs.reads_null.is_none() => quote_spanned! {held.span()=>
            ::bedrock_addon_core::schema::derive_support::Slot::<#held>::read_option(&mut #slot, __member, __read, #field_rule);
        },
        (None, None, _) => quote_spanned! {held.span()=>
            ::bedrock_addon_core::schema::derive_support::Slot::<#held>::read(&mut #slot, __member, __read, #field_rule);
        },
    }
}

/// The slot a field's member is read into: ruled by the field's member rules, or by an era's.
fn new_slot(info: &Field, held: &syn::Type, rules: Option<TokenStream>) -> TokenStream {
    let reader = paths().reader;
    if !info.attrs.eras.is_empty() {
        return era_slot(info, held, rules.as_ref());
    }
    rules.map_or_else(
        || quote!(#reader::Slot::<#held>::new()),
        |rules| {
            quote! {{
                static __RULES: #reader::MemberRules = #rules;
                #reader::Slot::<#held>::ruled(&__RULES)
            }}
        },
    )
}

/// A field an era words the absence of (`era(.., missing = CODE)`) and that is not
/// required: what it tells where it finds the member absent, and its finish, which tells it
/// once more before the field takes its default in a read in file order (told once).
fn era_absence(
    info: &Field,
    slot: &Ident,
    required: bool,
    finish: TokenStream,
) -> (TokenStream, TokenStream) {
    let json = &info.json;
    let absent_told = info
        .attrs
        .eras
        .iter()
        .any(|era| era.missing.is_some())
        .then(|| quote!(#slot.absent_told(__object, #json, __read);));
    if required {
        return (TokenStream::new(), finish);
    }
    let told = absent_told.unwrap_or_default();
    (told.clone(), quote!(#told #finish))
}

/// The slot of a field with `era` keys: the rules of the first era the document's
/// format is in (`Read::known_format`), each era's codes in place of the field's own and told
/// at their own severity, else the field's own (`base`, `None` for none).
fn era_slot(info: &Field, held: &syn::Type, base: Option<&TokenStream>) -> TokenStream {
    let core = core();
    let reader = paths().reader;
    let attrs = &info.attrs;
    let era_code = |code: &Option<syn::Expr>| {
        code.as_ref().map_or_else(
            || quote!(::core::option::Option::None),
            |expr| quote!(::core::option::Option::Some(#reader::MemberCode::of(&#expr))),
        )
    };
    let field_code = |code: &Option<(syn::Expr, proc_macro2::Span)>| {
        code.as_ref().map_or_else(
            || quote!(::core::option::Option::None),
            |(expr, _)| quote!(::core::option::Option::Some(#reader::MemberCode::of(&#expr))),
        )
    };
    let negative = field_code(&attrs.negative);
    let finite = attrs.finite.is_some();
    let (statics, arms): (Vec<TokenStream>, Vec<TokenStream>) = attrs
        .eras
        .iter()
        .enumerate()
        .map(|(index, era)| {
            let name = format_ident!("__ERA{index}");
            // An era that states no code keeps the field's own, graded as they are.
            let own = era.has_codes();
            let (wrong_type, missing, invalid) = if own {
                (
                    era_code(&era.wrong_type),
                    era_code(&era.missing),
                    era_code(&era.invalid),
                )
            } else {
                (
                    field_code(&attrs.wrong_type),
                    field_code(&attrs.missing),
                    field_code(&attrs.invalid),
                )
            };
            let molang = era.molang.as_ref().map_or_else(
                || quote!(::core::option::Option::None),
                |spec| quote!(::core::option::Option::Some(#spec)),
            );
            let expr = &era.era;
            let rules = quote! {
                static #name: #reader::MemberRules = #reader::MemberRules {
                    wrong_type: #wrong_type,
                    missing: #missing,
                    invalid: #invalid,
                    negative: #negative,
                    finite: #finite,
                    own_severity: #own,
                    molang: #molang,
                };
            };
            let arm = quote! {
                if #core::schema::VersionRange::holds(#expr, __format) {
                    ::core::option::Option::Some(&#name)
                } else
            };
            (rules, arm)
        })
        .unzip();
    let (base_static, base) = base.map_or_else(
        || (quote!(), quote!(::core::option::Option::None)),
        |rules| {
            (
                quote!(static __RULES: #reader::MemberRules = #rules;),
                quote!(::core::option::Option::Some(&__RULES)),
            )
        },
    );
    quote! {{
        #base_static
        #(#statics)*
        let __format = __read.known_format();
        #reader::Slot::<#held>::with_rules(#(#arms)* { #base })
    }}
}

/// The field's rules for its member (`wrong_type`, `missing`, `invalid`, `finite`), a
/// `MemberRules` value; `None` when it states none.
fn member_rules(info: &Field) -> Option<TokenStream> {
    let attrs = &info.attrs;
    if attrs.wrong_type.is_none()
        && attrs.missing.is_none()
        && attrs.invalid.is_none()
        && attrs.negative.is_none()
        && attrs.finite.is_none()
    {
        return None;
    }
    let reader = paths().reader;
    let code = |code: &Option<(syn::Expr, proc_macro2::Span)>| {
        code.as_ref().map_or_else(
            || quote!(::core::option::Option::None),
            |(expr, _)| quote!(::core::option::Option::Some(#reader::MemberCode::of(&#expr))),
        )
    };
    let (wrong_type, missing, invalid, negative) = (
        code(&attrs.wrong_type),
        code(&attrs.missing),
        code(&attrs.invalid),
        code(&attrs.negative),
    );
    let finite = attrs.finite.is_some();
    Some(quote! {
        #reader::MemberRules {
            wrong_type: #wrong_type,
            missing: #missing,
            invalid: #invalid,
            negative: #negative,
            finite: #finite,
            own_severity: false,
            molang: ::core::option::Option::None,
        }
    })
}

/// `Some(&mut __extra)` where the fields have an `UnknownMembers` field, else `None`.
fn extra_arg(extra: bool) -> TokenStream {
    if extra {
        quote!(::core::option::Option::Some(&mut __extra))
    } else {
        quote!(::core::option::Option::None)
    }
}

/// The disposal of an unknown member `__key`: the struct's, and for the members it says are
/// `quiet` the same members kept and told nothing.
fn disposal(
    quiet: &[String],
    unknown_with: Option<&syn::Expr>,
    marked: &TokenStream,
) -> TokenStream {
    let disposal = unknown_with.map_or_else(
        || quote!(__disposal),
        |with| {
            quote!({
                let __rule = (#with)(__key, __member, __read);
                __object.disposal(__read, ::core::option::Option::Some(__rule), #marked)
            })
        },
    );
    if quiet.is_empty() {
        return disposal;
    }
    quote!(if ::core::matches!(__key, #(#quiet)|*) {
        (#disposal).silenced()
    } else {
        #disposal
    })
}

/// The value a struct's read builds from its fields' values `__v<index>`: each field's own, the
/// kept unknown members, the object as written, or the names the object wrote.
fn built_value(construct: &TokenStream, fields: &[Field], infos: &[&Field]) -> TokenStream {
    let own_names: Vec<&String> = infos
        .iter()
        .filter(|info| info.taken() && !info.inline)
        .map(|info| &info.json)
        .collect();
    let inits = fields.iter().map(|field| {
        let (member, value) = (&field.member, format_ident!("__v{}", field.index));
        let built = match field {
            _ if field.attrs.skipped() => untaken_value(field, &own_names),
            _ if !field.taken() => quote!(__extra),
            _ if field.attrs.members.is_some() => quote!(#value?),
            _ if field.option.is_some() => quote!(#value),
            _ => quote!(#value?),
        };
        quote!(#member: #built)
    });
    quote!(#construct { #(#inits),* })
}

/// The body of a read of `fields` from `__object`, evaluating to `Option<#construct ..>`, with
/// `__object`, `__read`, `__unknown` and `__tag` in scope (`Fields::read_fields`' parameters);
/// `knows` is the function that names the fields' members.
#[allow(
    clippy::too_many_lines,
    clippy::too_many_arguments,
    reason = "one arm per kind of field and variant; one argument per struct-level rule"
)]
fn fields_body(
    construct: &TokenStream,
    fields: &[Field],
    infos: &[&Field],
    rule: Option<&String>,
    quiet: &[String],
    after_members: Option<&syn::Expr>,
    after_read: Option<&TokenStream>,
    guard: Option<&syn::Expr>,
    unknown_with: Option<&syn::Expr>,
) -> TokenStream {
    let p = paths();
    let (fields_trait, reader, node, read) = (&p.fields, &p.reader, &p.node, &p.read);
    let rule = unknown_option(rule);
    let marked = marked(fields);
    let extra = has_extra(fields);
    let index_of = |info: &Field| info.index;
    let extra_arg = extra_arg(extra);
    let (mut slots, mut arms, mut finishes, mut flattened, mut flat_skips) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let (mut flat_slots, mut flat_arms) = (Vec::new(), Vec::new());
    let mut kept = Vec::new();
    let mut fed = Vec::new();
    let mut absent_afters = Vec::new();
    for info in infos.iter().filter(|info| info.taken()) {
        let index = index_of(info);
        if info.inline {
            let (ty, value) = (info.ty, format_ident!("__v{index}"));
            let slot = format_ident!("__f{index}");
            // An internally tagged enum is read where the object has its tag (where a read in
            // declared order asks for it), a struct after the members.
            flat_slots.push(quote_spanned! {ty.span()=>
                let mut #slot: ::core::option::Option<::core::option::Option<#ty>> =
                    ::core::option::Option::None;
            });
            let place = flat_place(info);
            flat_arms.push(quote_spanned! {ty.span()=>
                _ if <#ty as #fields_trait>::reads_at(__key)
                    || (<#ty as #fields_trait>::AT.is_none() && __key == #place) => {
                    if #slot.is_none() {
                        #slot = ::core::option::Option::Some(
                            <#ty as #fields_trait>::read_fields(__object, __read, false, __tag),
                        );
                    }
                    true
                }
            });
            flattened.push(quote_spanned! {ty.span()=>
                let #value = #reader::flattened(
                    match #slot {
                        ::core::option::Option::Some(__read_flat) => __read_flat,
                        ::core::option::Option::None => {
                            <#ty as #fields_trait>::read_fields(__object, __read, false, __tag)
                        }
                    },
                    &mut __ok,
                );
            });
            flat_skips
                .push(quote!(_ if <#ty as #fields_trait>::knows_given(__object, __key) => true,));
            continue;
        }
        let FieldRead {
            absent_after,
            slot,
            arm,
            kept: keep,
            finish,
        } = match &info.attrs.members {
            Some((names, _)) => {
                let (read, (slot, read_now)) = members_read(info, index, names);
                fed.push((names.as_slice(), slot, read_now));
                read
            }
            None => field_read(info, index, &extra_arg),
        };
        absent_afters.extend(absent_after);
        slots.push(slot);
        arms.push(arm);
        kept.extend(keep);
        finishes.push(finish);
    }
    arms.extend(member_arms(&fed));
    let extra_decl = extra.then(|| {
        let json = json();
        quote!(let mut __extra = #json::UnknownMembers::default();)
    });
    // What the struct kept takes the order of its object where the read keeps it so.
    let in_file_order = extra.then(|| quote!(__object.in_file_order(__read, &mut __extra);));
    let build = built_value(construct, fields, infos);
    let (names, gates) = member_names_and_gates(infos);
    let engines = member_engines(infos);
    let knows = knows(infos, true);
    let unknown_member = unknown_member(&extra_arg, quiet, unknown_with, &quote!(#marked));
    // A flattened enum whose variant failed (a tag that names none) fails the read of its owner
    // there: the members after it, the unknown ones and the missing ones are not told.
    let abandoned = infos
        .iter()
        .filter(|info| info.inline && info.taken())
        .map(|info| {
            let slot = format_ident!("__f{}", index_of(info));
            quote!(|| ::core::matches!(#slot, ::core::option::Option::Some(::core::option::Option::None)))
        })
        // A member that `ends` the read, once it failed or was told missing.
        .chain(
            infos
                .iter()
                .filter(|info| info.attrs.ends.is_some() && info.taken() && !info.inline)
                .map(|info| {
                    let slot = format_ident!("__s{}", index_of(info));
                    quote!(|| #slot.ended())
                }),
        )
        .collect::<Vec<_>>();
    let (give_up, unknown_last, abandon) = if abandoned.is_empty() {
        (quote!(), quote!(), quote!())
    } else {
        (
            quote!(if false #(#abandoned)* { return true; }),
            quote!(let __abandoned = false #(#abandoned)*;),
            quote!(if __abandoned {
                __object.abandon();
                __ok = false;
            }),
        )
    };
    // The rules at their places (`guard`): one that says `false` ends the read there,
    // the struct's after its members, before its `after_members` rule and the unknown members.
    let guarded = guard.is_some() || infos.iter().any(|info| info.attrs.guard.is_some());
    let (guard_decl, give_up, guard_after, guard_end) = if guarded {
        let after = guard.map(|guard| {
            quote! {
                if !__guarded.get() && !__read.stopped() && !(#guard)(__object.node(), __read) {
                    __guarded.set(true);
                }
            }
        });
        (
            quote!(let __guarded = ::core::cell::Cell::new(false);),
            quote!(if __guarded.get() { return true; } #give_up),
            quote!(#after),
            quote! {
                if __guarded.get() {
                    __object.abandon();
                    __ok = false;
                }
            },
        )
    } else {
        (quote!(), give_up, quote!(), quote!())
    };
    // The read of the unknown members told after the keeps, each by `member`: not once a
    // flattened enum or a member that `ends` it gave the struct up, nor once a guard ended it.
    let unknown_after_by = |member: &TokenStream| {
        let mut read =
            quote!(#reader::read_unknown_last(__object, __read, __unknown, &__declared, #member););
        if !abandoned.is_empty() {
            read = quote!(if !__abandoned { #read });
        }
        if guarded {
            read = quote!(if !__guarded.get() { #read });
        }
        read
    };
    let scoped = infos
        .iter()
        .any(|info| info.taken() && info.attrs.scope.is_some());
    let (scope_mark, scope_reset) = if scoped {
        (
            quote!(let __scope = __read.scope_mark();),
            quote!(__read.scope_reset(__scope);),
        )
    } else {
        (quote!(), quote!())
    };
    // Once a guard or a member that `ends` the read gave the struct up, nothing more of it is
    // read or told: no flattened struct, no field fed by several members, no `absent_with`.
    let left_off = match (abandoned.is_empty(), guarded) {
        (true, false) => None,
        (false, false) => Some(quote!(__abandoned)),
        (true, true) => Some(quote!(__guarded.get())),
        (false, true) => Some(quote!(__abandoned || __guarded.get())),
    };
    let read_no_more = left_off.map(|left_off| {
        quote! {
            if #left_off {
                #scope_reset
                return ::core::option::Option::None;
            }
        }
    });
    // Under the game's schema tree an error raised while the members were read fails the
    // struct, and its missing members are then not told.
    let settle = quote! {
        let mut __ok = __object.settle(__read);
        #abandon
        #guard_end
        #read_no_more
        #(#flattened)*
        #(#finishes)*
        // What the fields put in scope is for the members of this object alone.
        #scope_reset
    };
    let ending = match after_members {
        None => {
            let unknown_after = unknown_after_by(&unknown_member);
            quote! {
            #guard_after
            #unknown_after
            #in_file_order
            #settle
            if !__ok {
                return ::core::option::Option::None;
            }
            let mut __value = ::core::option::Option::Some(#build);
            #after_read
            __value
            }
        }
        Some(rule) => {
            // The value is built and its rule run before the unknown members told after the
            // members, which the value's own field then takes, all of them in the order of the
            // object where the read keeps them so.
            let (later_decl, later_arg, later_take) = match extra_member(infos) {
                Some(member) => {
                    let json = json();
                    (
                        quote!(let mut __later = #json::UnknownMembers::default();),
                        quote!(::core::option::Option::Some(&mut __later)),
                        quote! {
                            if let ::core::option::Option::Some(__built) = &mut __built {
                                __built.#member.extend(__later.iter().map(|(__key, __value)| {
                                    (
                                        ::std::borrow::ToOwned::to_owned(__key),
                                        ::core::clone::Clone::clone(__value),
                                    )
                                }));
                                __object.in_file_order(__read, &mut __built.#member);
                            }
                        },
                    )
                }
                None => (quote!(), quote!(::core::option::Option::None), quote!()),
            };
            let later_member =
                self::unknown_member(&later_arg, quiet, unknown_with, &quote!(#marked));
            let unknown_after = unknown_after_by(&later_member);
            quote! {
                #guard_after
                #settle
                let mut __built = if __ok {
                    (|| ::core::option::Option::Some(#build))()
                } else {
                    ::core::option::Option::None
                };
                if let ::core::option::Option::Some(__built) = &mut __built {
                    (#rule)(__built, __object.node(), __read);
                }
                #later_decl
                #unknown_after
                #later_take
                // Under the game's schema tree an error raised by an unknown member fails it too.
                if !__object.settle(__read) {
                    return ::core::option::Option::None;
                }
                let mut __value = __built;
                #after_read
                __value
            }
        }
    };
    quote! {
        #scope_mark
        let __disposal = __object.disposal(__read, #rule, #marked);
        #extra_decl
        #(#slots)*
        #(#flat_slots)*
        #guard_decl
        let __declared = #reader::Declared {
            names: &[#(#names),*],
            gates: &[#(#gates),*],
            engines: &[#(#engines),*],
            knows: |__key: &str| -> bool { #knows },
            tag: __tag,
        };
        #reader::read_members(
            __object,
            __read,
            __unknown,
            &__declared,
            |__key: &str, __member: ::core::option::Option<&#node<'_>>, __read: &mut #read<'_>| -> bool {
                #give_up
                match __key {
                    #(#arms)*
                    _ if ::core::option::Option::Some(__key) == __tag => true,
                    #(#flat_arms)*
                    #(#flat_skips)*
                    _ => false,
                }
            },
            #unknown_member,
        );
        #(#absent_afters)*
        // What the members could not read is kept before the unknown members told after them.
        #(#kept)*
        __object.keep_nulls(__read, #extra_arg);
        #unknown_last
        #ending
    }
}

/// The tell of one unknown member, given to the read twice: for the unknown members told with the
/// members and for the ones told after the keeps of what the members could not read.
fn unknown_member(
    extra_arg: &TokenStream,
    quiet: &[String],
    unknown_with: Option<&syn::Expr>,
    marked: &TokenStream,
) -> TokenStream {
    let p = paths();
    let (node, read) = (&p.node, &p.read);
    let disposal = disposal(quiet, unknown_with, marked);
    quote! {
        |__key: &str, __member: &#node<'_>, __read: &mut #read<'_>| {
            let __told = #disposal;
            __object.unknown(__key, __member, __read, __told, #extra_arg);
        }
    }
}

/// The members a declaration-order read asks for, in declaration order, and the ones a struct
/// reads from a format version on. A flattened type is asked for by its tag, where it declares
/// it (an empty name for a type with none, which is read after the members).
fn member_names_and_gates(infos: &[&Field<'_>]) -> (Vec<TokenStream>, Vec<TokenStream>) {
    let (reader, fields) = (paths().reader, paths().fields);
    let own = || infos.iter().filter(|info| info.taken());
    let names = own()
        .flat_map(|info| {
            if info.inline {
                let (ty, place) = (info.ty, flat_place(info));
                return vec![
                    quote_spanned!(ty.span()=> #reader::flat_name(<#ty as #fields>::AT, #place)),
                ];
            }
            json_names(info)
                .into_iter()
                .map(|name| quote!(#name))
                .collect()
        })
        .collect();
    let gates = own()
        .filter(|info| !info.inline)
        .filter_map(|info| {
            let version = version(info.attrs.since_format?);
            let names = std::iter::once(&info.json).chain(info.attrs.alias.as_ref());
            Some(quote!(#((#names, #version)),*))
        })
        .collect();
    (names, gates)
}

/// The name a read in declaration order asks for a flattened field by where its owner declares
/// it, when it has no tag: no member of a JSON object has it.
fn flat_place(info: &Field<'_>) -> String {
    format!("\u{0}{}", info.rust)
}

/// The members a struct reads on some engines only (`since_engine`, `until_engine`),
/// with their engines, under each of their names.
fn member_engines(infos: &[&Field<'_>]) -> Vec<TokenStream> {
    let window = super::version_option;
    let core = core();
    infos
        .iter()
        .filter(|info| info.taken() && !info.inline)
        .filter(|info| info.attrs.since_engine.is_some() || info.attrs.until_engine.is_some())
        .map(|info| {
            let (since, until) = (
                window(info.attrs.since_engine),
                window(info.attrs.until_engine),
            );
            let names = std::iter::once(&info.json).chain(info.attrs.alias.as_ref());
            quote! {
                #((#names, #core::schema::VersionRange { since: #since, until: #until })),*
            }
        })
        .collect()
}

/// The type parameters a struct flattens: they share its object, so they are read as `Fields`.
fn flattened_parameters<'a>(infos: &'a [&Field<'_>]) -> Vec<&'a Ident> {
    infos
        .iter()
        .filter(|info| info.attrs.flatten)
        .filter_map(|info| match info.ty {
            Type::Path(path) if path.qself.is_none() => path.path.get_ident(),
            _ => None,
        })
        .collect()
}

/// The call of the struct's `after_read` rule on the value just read, if it has one,
/// with `node`, the value as written: a struct's object where it is read (its owner's when it
/// is flattened), a tuple struct's array.
fn after_read(container: &ContainerAttrs, node: &TokenStream) -> Option<TokenStream> {
    let (after, _) = container.after_read.as_ref()?;
    Some(quote! {
        if let ::core::option::Option::Some(__built) = &mut __value {
            (#after)(__built, #node, __read);
        }
    })
}

/// The read of a struct: `FromJson` (the object, then its fields) and `Fields`; a transparent
/// newtype reads as its one field.
#[allow(
    clippy::too_many_lines,
    reason = "one arm per kind of field and variant"
)]
pub(super) fn struct_read(
    target: &Target,
    fields: &[Field],
    container: &ContainerAttrs,
    infos: &[&Field],
) -> TokenStream {
    let Paths {
        node,
        read,
        from_json,
        fields: fields_trait,
        object,
        reader,
        expected,
    } = paths();
    let ident = target.ident;
    let bound = quote!(#from_json);
    let flat = flattened_parameters(infos);
    let from_json_impl = target.impl_flat(&from_json, &bound, &flat, &fields_trait);
    let fields_impl = target.impl_flat(&fields_trait, &bound, &flat, &fields_trait);
    if container.transparent {
        let Some(info) = infos.first() else {
            return TokenStream::new();
        };
        let ty = info.ty;
        // A list the field iterates or drops from is read as its keys say.
        let iterated = info.attrs.iterated.is_some();
        let dropping = info.attrs.drop.is_some();
        let list = (iterated || dropping).then(|| ty::elements(ty)).flatten();
        // A field read by its own function takes no wording or `null` of the type's.
        let (inner, kind) = match (&info.attrs.read_with, list) {
            (None, Some(element)) => (
                quote_spanned!(ty.span()=> #reader::list::<#element>(__node, __read, #iterated, #dropping)),
                // An iterated list takes any value.
                if iterated {
                    quote! {
                        const EXPECTED: ::core::option::Option<#expected> = ::core::option::Option::None;
                    }
                } else {
                    quote_spanned! {ty.span()=>
                        const EXPECTED: ::core::option::Option<#expected> = <#ty as #from_json>::EXPECTED;
                    }
                },
            ),
            (Some((with, _)), _) => (
                quote!((#with)(__node, __read)),
                quote! {
                    const EXPECTED: ::core::option::Option<#expected> = ::core::option::Option::None;
                },
            ),
            (None, None) => (
                quote_spanned!(ty.span()=> <#ty as #from_json>::from_json(__node, __read)),
                quote_spanned! {ty.span()=>
                    const EXPECTED: ::core::option::Option<#expected> = <#ty as #from_json>::EXPECTED;
                    const HOLDS_NULL: bool = <#ty as #from_json>::HOLDS_NULL;
                },
            ),
        };
        // The word of the field (`unknown`) is for the value the newtype holds.
        let inner = if info.attrs.unknown.is_some() {
            let rule = unknown_option(info.attrs.unknown.as_ref());
            quote!(#reader::under_word(__read, #rule, |__read| #inner)?)
        } else {
            quote!(#inner?)
        };
        let build = match &info.member {
            Member::Named(name) => quote!(Self { #name: #inner }),
            Member::Unnamed(_) => quote!(Self(#inner)),
        };
        return quote! {
            #[automatically_derived]
            #from_json_impl {
                #kind

                fn from_json(__node: &#node<'_>, __read: &mut #read<'_>) -> ::core::option::Option<Self> {
                    ::core::option::Option::Some(#build)
                }
            }
        };
    }
    let knows = knows(infos, false);
    // A struct that flattens another asks it what its object's members are (an internally
    // tagged enum knows the variant it read).
    let knows_given = infos.iter().any(|info| info.inline).then(|| {
        let given = self::knows(infos, true);
        quote! {
            fn knows_given(__object: &#object<'_>, __key: &str) -> bool {
                #given
            }
        }
    });
    let after_read = after_read(container, &quote!(__object.node()));
    let body = fields_body(
        &quote!(#ident),
        fields,
        infos,
        container.unknown.as_ref(),
        &container.quiet,
        container.after_members.as_ref().map(|(rule, _)| rule),
        after_read.as_ref(),
        container.guard.as_ref().map(|(guard, _)| guard),
        container.unknown_with.as_ref().map(|(with, _)| with),
    );
    quote! {
        #[automatically_derived]
        #from_json_impl {
            const EXPECTED: ::core::option::Option<#expected> =
                ::core::option::Option::Some(#expected::Object);

            fn from_json(__node: &#node<'_>, __read: &mut #read<'_>) -> ::core::option::Option<Self> {
                let __object = #object::open(__node, __read)?;
                let __value = <Self as #fields_trait>::read_fields(
                    &__object,
                    __read,
                    true,
                    ::core::option::Option::None,
                );
                __object.close(__read);
                __value
            }
        }

        #[automatically_derived]
        #fields_impl {
            fn knows(__key: &str) -> bool {
                #knows
            }

            #knows_given

            #[allow(
                unused_variables,
                unused_mut,
                clippy::too_many_lines,
                reason = "generated: the read binds what each kind of field may use and is as long as the struct's fields"
            )]
            fn read_fields(
                __object: &#object<'_>,
                __read: &mut #read<'_>,
                __unknown: bool,
                __tag: ::core::option::Option<&'static str>,
            ) -> ::core::option::Option<Self> {
                #body
            }
        }
    }
}

/// The read of a tuple struct: an array (else a wrong type, under the struct's
/// `wrong_type`), each field the element at its place, read as a member of its field
/// is; another length a wrong type, or under `arity` told after the elements and read
/// on. A failed element fails the struct where its field does not reset; the struct's
/// `after_read` runs on the value built.
pub(super) fn tuple_read(
    target: &Target,
    container: &ContainerAttrs,
    infos: &[&Field],
) -> TokenStream {
    let Paths {
        node,
        read,
        from_json,
        fields: fields_trait,
        reader,
        expected,
        ..
    } = paths();
    let from_json_impl = target.impl_flat(&from_json, &quote!(#from_json), &[], &fields_trait);
    let count = infos.len();
    let wrong_type = container.wrong_type.as_ref().map_or_else(
        || quote!(::core::option::Option::None),
        |(code, _)| quote!(::core::option::Option::Some(&#code)),
    );
    let (length, tell_length) = match &container.arity {
        Some((code, _)) => (
            quote!(let __other = __elements.len() != #count;),
            quote! {
                if __other && !__read.stopped() {
                    #reader::tell_at(__node, &#code, __read);
                }
            },
        ),
        None => (
            quote! {
                if __elements.len() != #count {
                    __read.wrong_type(__node);
                    return ::core::option::Option::None;
                }
            },
            TokenStream::new(),
        ),
    };
    let reads = infos.iter().enumerate().map(|(index, info)| {
        let slot = format_ident!("__s{index}");
        let value = format_ident!("__v{index}");
        let held = info.option.unwrap_or(info.ty);
        let new_slot = member_rules(info).map_or_else(
            || quote!(#reader::Slot::<#held>::new()),
            |rules| {
                quote! {{
                    static __RULES: #reader::MemberRules = #rules;
                    #reader::Slot::<#held>::ruled(&__RULES)
                }}
            },
        );
        let read_call = member_read(info, &slot);
        let finish = if info.option.is_some() {
            quote!(let #value = #slot.optional(__read, &mut __ok);)
        } else if let Some(default) = &info.attrs.default {
            let default = default.value.as_ref().map_or_else(
                || quote!(::core::default::Default::default()),
                |expr| typed(expr, info.ty),
            );
            quote!(let #value = #slot.or_default(__read, &mut __ok, || #default);)
        } else {
            quote!(let #value = #slot.element(&mut __ok);)
        };
        quote! {
            let mut #slot = #new_slot;
            if let ::core::option::Option::Some(__member) = __elements.element(#index) {
                let __member = &__member;
                #read_call
            }
            #finish
        }
    });
    let build = infos.iter().enumerate().map(|(index, info)| {
        let value = format_ident!("__v{index}");
        if info.option.is_some() {
            quote!(#value)
        } else {
            quote!(#value?)
        }
    });
    let after_read = after_read(container, &quote!(__node));
    quote! {
        #[automatically_derived]
        #from_json_impl {
            const EXPECTED: ::core::option::Option<#expected> =
                ::core::option::Option::Some(#expected::Array);

            #[allow(unused_mut, reason = "generated: mutable for an `after_read` the struct may not have")]
            fn from_json(__node: &#node<'_>, __read: &mut #read<'_>) -> ::core::option::Option<Self> {
                let __elements = #reader::elements(__node, __read, #wrong_type)?;
                #length
                let mut __ok = true;
                #(#reads)*
                #tell_length
                if !__ok {
                    return ::core::option::Option::None;
                }
                let mut __value = ::core::option::Option::Some(Self(#(#build),*));
                #after_read
                __value
            }
        }
    }
}

/// The read of a string enum: by name, through its `from_name`; from a string and nothing
/// else when `string_only`.
pub(super) fn unit_enum_read(ident: &Ident, string_only: bool) -> TokenStream {
    let Paths {
        node,
        read,
        from_json,
        reader,
        expected,
        ..
    } = paths();
    quote! {
        #[automatically_derived]
        impl #from_json for #ident {
            const EXPECTED: ::core::option::Option<#expected> =
                ::core::option::Option::Some(#expected::String);

            fn from_json(__node: &#node<'_>, __read: &mut #read<'_>) -> ::core::option::Option<Self> {
                #reader::unit_enum(__node, __read, #string_only, Self::from_name)
            }
        }
    }
}

/// What a variant's payload is.
enum Payload<'a> {
    Unit,
    /// One value: its type.
    Newtype(&'a Type, Option<&'a syn::Expr>),
    /// Named members.
    Struct,
}

fn payload<'a>(variant: &VariantInfo<'a>) -> Payload<'a> {
    match &variant.variant.syn.fields {
        Fields::Unit => Payload::Unit,
        Fields::Unnamed(_) => match variant.fields.first() {
            Some(info) => {
                Payload::Newtype(info.ty, info.attrs.read_with.as_ref().map(|(with, _)| with))
            }
            None => Payload::Unit,
        },
        Fields::Named(_) => Payload::Struct,
    }
}

/// The local function that reads struct variant `index` of `ident` from an object (a variant
/// has no `Fields` impl, so its `knows` is a closure).
fn variant_fn(target: &Target, index: usize, variant: &VariantInfo) -> TokenStream {
    let Paths {
        read,
        object,
        from_json,
        ..
    } = paths();
    let ident = target.ident;
    let ty = target.ty();
    let (generics, where_clause) = target.fn_generics(&from_json);
    let v = variant.variant.ident;
    let name = format_ident!("__variant_{index}");
    let body = fields_body(
        &quote!(#ident::#v),
        &variant.variant.fields,
        &variant.fields,
        variant.variant.attrs.unknown.as_ref(),
        &[],
        None,
        None,
        None,
        None,
    );
    quote! {
        #[allow(
            unused_variables,
            unused_mut,
            clippy::too_many_lines,
            reason = "generated: the variant's read binds what each kind of field may use and is as long as its fields"
        )]
        fn #name #generics(
            __object: &#object<'_>,
            __read: &mut #read<'_>,
            __unknown: bool,
            __tag: ::core::option::Option<&'static str>,
        ) -> ::core::option::Option<#ty> #where_clause {
            #body
        }
    }
}

/// The read of a newtype variant's value at `at`.
fn newtype_value(ty: &Type, with: Option<&syn::Expr>, at: &TokenStream) -> TokenStream {
    let from_json = paths().from_json;
    with.map_or_else(
        || quote_spanned!(ty.span()=> <#ty as #from_json>::from_json(#at, __read)),
        |with| quote!((#with)(#at, __read)),
    )
}

/// The read of a struct variant from the object at `at`: open it, read the fields, close it.
fn struct_value(index: usize, at: &TokenStream) -> TokenStream {
    let object = paths().object;
    let name = format_ident!("__variant_{index}");
    quote! {{
        match #object::open(#at, __read) {
            ::core::option::Option::Some(__object) => {
                let __value = #name(&__object, __read, true, ::core::option::Option::None);
                __object.close(__read);
                __value
            }
            ::core::option::Option::None => ::core::option::Option::None,
        }
    }}
}

/// The read of an untagged enum with data: the arm the reader chooses
/// (`derive_support::untagged_arm`), then that variant's payload.
pub(super) fn untagged_read(
    target: &Target,
    invalid: Option<&(syn::Expr, proc_macro2::Span)>,
    variants: &[VariantInfo],
) -> TokenStream {
    let Paths {
        node,
        read,
        from_json,
        reader,
        ..
    } = paths();
    let invalid = invalid_code(invalid);
    let fns = variants
        .iter()
        .enumerate()
        .filter(|(_, v)| matches!(payload(v), Payload::Struct))
        .map(|(index, v)| variant_fn(target, index, v));
    // The arm is chosen from the enum's descriptor.
    let ty = target.ty();
    let header = target.impl_where(
        &from_json,
        Some(&from_json),
        Some(&quote!(#ty: ::bedrock_addon_json::descriptor::Described)),
    );
    let units: Vec<(usize, &VariantInfo)> = variants
        .iter()
        .enumerate()
        .filter(|(_, v)| matches!(payload(v), Payload::Unit))
        .collect();
    let unit_names = units.iter().map(|(_, v)| &v.variant.json);
    let unit_arms = units.iter().enumerate().map(|(at, (_, v))| {
        let v = &v.variant.ident;
        quote!(::core::option::Option::Some(#at) => ::core::option::Option::Some(Self::#v),)
    });
    let at = quote!(__node);
    let arms = variants.iter().enumerate().map(|(index, v)| {
        let name = &v.variant.ident;
        let value = match payload(v) {
            Payload::Unit => quote!(::core::option::Option::Some(Self::#name)),
            Payload::Newtype(ty, with) => {
                let value = newtype_value(ty, with, &at);
                quote!(#value.map(Self::#name))
            }
            Payload::Struct => struct_value(index, &at),
        };
        quote!(::core::option::Option::Some(#reader::Arm::Variant(#index)) => #value,)
    });
    quote! {
        #[automatically_derived]
        #header {
            fn from_json(__node: &#node<'_>, __read: &mut #read<'_>) -> ::core::option::Option<Self> {
                #(#fns)*
                match #reader::untagged_arm::<Self>(__node, __read, #invalid) {
                    ::core::option::Option::Some(#reader::Arm::Unit) => match #reader::unit_arm(__node, &[#(#unit_names),*]) {
                        #(#unit_arms)*
                        _ => {
                            __read.wrong_type(__node);
                            ::core::option::Option::None
                        }
                    },
                    #(#arms)*
                    ::core::option::Option::None => ::core::option::Option::None,
                    #[allow(unreachable_patterns)]
                    _ => {
                        __read.wrong_type(__node);
                        ::core::option::Option::None
                    }
                }
            }
        }
    }
}

/// The read of an internally tagged enum (`tag = ".."`): the variant its tag member names (or
/// `tag_with` says), its members beside the tag. `Fields` is the read of the variant from an
/// object the enum may share with the struct that flattens it, `FromJson` opens the object and
/// tells the unknown members of the variant.
#[allow(
    clippy::too_many_lines,
    reason = "one arm per kind of field and variant"
)]
pub(super) fn tagged_read(
    target: &Target,
    tag: &str,
    invalid: Option<&(syn::Expr, proc_macro2::Span)>,
    tag_with: Option<&(syn::Expr, proc_macro2::Span)>,
    after_read: Option<&(syn::Expr, proc_macro2::Span)>,
    variants: &[VariantInfo],
) -> TokenStream {
    let Paths {
        node,
        read,
        fields: fields_trait,
        from_json,
        object,
        reader,
        expected,
    } = paths();
    let invalid = invalid_code(invalid);
    let with = tag_with.map_or_else(
        || quote!(::core::option::Option::None),
        |(with, _)| quote!(::core::option::Option::Some(#with)),
    );
    let fns = variants
        .iter()
        .enumerate()
        .filter(|(_, v)| matches!(payload(v), Payload::Struct | Payload::Unit))
        .map(|(index, v)| variant_fn(target, index, v));
    // The rule over the variant just read, with the object as written.
    let after = after_read.map(|(after, _)| {
        quote! {
            if let ::core::option::Option::Some(__built) = &mut __value {
                (#after)(__built, __object.node(), __read);
            }
        }
    });
    let from_json_header = target.impl_for(&from_json, Some(&from_json));
    let fields_header = target.impl_for(&fields_trait, Some(&from_json));
    // What the enum knows of an object's members: its tag, and those of every variant (the
    // variant read, once it is).
    let knowing: Vec<TokenStream> = variants.iter().map(|v| knows(&v.fields, false)).collect();
    let names: Vec<&String> = variants.iter().map(|v| &v.variant.json).collect();
    let arms = variants.iter().enumerate().map(|(index, v)| {
        let json = &v.variant.json;
        let name = &v.variant.ident;
        let fn_name = format_ident!("__variant_{index}");
        let known = &knowing[index];
        let value = match payload(v) {
            Payload::Unit | Payload::Struct => {
                quote!(#fn_name(__object, __read, __unknown, ::core::option::Option::Some(#tag)))
            }
            Payload::Newtype(ty, _) => quote_spanned! {ty.span()=>
                <#ty as #fields_trait>::read_fields(__object, __read, __unknown, ::core::option::Option::Some(#tag))
                    .map(Self::#name)
            },
        };
        quote! {
            #json => {
                __object.choose(|__key: &str| -> bool { __key == #tag || #known });
                #value
            }
        }
    });
    quote! {
        #[automatically_derived]
        #from_json_header {
            const EXPECTED: ::core::option::Option<#expected> =
                ::core::option::Option::Some(#expected::Object);

            fn from_json(__node: &#node<'_>, __read: &mut #read<'_>) -> ::core::option::Option<Self> {
                let __object = #object::open(__node, __read)?;
                let __value = <Self as #fields_trait>::read_fields(
                    &__object,
                    __read,
                    true,
                    ::core::option::Option::None,
                );
                __object.close(__read);
                __value
            }
        }

        #[automatically_derived]
        #fields_header {
            const TAG: ::core::option::Option<&'static str> = ::core::option::Option::Some(#tag);

            const VARIANTS: &'static [&'static str] = &[#(#names),*];

            fn knows(__key: &str) -> bool {
                __key == #tag #(|| #knowing)*
            }

            fn knows_given(__object: &#object<'_>, __key: &str) -> bool {
                match __object.chosen_knows(__key) {
                    ::core::option::Option::Some(__known) => __known,
                    ::core::option::Option::None => <Self as #fields_trait>::knows(__key),
                }
            }

            #[allow(
                unused_variables,
                clippy::too_many_lines,
                reason = "generated: the read takes the parameters of every `Fields` read and is as long as the variants"
            )]
            fn read_fields(
                __object: &#object<'_>,
                __read: &mut #read<'_>,
                __unknown: bool,
                __tag: ::core::option::Option<&'static str>,
            ) -> ::core::option::Option<Self> {
                #(#fns)*
                let __name = #reader::variant_of(__object, __read, #tag, #with)?;
                let mut __value = match __name.as_str() {
                    #(#arms)*
                    _ => {
                        #reader::unknown_tag(__object, __read, #invalid);
                        ::core::option::Option::None
                    }
                };
                #after
                __value
            }
        }
    }
}

/// The read of an externally tagged enum: a unit variant by its name, a variant with data as
/// `{name: payload}`. One whose every variant holds a value is also `Fields`: flattened into a
/// struct, the variant is a member of the struct's object, the one `tag_with` names or the first
/// the object has. The enum's `after_read` runs over the variant read, given the enum's node
/// (flattened, its owner's object).
#[allow(
    clippy::too_many_lines,
    reason = "one arm per kind of variant, read alone and flattened"
)]
pub(super) fn external_read(
    target: &Target,
    invalid: Option<&(syn::Expr, proc_macro2::Span)>,
    tag_with: Option<&(syn::Expr, proc_macro2::Span)>,
    after_read: Option<&(syn::Expr, proc_macro2::Span)>,
    variants: &[VariantInfo],
) -> TokenStream {
    let Paths {
        node,
        read,
        from_json,
        reader,
        fields: fields_trait,
        object,
        ..
    } = paths();
    let invalid = invalid_code(invalid);
    // The rule over the variant just read, with the node as written.
    let after = |at: TokenStream| {
        after_read.map(|(after, _)| {
            quote! {
                if let ::core::option::Option::Some(__built) = &mut __value {
                    (#after)(__built, #at, __read);
                }
            }
        })
    };
    let after_alone = after(quote!(__node));
    let after_flat = after(quote!(__object.node()));
    let mutable = after_read.map(|_| quote!(mut));
    let fns = variants
        .iter()
        .enumerate()
        .filter(|(_, v)| matches!(payload(v), Payload::Struct))
        .map(|(index, v)| variant_fn(target, index, v));
    let header = target.impl_for(&from_json, Some(&from_json));
    let unit_arms = variants
        .iter()
        .filter(|v| matches!(payload(v), Payload::Unit))
        .map(|v| {
            let json = &v.variant.json;
            let name = &v.variant.ident;
            quote!(#json => ::core::option::Option::Some(Self::#name),)
        });
    let at = quote!(&__payload);
    let payload_arms = variants
        .iter()
        .enumerate()
        .filter(|(_, v)| !matches!(payload(v), Payload::Unit))
        .map(|(index, v)| {
            let json = &v.variant.json;
            let name = &v.variant.ident;
            let value = match payload(v) {
                Payload::Newtype(ty, with) => {
                    let value = newtype_value(ty, with, &at);
                    quote!(#value.map(Self::#name))
                }
                _ => struct_value(index, &at),
            };
            quote!(#json => #value,)
        })
        .collect::<Vec<_>>();
    // Flattened, the variant is a member of the owner's object: every variant holds a value.
    let flattened = (!variants.is_empty()
        && variants
            .iter()
            .all(|v| !matches!(payload(v), Payload::Unit)))
    .then(|| {
        let fields_header = target.impl_for(&fields_trait, Some(&from_json));
        let names: Vec<&String> = variants.iter().map(|v| &v.variant.json).collect();
        let first = &names[0];
        let with = tag_with.map_or_else(
            || quote!(::core::option::Option::None),
            |(with, _)| quote!(::core::option::Option::Some(#with)),
        );
        let fns = variants
            .iter()
            .enumerate()
            .filter(|(_, v)| matches!(payload(v), Payload::Struct))
            .map(|(index, v)| variant_fn(target, index, v));
        quote! {
            #[automatically_derived]
            #fields_header {
                const VARIANTS: &'static [&'static str] = &[#(#names),*];

                const AT: ::core::option::Option<&'static str> =
                    ::core::option::Option::Some(#first);

                fn knows(__key: &str) -> bool {
                    ::core::matches!(__key, #(#names)|*)
                }

                fn reads_at(__key: &str) -> bool {
                    <Self as #fields_trait>::knows(__key)
                }

                #[allow(
                unused_variables,
                clippy::too_many_lines,
                reason = "generated: the read takes the parameters of every `Fields` read and is as long as the variants"
            )]
                fn read_fields(
                    __object: &#object<'_>,
                    __read: &mut #read<'_>,
                    __unknown: bool,
                    __tag: ::core::option::Option<&'static str>,
                ) -> ::core::option::Option<Self> {
                    #(#fns)*
                    let (__name, __payload) = #reader::variant_member(
                        __object,
                        __read,
                        <Self as #fields_trait>::VARIANTS,
                        #with,
                    )?;
                    let #mutable __value = match __name {
                        #(#payload_arms)*
                        _ => {
                            #reader::unknown_variant(&__payload, __read, #invalid);
                            ::core::option::Option::None
                        }
                    };
                    #after_flat
                    __value
                }
            }
        }
    });
    quote! {
        #[automatically_derived]
        #header {
            fn from_json(__node: &#node<'_>, __read: &mut #read<'_>) -> ::core::option::Option<Self> {
                #(#fns)*
                let #mutable __value = match #reader::external(__node, __read, #invalid)? {
                    #reader::External::Unit(__name) => match __name.as_str() {
                        #(#unit_arms)*
                        _ => {
                            #reader::unknown_variant(__node, __read, #invalid);
                            ::core::option::Option::None
                        }
                    },
                    #reader::External::Payload(__name, __payload) => match __name.as_str() {
                        #(#payload_arms)*
                        _ => {
                            #reader::unknown_variant(&__payload, __read, #invalid);
                            ::core::option::Option::None
                        }
                    },
                };
                #after_alone
                __value
            }
        }

        #flattened
    }
}

/// The code of a value that names no variant (the enum's `invalid`): `Some(&CODE)`, or
/// `None` for the read's own words.
fn invalid_code(invalid: Option<&(syn::Expr, proc_macro2::Span)>) -> TokenStream {
    invalid.map_or_else(
        || quote!(::core::option::Option::None),
        |(code, _)| quote!(::core::option::Option::Some(&#code)),
    )
}
