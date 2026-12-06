//! The emitters: what each derive writes from a validated model. `schema` and `read` are
//! `Schema`'s (its impls, and `FromJson`), `components` a component enum's; `to_json` (the
//! writer) and `descriptor` (the wire shape) every derive's, `Json`'s two. The emitted paths name
//! two roots: `::bedrock_addon_json::…` for the JSON-level items (the writer, the descriptors, the
//! `Value`, `UnknownMembers`) and `::bedrock_addon_core::…` for the add-on ones (schema,
//! versioning, molang, components, and the reader's kit at `read`).

mod components;
mod descriptor;
mod read;
mod schema;
mod to_json;

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Generics, Ident};

use crate::ir::{Item, Mode, Version};

/// What `mode`'s derive emits for the validated `item`.
pub(crate) fn emit(item: &Item, mode: Mode) -> TokenStream {
    let mut out = match mode {
        Mode::Json => TokenStream::new(),
        Mode::Molang => return schema::molang_only(item),
        Mode::Schema => schema::emit(item),
        Mode::Components => components::emit(item),
    };
    // A `from_only` enum is an older format's, read and upgraded and never written: it is
    // described, and has no writer.
    let from_only = item
        .as_enum()
        .and_then(|data| data.components.as_ref())
        .is_some_and(|attrs| attrs.from_only.is_some());
    if !from_only {
        out.extend(to_json::emit(item, mode));
    }
    // A type with a lifetime borrows what it writes: a view, not a wire type, and a
    // `Descriptor` names only `'static` types.
    if item.input.generics.lifetimes().next().is_none() {
        out.extend(descriptor::emit(item));
    }
    out
}

/// The root path of the add-on items the emitted code names (schema, versioning, molang, ...).
fn core() -> TokenStream {
    quote!(::bedrock_addon_core)
}

/// The root path of the JSON-level items the emitted code names (`ToJson`, `Writer`, `Described`,
/// `Value`, ...): the JSON crate itself, so a type that derives only `Json` needs no core.
fn json() -> TokenStream {
    quote!(::bedrock_addon_json)
}

