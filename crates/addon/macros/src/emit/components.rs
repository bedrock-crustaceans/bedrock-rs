//! What `#[derive(Components)]` emits for a component enum: the payload checks, `From<T>` per
//! typed variant, `ShorthandRows`, and with a `family` the `Component` impls, `ComponentSet`,
//! the Molang walk and `TABLE`; then what the schema keys add (the second table,
//! `SCHEMA_ROWS`, `schema_row`, `typed_since`), `GoalMeta`, the `VERSIONED` table and
//! `visit_goals` for the goal rows, and on request `triggers()` and a test
//! holding `typed` to the generated game table.

use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{Ident, Type};

use super::{option, version};
use crate::ir::{ComponentAttrs, Item, Role, Row};

/// A typed variant, `Friction(Friction)`, with its table row (`None` in a `from_only` enum).
struct Typed<'a> {
    variant: &'a Ident,
    ty: &'a Type,
    row: Option<&'a Row>,
}

/// A `custom`, `unknown` or `dynamic` variant and the payload type the version-chain model gives it.
struct Special<'a> {
    variant: &'a Ident,
    ty: &'a Type,
    expected: TokenStream,
}

/// The variants of the enum, sorted by role.
struct Variants<'a> {
    typed: Vec<Typed<'a>>,
    special: Vec<Special<'a>>,
    dynamic_rows: Vec<&'a Row>,
}

/// The variants of the validated enum by role.
fn variants<'a>(item: &'a Item<'a>) -> Variants<'a> {
    let mut out = Variants {
        typed: Vec::new(),
        special: Vec::new(),
        dynamic_rows: Vec::new(),
    };
    let Some(data) = item.as_enum() else {
        return out;
    };
    for variant in &data.variants {
        let (Some(component), Some(field)) = (&variant.component, variant.fields.first()) else {
            continue;
        };
        let rows = component.rows.as_deref().unwrap_or_default();
        let expected = match component.role {
            Role::Component => {
                out.typed.push(Typed {
                    variant: variant.ident,
                    ty: field.ty,
                    row: rows.first(),
                });
                continue;
            }
            Role::Custom => quote!(::bedrock_addon_core::document::CustomComponent),
            Role::Unknown | Role::Dynamic => quote!(::bedrock_addon_json::Value),
        };
        out.dynamic_rows.extend(rows);
        out.special.push(Special {
            variant: variant.ident,
            ty: field.ty,
            expected,
        });
    }
    out
}