/// `Some(tokens)` or `None`, fully qualified.
fn option(value: Option<TokenStream>) -> TokenStream {
    value.map_or_else(
        || quote!(::core::option::Option::None),
        |value| quote!(::core::option::Option::Some(#value)),
    )
}

/// A `FormatVersion` literal.
fn version(v: Version) -> TokenStream {
    let Version {
        major,
        minor,
        patch,
    } = v;
    quote!(::bedrock_addon_core::version::FormatVersion::new(#major, #minor, #patch))
}

/// `Option<FormatVersion>` tokens.
fn version_option(version: Option<Version>) -> TokenStream {
    option(version.map(self::version))
}

/// `Option<UnknownRule>` tokens.
fn unknown_option(word: Option<&String>) -> TokenStream {
    let core = core();
    let Some(word) = word else {
        return quote!(::core::option::Option::None);
    };
    let variant = format_ident!(
        "{}",
        match word.as_str() {
            "keep" => "Keep",
            "report" => "Report",
            "reject" => "Reject",
            "component" => "Component",
            "silent" => "Silent",
            _ => "Ignore",
        }
    );
    quote!(::core::option::Option::Some(#core::schema::UnknownRule::#variant))
}

/// `expr` as a value of `ty`: a string literal through `From` (`String` from `&str`), any
/// other expression as written, so a literal of another type is the compiler's error at it.
fn typed(expr: &syn::Expr, ty: &syn::Type) -> TokenStream {
    if let syn::Expr::Lit(syn::ExprLit {
        lit: syn::Lit::Str(_),
        ..
    }) = expr
    {
        quote!({ let __value: #ty = ::core::convert::From::from(#expr); __value })
    } else {
        quote!({ let __value: #ty = #expr; __value })
    }
}

/// The type a derive emits impls for: its name and its type parameters. Each impl bounds every
/// parameter by the trait the impl needs of the types the fields hold (`FromJson` for the read,
/// `SchemaFields` for the check, `MolangFields` for the Molang walk), so a field `data: T` or
/// `items: Vec<T>` walks as `T` does.
struct Target<'a> {
    ident: &'a Ident,
    generics: &'a Generics,
}

impl Target<'_> {
    fn of<'a>(item: &'a Item) -> Target<'a> {
        Target {
            ident: &item.input.ident,
            generics: &item.input.generics,
        }
    }

    /// The type with its parameters: `Weighted<T>`.
    fn ty(&self) -> TokenStream {
        let ident = self.ident;
        let (_, ty, _) = self.generics.split_for_impl();
        quote!(#ident #ty)
    }

    /// Whether the type has parameters.
    fn is_generic(&self) -> bool {
        !self.generics.params.is_empty()
    }

    /// The header of an impl of `trait_path` for the type, each type parameter bounded by
    /// `bound` (none: unbounded): `impl<T: Bound> Trait for Name<T> where ..`.
    fn impl_for(&self, trait_path: &TokenStream, bound: Option<&TokenStream>) -> TokenStream {
        self.impl_where(trait_path, bound, None)
    }

    /// [`impl_for`](Self::impl_for) where each type parameter named in `flat` is also bounded by
    /// `extra`: a parameter the struct flattens.
    fn impl_flat(
        &self,
        trait_path: &TokenStream,
        bound: &TokenStream,
        flat: &[&Ident],
        extra: &TokenStream,
    ) -> TokenStream {
        let (mut generics, ty) = self.bounded(Some(bound));
        for param in generics.type_params_mut() {
            if flat.contains(&&param.ident) {
                param.bounds.push(syn::parse_quote!(#extra));
            }
        }
        let (impl_generics, _, where_clause) = generics.split_for_impl();
        quote!(impl #impl_generics #trait_path for #ty #where_clause)
    }

    /// [`impl_for`](Self::impl_for) with one more predicate in the where clause (`predicate`:
    /// `for<'p> Proxy: TryFrom<&'p Self::ty()>`, as tokens), when the type has parameters.
    fn impl_where(
        &self,
        trait_path: &TokenStream,
        bound: Option<&TokenStream>,
        predicate: Option<&TokenStream>,
    ) -> TokenStream {
        let (mut generics, ty) = self.bounded(bound);
        if let Some(predicate) = predicate.filter(|_| self.is_generic()) {
            let predicate: syn::WherePredicate = syn::parse_quote!(#predicate);
            generics.make_where_clause().predicates.push(predicate);
        }
        let (impl_generics, _, where_clause) = generics.split_for_impl();
        quote!(impl #impl_generics #trait_path for #ty #where_clause)
    }

    /// The header of the `Schema` impl: its parameters `SchemaFields`, as the check and the
    /// trigger list walk into them.
    fn schema_impl(&self) -> TokenStream {
        let core = core();
        self.impl_for(
            &quote!(#core::schema::Schema),
            Some(&quote!(#core::schema::SchemaFields)),
        )
    }

    /// The header of an inherent impl: `impl<T> Name<T> where ..`.
    fn inherent(&self) -> TokenStream {
        let (generics, ty) = self.bounded(None);
        let (impl_generics, _, where_clause) = generics.split_for_impl();
        quote!(impl #impl_generics #ty #where_clause)
    }

    /// The parameters and where clause a function nested in an impl repeats (it sees none of
    /// the impl's), each type parameter bounded by `bound`: `(<T: Bound>, where ..)`.
    fn fn_generics(&self, bound: &TokenStream) -> (TokenStream, TokenStream) {
        let (generics, _) = self.bounded(Some(bound));
        let (impl_generics, _, where_clause) = generics.split_for_impl();
        (quote!(#impl_generics), quote!(#where_clause))
    }

    fn bounded(&self, bound: Option<&TokenStream>) -> (Generics, TokenStream) {
        let mut generics = self.generics.clone();
        if let Some(bound) = bound {
            for param in generics.type_params_mut() {
                param.bounds.push(syn::parse_quote!(#bound));
            }
        }
        (generics, self.ty())
    }
}