/// What the derive emits for the validated component enum `item`.
pub(super) fn emit(item: &Item) -> TokenStream {
    let Some(attrs) = item.as_enum().and_then(|data| data.components.as_ref()) else {
        return TokenStream::new();
    };
    let enum_ident = &item.input.ident;
    let variants = variants(item);
    let checks = payload_checks(enum_ident, &variants.special);
    let from = from_impls(enum_ident, &variants.typed);
    let shorthands = shorthand_rows(enum_ident, &variants.typed);
    match &attrs.family {
        Some(family) if attrs.from_only.is_none() => {
            let typed: Vec<(&Typed, &Row)> = variants
                .typed
                .iter()
                .filter_map(|t| t.row.map(|row| (t, row)))
                .collect();
            // Sorted here, in the byte order `str::cmp` gives, so the table can be
            // binary-searched.
            let mut rows: Vec<&Row> = typed
                .iter()
                .map(|(_, row)| *row)
                .chain(variants.dynamic_rows.iter().copied())
                .collect();
            rows.sort_by_key(|row| row.name.value());
            let components = components(enum_ident, family, &typed, &rows);
            let rows = schema_rows(enum_ident, attrs, &typed, &rows);
            quote!(#checks #from #shorthands #components #rows)
        }
        _ => quote!(#checks #from #shorthands),
    }
}

/// The `ShorthandRows` impl: the payload of every `shorthand = scalar` row, for the reader's
/// read of a bare scalar (none in a `from_only` enum, whose variants have no rows).
fn shorthand_rows(enum_ident: &Ident, typed: &[Typed]) -> TokenStream {
    let payloads = typed.iter().filter_map(|t| {
        let row = t.row.filter(|row| row.shorthand)?;
        let (name, ty) = (&row.name, t.ty);
        Some(quote!((#name, <#ty as ::bedrock_addon_json::Described>::DESCRIPTOR)))
    });
    quote! {
        #[automatically_derived]
        impl ::bedrock_addon_core::schema::ShorthandRows for #enum_ident {
            const SHORTHAND_PAYLOADS: &'static [(&'static str, &'static ::bedrock_addon_json::descriptor::Descriptor)] =
                &[#(#payloads),*];
        }
    }
}

/// For each special variant, a constant that only compiles when its payload is the type the
/// version-chain model gives it (`CustomComponent` for `custom`, `json::Value` for `unknown`
/// and `dynamic`); a mismatch is reported at the payload type.
fn payload_checks(enum_ident: &Ident, special: &[Special]) -> TokenStream {
    let checks = special.iter().map(
        |Special {
             variant,
             ty,
             expected,
         }| {
            // Every token of the check carries the payload's span, so a mismatch points there.
            let span = ty.span();
            let enum_ident = Ident::new(&enum_ident.to_string(), span);
            let variant = Ident::new(&variant.to_string(), span);
            quote_spanned! {span=>
                const _: fn(#expected) -> #enum_ident = #enum_ident::#variant;
            }
        },
    );
    quote!(#(#checks)*)
}

/// `impl From<Type> for <Enum>` per typed variant.
fn from_impls(enum_ident: &Ident, typed: &[Typed]) -> TokenStream {
    let impls = typed.iter().map(|Typed { variant, ty, .. }| {
        quote! {
            #[automatically_derived]
            impl ::core::convert::From<#ty> for #enum_ident {
                fn from(component: #ty) -> Self {
                    Self::#variant(component)
                }
            }
        }
    });
    quote!(#(#impls)*)
}

/// The `ComponentSet` impl, a `Component` impl per typed variant, and `TABLE`.
fn components(
    enum_ident: &Ident,
    family: &Type,
    typed: &[(&Typed, &Row)],
    rows: &[&Row],
) -> TokenStream {
    let name_arms = typed.iter().map(|(t, row)| {
        let variant = t.variant;
        let name = &row.name;
        quote!(Self::#variant(_) => ::core::option::Option::Some(#name),)
    });

    let impls = typed.iter().map(|(t, row)| {
        let Typed { variant, ty, .. } = t;
        let name = &row.name;
        quote! {
            #[automatically_derived]
            #[allow(unreachable_patterns, clippy::match_wildcard_for_single_variants)]
            impl ::bedrock_addon_core::document::Component for #ty {
                type Set = #enum_ident;
                const NAME: &'static str = #name;

                fn from_set(set: &#enum_ident) -> ::core::option::Option<&Self> {
                    match set {
                        #enum_ident::#variant(component) => ::core::option::Option::Some(component),
                        _ => ::core::option::Option::None,
                    }
                }

                fn from_set_mut(set: &mut #enum_ident) -> ::core::option::Option<&mut Self> {
                    match set {
                        #enum_ident::#variant(component) => ::core::option::Option::Some(component),
                        _ => ::core::option::Option::None,
                    }
                }

                fn try_from_set(set: #enum_ident) -> ::core::result::Result<Self, #enum_ident> {
                    match set {
                        #enum_ident::#variant(component) => ::core::result::Result::Ok(component),
                        other => ::core::result::Result::Err(other),
                    }
                }

                fn into_set(self) -> #enum_ident {
                    #enum_ident::#variant(self)
                }
            }
        }
    });

    // The Molang walk forwards to the types of the variants marked `molang`; every other
    // variant holds no typed Molang field.
    let molang_arms = typed.iter().filter(|(_, row)| row.molang).map(|(t, _)| {
        let variant = t.variant;
        quote! {
            Self::#variant(component) => {
                ::bedrock_addon_core::molang::MolangFields::visit_molang(component, visitor);
            }
        }
    });

    let metas = rows.iter().map(|row| meta(row));

    quote! {
        #[automatically_derived]
        #[allow(unreachable_patterns, clippy::match_wildcard_for_single_variants)]
        impl ::bedrock_addon_core::document::ComponentSet for #enum_ident {
            fn name(&self) -> ::core::option::Option<&'static str> {
                match self {
                    #(#name_arms)*
                    _ => ::core::option::Option::None,
                }
            }
        }

        #(#impls)*

        #[automatically_derived]
        #[allow(unreachable_patterns, clippy::match_wildcard_for_single_variants)]
        impl ::bedrock_addon_core::molang::MolangFields for #enum_ident {
            #[allow(unused_variables)]
            fn visit_molang(&mut self, visitor: &mut ::bedrock_addon_core::molang::MolangVisitor<'_>) {
                #[allow(clippy::match_single_binding)]
                match self {
                    #(#molang_arms)*
                    _ => {}
                }
            }
        }

        #[automatically_derived]
        impl #enum_ident {
            /// The family's component table: one row per typed component and dynamic key,
            /// sorted by name for binary search.
            #[doc(hidden)]
            pub const TABLE: &'static ::bedrock_addon_core::versioning::ComponentTable<#family> =
                &::bedrock_addon_core::versioning::ComponentTable(&[#(#metas),*]);
        }
    }
}

/// One `ComponentMeta` literal.
fn meta(row: &Row) -> TokenStream {
    let name = &row.name;
    let released = option(row.released.map(version));
    let deprecated_since = option(row.deprecated_since.map(version));
    let deprecated_message = option(row.deprecated_message.as_ref().map(|lit| quote!(#lit)));
    let supersedes = option(row.supersedes.as_ref().map(|lit| quote!(#lit)));
    let requires = &row.requires;
    let area = &row.area;
    let fields = row.fields.iter().map(|field| {
        let field_name = &field.name;
        let since_engine = version(field.since_engine);
        quote! {
            ::bedrock_addon_core::versioning::FieldMeta {
                name: #field_name,
                since_engine: #since_engine,
            }
        }
    });
    let parse = &row.parse;
    quote! {
        ::bedrock_addon_core::versioning::ComponentMeta {
            name: #name,
            released: #released,
            deprecated_since: #deprecated_since,
            deprecated_message: #deprecated_message,
            supersedes: #supersedes,
            requires: &[#requires],
            area: ::bedrock_addon_core::versioning::ContextArea::#area,
            fields: &[#(#fields),*],
            parse: #parse,
        }
    }
}

/// One `ComponentRow` literal.
fn component_row(row: &Row) -> TokenStream {
    let name = &row.name;
    let typed = option(row.typed.map(version));
    let shorthand = option(
        row.shorthand
            .then(|| quote!(::bedrock_addon_core::schema::Shorthand::Scalar)),
    );
    let goal = row.goal.is_some();
    let triggers = &row.triggers;
    quote! {
        ::bedrock_addon_core::schema::ComponentRow {
            name: #name,
            typed: #typed,
            shorthand: #shorthand,
            goal: #goal,
            triggers: &[#(#triggers),*],
        }
    }
}

/// Everything the schema keys add to a family's enum.
fn schema_rows(
    enum_ident: &Ident,
    attrs: &ComponentAttrs,
    typed: &[(&Typed, &Row)],
    rows: &[&Row],
) -> TokenStream {
    let literals = rows.iter().map(|row| component_row(row));

    let goals = typed.iter().filter(|(_, row)| row.goal.is_some());
    let goal_meta = goals.clone().filter_map(|(t, row)| {
        let ty = t.ty;
        let typed = version(row.typed?);
        Some(quote! {
            // The goal's `priority` declares its fallback (`fallback` on the goal's
            // `Schema` struct); the build fails here where it does not.
            const _: i64 = ::bedrock_addon_core::schema::int_fallback(
                <#ty as ::bedrock_addon_json::descriptor::Described>::DESCRIPTOR,
                "priority",
            );

            #[automatically_derived]
            impl ::bedrock_addon_core::schema::GoalMeta for #ty {
                const TYPED: ::bedrock_addon_core::version::FormatVersion = #typed;

                #[allow(clippy::cast_possible_truncation, reason = "the fallback is the field's own `i32`")]
                fn priority(&self) -> i32 {
                    match self.priority {
                        ::core::option::Option::Some(priority) => priority,
                        ::core::option::Option::None => const {
                            ::bedrock_addon_core::schema::int_fallback(
                                <#ty as ::bedrock_addon_json::descriptor::Described>::DESCRIPTOR,
                                "priority",
                            ) as i32
                        },
                    }
                }
            }
        })
    });
    let versioned = attrs.versioned.as_ref().map(|parse| {
        let mut entries: Vec<(String, TokenStream)> = goals
            .clone()
            .map(|(t, row)| {
                let ty = t.ty;
                let name = &row.name;
                (row.name.value(), quote!((#name, #parse::<#ty>)))
            })
            .collect();
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        let entries = entries.into_iter().map(|(_, tokens)| tokens);
        // A goal row states `typed` (the derive refuses one without), as for `GoalMeta`.
        let mut visits: Vec<(String, TokenStream)> = goals
            .clone()
            .filter_map(|(t, row)| {
                let ty = t.ty;
                let name = &row.name;
                let typed = version(row.typed?);
                Some((row.name.value(), quote!(visitor.goal::<#ty>(#name, #typed);)))
            })
            .collect();
        visits.sort_by(|a, b| a.0.cmp(&b.0));
        let visits = visits.into_iter().map(|(_, tokens)| tokens);
        quote! {
            /// `(key, parse by version)` of every goal row, sorted by key.
            #[doc(hidden)]
            pub const VERSIONED: &'static [(&'static str, ::bedrock_addon_core::schema::VersionedParseFn<Self>)] =
                &[#(#entries),*];

            /// Hands `visitor` every goal row's key, typed version and type, sorted by key.
            #[doc(hidden)]
            pub fn visit_goals(visitor: &mut impl ::bedrock_addon_core::schema::GoalVisitor<Self>) {
                #(#visits)*
            }
        }
    });
    let triggers = attrs.triggers.map(|_| triggers(typed, rows));
    let typed_test = attrs
        .typed_table
        .as_ref()
        .map(|table| typed_test(enum_ident, table));

    quote! {
        #[automatically_derived]
        #[allow(dead_code)]
        impl #enum_ident {
            /// Per component row, the facts the version chain's table does not carry, sorted by
            /// name.
            #[doc(hidden)]
            pub const SCHEMA_ROWS: &'static [::bedrock_addon_core::schema::ComponentRow] =
                &[#(#literals),*];

            /// The `SCHEMA_ROWS` row of the key `name`.
            #[doc(hidden)]
            pub fn schema_row(name: &str) -> ::core::option::Option<&'static ::bedrock_addon_core::schema::ComponentRow> {
                ::bedrock_addon_core::schema::find_row(Self::SCHEMA_ROWS, name)
            }

            /// The format version from which the game reads the key `name` with its typed
            /// struct (the row's `typed`).
            #[doc(hidden)]
            pub fn typed_since(name: &str) -> ::core::option::Option<::bedrock_addon_core::version::FormatVersion> {
                Self::schema_row(name).and_then(|row| row.typed)
            }

            #versioned
            #triggers
        }

        #(#goal_meta)*
        #typed_test
    }
}

/// `triggers()`: `(key, member)` for every trigger member of every row, sorted: the payload's
/// `trigger_members` and the row's `triggers = [..]`.
fn triggers(typed: &[(&Typed, &Row)], rows: &[&Row]) -> TokenStream {
    let from_types = typed.iter().map(|(t, row)| {
        let ty = t.ty;
        let name = &row.name;
        quote! {
            let mut members = ::std::vec::Vec::new();
            <#ty as ::bedrock_addon_core::schema::SchemaFields>::trigger_members("", &mut members);
            out.extend(members.into_iter().map(|member| (#name, member)));
        }
    });
    let listed = rows.iter().flat_map(|row| {
        let name = &row.name;
        row.triggers
            .iter()
            .map(move |member| quote!(out.push((#name, ::std::string::String::from(#member)));))
    });
    quote! {
        /// `(component key, member)` of every trigger member, sorted: the members holding an
        /// `EventTrigger` of each typed component, and each row's `triggers = [..]`.
        #[doc(hidden)]
        pub fn triggers() -> ::std::vec::Vec<(&'static str, ::std::string::String)> {
            let mut out = ::std::vec::Vec::new();
            #(#from_types)*
            #(#listed)*
            out.sort();
            out.dedup();
            out
        }
    }
}

/// The test holding every row's `typed` to the generated game table: a key the table lists
/// has the table's typed version (or none where the table has none).
fn typed_test(enum_ident: &Ident, table: &syn::Path) -> TokenStream {
    let module = format_ident!(
        "__{}_typed_matches_the_game_table",
        enum_ident.to_string().to_lowercase()
    );
    quote! {
        #[cfg(test)]
        #[doc(hidden)]
        #[allow(non_snake_case)]
        mod #module {
            // The table's path as written: a bare name or `self::` resolves through the glob,
            // `crate::` and `::` as they are.
            #[allow(unused_imports)]
            use super::*;

            #[test]
            fn every_rows_typed_version_is_the_game_tables() {
                let table: fn(&str) -> ::core::option::Option<::core::option::Option<::bedrock_addon_core::version::FormatVersion>> = #table;
                let mut differ = ::std::vec::Vec::new();
                for row in super::#enum_ident::SCHEMA_ROWS {
                    if let ::core::option::Option::Some(game) = table(row.name) {
                        if game != row.typed {
                            differ.push((row.name, row.typed, game));
                        }
                    }
                }
                assert!(differ.is_empty(), "rows whose `typed` is not the game table's (key, row, table): {differ:?}");
            }
        }
    }
}
