//! The proc-macros of the `bedrock_addon` crate family.
//!
//! A proc-macro crate exports only its macros, so the three items here are derives at the crate
//! root. `#[derive(Schema)]` emits the impls a typed document struct's `#[schema(..)]` attributes
//! state; it is reached through `bedrock_addon_core::schema`. `#[derive(Json)]` validates a
//! type's JSON attributes and emits its writer (`ToJson`) and its wire shape (`Described`),
//! which `Schema` and `Components` emit too. `#[derive(Components)]`: on a
//! family's component enum it emits a
//! `Component` impl per variant type, `From<T>` for the enum and the sorted component table
//! the version-chain machinery looks components up in. What it emits names items of four
//! modules of `bedrock_addon_core`: `document`, `versioning`, `version` and `molang` (the
//! Molang walk, `MolangFields` and `MolangVisitor`), and of `bedrock_addon_json`: `Value`, the
//! payload of the `unknown` and `dynamic` variants, and the writer and descriptor items every
//! derive emits. A type that derives only `Json` names `bedrock_addon_json` alone. `bedrock_addon` derives its own component enums with it and
//! does not re-export it: users depend on `bedrock_addon`.
//!
//! Modules: none are public. Each derive reads its input once into one model (`ir`, built by
//! `parse`), holds it to the derive's rules in one pass (`validate`), and emits from it
//! (`emit`). Features: none.
//!
//! The README lists the attributes and has a compiled example of a family's component enum.

#![cfg_attr(docsrs, feature(doc_cfg))]

/// The crate exports its derive macros and nothing else; no type resolves at the root.
///
/// ```compile_fail,E0432
/// use bedrock_addon_derive::Component;
/// ```
/// ```compile_fail,E0432
/// use bedrock_addon_derive::ComponentTable;
/// ```
#[cfg(doctest)]
struct NoItemAtTheRoot;

/// Compiles the README's code blocks as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

mod emit;
mod ir;
mod parse;
mod rename;
mod validate;

use proc_macro::TokenStream;
use syn::{DeriveInput, parse_macro_input};

use crate::ir::Mode;

/// The expansion of the derive `mode` on `input`: the model of the item, read once, held to
/// every rule of the mode, then what the mode emits from it.
fn expand(input: &DeriveInput, mode: Mode) -> syn::Result<proc_macro2::TokenStream> {
    let item = parse::item(input, mode)?;
    validate::validate(&item, mode)?;
    Ok(emit::emit(&item, mode))
}

/// Derives the component machinery of a family's component enum.
///
/// The enum has one variant per typed component, each holding the component type
/// (`Friction(Friction)`), plus optionally the family's `Custom(CustomComponent)`,
/// `Unknown(Value)` and, for entities, `Dynamic(Value)` variants. The derive emits:
///
/// - `impl ComponentSet for <Enum>`, whose `name` is the JSON key of a typed variant and
///   `None` for the `custom`, `unknown` and `dynamic` ones;
/// - per typed variant, `impl Component for <Type> { type Set = <Enum>; const NAME = "…"; }`
///   with the conversions between the type and its variant (`from_set`, `from_set_mut`,
///   `try_from_set`, `into_set`), so `map.get::<Friction>()`, `get_mut`, `insert` and
///   `remove` work on the entry keyed `"minecraft:friction"`;
/// - per typed variant, `impl From<Type> for <Enum>`, so a map can be built with
///   `ComponentMap::from_iter([Friction(0.4).into(), LightEmission(15).into()])`;
/// - `<Enum>::TABLE: &'static ComponentTable<F>` (hidden): one `ComponentMeta` per typed
///   component and per dynamic key, sorted by name at expansion time so it can be
///   binary-searched; the family's `Family::components()` returns it;
/// - `impl MolangFields for <Enum>` (hidden trait of `molang`): the Molang walk forwards to the
///   types of the variants marked `molang` and does nothing for the others, so a
///   `ComponentMap<Enum>` takes part in a version struct's walk.
///
/// The `custom` and `unknown` variants get no impl and no table row. Their payloads, and the
/// `dynamic` one's, must be the types the version-chain model gives them: `CustomComponent`
/// for `custom`, `json::Value` for `unknown` and `dynamic`; another type is a type error at the
/// payload.
///
/// An older version's enum (`vX::Component`) shares its component types with the newest one,
/// which already owns their `Component` impls; `#[component(from_only)]` derives only the
/// `From` impls and the `Described` impl for it (no `family`, no variant attributes, no table,
/// no `MolangFields`: a version struct that holds such an enum implements its walk by hand; no
/// `ToJson`: an older version's enum is read and upgraded, never written).
///
/// # Enum attributes
///
/// `#[component(...)]` on the enum; each key at most once.
///
/// | Key | Value | Meaning |
/// | --- | --- | --- |
/// | `family` | a type | The family `F` of `ComponentTable<F>`. Required, except with `from_only`, which forbids it. |
/// | `custom` | a variant | The custom-component variant: no impl, no table row. |
/// | `unknown` | a variant | The variant for keys no table knows: no impl, no table row. |
/// | `dynamic` | a variant | The entity variant for keys vanilla parses at runtime: each `#[component(...)]` on it is one table row with no Rust type. |
/// | `from_only` | (flag) | Emit `From<Type> for <Enum>` per typed variant, with the payload type checks of the `custom`, `unknown` and `dynamic` variants, and nothing of the table. |
/// | `write_with` | a function path | The enum's `ToJson` writes each typed variant as `path(component)` instead of through the variant's own `ToJson` (biome's null-stripping writer). |
/// | `versioned` | a generic function path | The goal parse by version, `fn<T: GoalMeta>(JsonSlice, FormatVersion, &LoadContext, &mut Diagnostics) -> Option<Enum>`: each `goal` row puts `path::<T>` in `VERSIONED`. Required by a `goal` row. |
/// | `typed_table` | a function path (a name in scope, or `crate::`/`::`) | `fn(&str) -> Option<Option<FormatVersion>>`, the generated game table's typed version of a key (`None`: the table does not list it): emit a test that holds every row's `typed` to it. |
/// | `triggers` | (flag) | Emit `triggers()`: `(key, member)` of every trigger member, from each payload's `Schema::trigger_members` and each row's `triggers = [..]`, sorted. |
///
/// # Component attributes
///
/// `#[component(...)]` on a typed variant (the keys may be spread over several attributes, each
/// key at most once), and each `#[component(...)]` on the `dynamic` variant. The keys up to
/// `molang` are the fields of `ComponentMeta`, one to one:
///
/// | Key | Value | `ComponentMeta` field | When absent |
/// | --- | --- | --- | --- |
/// | `name` | `"minecraft:friction"` | `name`, and `Component::NAME` | error |
/// | `released` | `"1.19.20"` | `released`: the first format version that may use it | `None`: never released |
/// | `deprecated_since` | `"1.20.20"` | `deprecated_since` | `None` |
/// | `deprecated_message` | `"…"` | `deprecated_message`: the family's own text | `None`: the generic text |
/// | `supersedes` | `"minecraft:foil"` | `supersedes` | `None` |
/// | `requires` | `[expr, …]`, each a `LoadRequirement` | `requires`: unlocks it before `released` | `[]`: no gate |
/// | `area` | `Public`, `Vanilla` or `Internal` | `area` | `Public` |
/// | `fields` | `[{ name = "a.b", since_engine = "1.21.0" }, …]` | `fields` (`FieldMeta`) | `[]` |
/// | `parse` | a function path | `parse`: reads the component's JSON slice | error |
/// | `molang` | (flag) | not in `ComponentMeta`: the type implements `MolangFields`, and the enum's walk forwards to it | the variant holds no Molang |
/// | `typed` | `"1.26.30"` | not in `ComponentMeta`: `SCHEMA_ROWS` `typed`, `typed_since(key)`, and a goal's `GoalMeta::TYPED` | `None` |
/// | `shorthand` | `scalar` | `SCHEMA_ROWS` `shorthand`: a bare scalar stands for the component's one value | `None` |
/// | `goal` | (flag) | `SCHEMA_ROWS` `goal`; emits `impl GoalMeta for <Type>` (`TYPED` from `typed`, `priority()` from the goal's `fallback`), its `VERSIONED` entry and its `visit_goals` line (the key, `typed` and the type, to a `schema::GoalVisitor`); needs `typed` and the enum's `versioned` | not a goal |
/// | `triggers` | `["member", …]` | `SCHEMA_ROWS` `triggers`: trigger members the payload does not list (an untyped row's) | `[]` |
///
/// `molang`, `goal` and `shorthand` are a typed variant's keys only: on a `dynamic` row (JSON,
/// no typed fields) they are an error, and so is `molang` in a `from_only` enum, which takes
/// none of the enum keys after `from_only` either.
///
/// With `family` and not `from_only`, the enum also gets `SCHEMA_ROWS` (one
/// `schema::ComponentRow` per row, sorted by name), `schema_row(key)` and `typed_since(key)`. A
/// goal row's `priority` fallback is checked at compile time: a goal struct whose `priority`
/// has no `fallback = <integer>` fails the build.
///
/// Versions are `"major.minor.patch"` literals of decimal digits, checked at expansion time. A
/// missing required key, an unknown or repeated key, a malformed version, a variant that is
/// not `Name(Type)`, a component name used twice and a target that is not an enum are errors
/// at the offending tokens. A non-enum target stops the derive at once; for an enum, the
/// errors found in the enum's attributes and in its variants are collected and reported in
/// one go.
///
/// # Example
///
/// ```
/// # use std::convert::Infallible;
/// # use bedrock_addon_core::diagnostic::Diagnostics;
/// # use bedrock_addon_json::JsonSlice;
/// # use bedrock_addon_core::load::LoadContext;
/// # use bedrock_addon_core::version::FormatVersion;
/// # use bedrock_addon_core::versioning::{
/// #     ComponentTable, Family, Loaded, NoStable, UpgradeCx, VersionChain,
/// # };
/// use bedrock_addon_core::document::{Component, CustomComponent};
/// use bedrock_addon_json::Value;
/// use bedrock_addon_core::versioning::{ContextArea, ConvertMode};
/// use bedrock_addon_derive::{Components, Json};
///
/// // A payload writes and describes itself: the enum's writer and descriptor name it.
/// #[derive(Json)]
/// #[schema(transparent)]
/// pub struct Friction(pub f32);
/// #[derive(Json)]
/// #[schema(transparent)]
/// pub struct Glint(pub bool);
///
/// #[derive(Components)]
/// #[component(family = Item, custom = Custom, unknown = Unknown)]
/// pub enum ItemComponent {
///     #[component(name = "minecraft:friction", released = "1.19.20", parse = parse_friction)]
///     Friction(Friction),
///     #[component(name = "minecraft:glint", supersedes = "minecraft:foil", area = Vanilla, parse = parse_glint)]
///     Glint(Glint),
///     Custom(CustomComponent),
///     Unknown(Value),
/// }
///
/// fn parse_friction(_: JsonSlice<'_>, _: ConvertMode, _: &LoadContext, _: &mut Diagnostics) -> Option<ItemComponent> {
///     Some(Friction(0.4).into())
/// }
/// fn parse_glint(_: JsonSlice<'_>, _: ConvertMode, _: &LoadContext, _: &mut Diagnostics) -> Option<ItemComponent> {
///     Some(Glint(true).into())
/// }
/// # pub struct Item;
/// # pub enum ItemHistory {}
/// # impl VersionChain<Item> for ItemHistory {
/// #     const VERSIONS: &'static [FormatVersion] = &[];
/// #     fn parse(_: JsonSlice<'_>, _: FormatVersion, _: &LoadContext, _: &mut Diagnostics) -> Option<Self> { None }
/// #     fn upgrade_to_end(self, _: &mut UpgradeCx<'_>) -> Loaded<Item> { match self {} }
/// # }
/// impl Family for Item {
///     // …
/// #   const NAME: &'static str = "item";
/// #   const PAYLOAD_KEY: &'static str = "minecraft:item";
/// #   const FLOOR: FormatVersion = FormatVersion { major: 1, minor: 10, patch: 0 };
/// #   type Latest = NoStable;
/// #   type Beta = Infallible;
///     type Component = ItemComponent;
/// #   type History = ItemHistory;
///     fn components() -> &'static ComponentTable<Self> {
///         ItemComponent::TABLE
///     }
/// }
///
/// assert_eq!(Friction::NAME, "minecraft:friction");
/// assert!(matches!(ItemComponent::from(Glint(true)), ItemComponent::Glint(_)));
///
/// let glint = Item::components().get("minecraft:glint").ok_or("no glint row")?;
/// assert_eq!(glint.supersedes, Some("minecraft:foil"));
/// assert_eq!(glint.area, ContextArea::Vanilla);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[proc_macro_derive(Components, attributes(component, schema))]
pub fn derive_components(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(&input, Mode::Components)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Derives the impls a typed document struct's attributes state; reached as
/// `bedrock_addon_core::schema::Schema`, beside the trait of the same name.
///
/// It reads the keys of `#[schema(..)]`: those of the JSON shape (`default`, `rename`,
/// `rename_all`, `transparent`, `flatten`, `skip`, `skip_read`, `skip_write`, `skip_write_if`,
/// `omit_empty`, `via`, `write_with`, `untagged`, `tag`, ..) and the add-on's (the versions,
/// the bounds, the Molang walk, the rules of the read, ..), and emits impls only, never the
/// item:
///
/// - on a struct: `impl Schema` (`check`, each field's bounds as one
///   range graded by the slice through `SchemaCx` (cross-field ones last), then its
///   `multiple_of` step for a value inside the range, graded alike, then the walk into every
///   field;
///   `trigger_members`); `impl MolangFields` (a Molang field under the walk's default spec or
///   its `molang`, every other field nested, under its `molang` as the nested
///   walk's default spec if it has one); `impl Default` when no field is required, with a
///   `#[cfg(test)]` test beside it that the default is the value `{}` reads (but for a
///   transparent newtype) and reads back unchanged from what the writer makes of it (the
///   test's module reaches the struct through `super::`, so a struct declared inside a
///   function body does not compile in a test build: declare it at module level); an accessor
///   `fn x(&self) -> T` (not the game's getter `getter` names) per `Option` field
///   with a `fallback` (`-> &str` for a text fallback, the two ends a range resolves
///   to for a pair `(low, high)`); `impl FromJson` (core's
///   `schema::FromJson`: the object, then each member in file order by its JSON name, through
///   the field type's `FromJson` or its `read_with`, an absent one by its declaration,
///   a failed one by the reading, the unknown ones by `unknown`, an `extra: Extra` or
///   `UnknownMembers` field and the reading) and the hidden `derive_support::Fields` (the same read
///   from an object it shares with a struct that flattens it); a transparent newtype reads as
///   its field;
/// - on a unit-only enum: `ALL` (none with `order = "game"`, where the enum states
///   its own in the game's order and a compile-time check holds it to every variant once),
///   `NAMES` and `EXPECTED` (in declaration order either way), `name`, `from_name`,
///   `parse_name`, `Display`, empty `Schema` and `MolangFields` impls, and `impl FromJson` by
///   name;
/// - on an untagged enum (`#[schema(untagged)]`) whose variants are units, newtypes or struct
///   variants: `impl Schema` (`check` and the Molang walk of the active
///   variant's fields at the enum's own path, a newtype's value as the enum's; every
///   variant's trigger members, a shared one once), `impl MolangFields`, and `impl FromJson`
///   (the arm the reader
///   chooses: an object by its keys, an array the first list arm, a scalar the first arm its
///   profile takes). No `Default` and no getters: no variant is the default one;
/// - on an internally tagged enum (`#[schema(tag = "type")]`) and an externally tagged one
///   (any other enum with data: `{"name": payload}`, a unit variant its name): the same impls
///   as an untagged one (an externally tagged variant's fields one key down, under its name),
///   and `impl FromJson` by the tag member or the one key.
///
/// A field is required (plain `T`), filled on read (plain `T` with `default = x`, the
/// value in the field's own type) or optional (`Option<T>`, with or without
/// `fallback`). What the derive refuses at compile time: `default` on an
/// `Option` or on the container, `fallback` on a plain field, a bound that is neither a number
/// nor another field's name (or names the field itself, or a field that does not exist, or
/// doubles a side), a `multiple_of` that is not a positive number literal, a stored key whose
/// value is not a string literal, a version that is not `major.minor.patch`, an `unknown` that
/// is not `keep`, `report`, `reject`, `ignore`, `component` or `silent`, a key on the wrong item (a field's key on the
/// container, an enum's key on a field or a struct, `unknown` on a string enum, any key on a
/// variant or a `skip` field), `foreign_event` off an
/// `EventTrigger`, `molang` on a plain value (a number, `bool` or string) or beside
/// `molang_with`, `read_with` on a flattened field or an `UnknownMembers` one, generics, a tuple
/// struct that is not transparent, a variant of several unnamed fields, an internally tagged
/// newtype variant around a plain value, an add-on key on a variant of an enum with data
/// other than `unknown`, and `unknown` on one that is not a struct variant. A key of neither
/// set, one written with a path (`min`) and a shape key out of its place (`skip` on a
/// struct, `transparent` on a field) are errors at the key; so are `via` beside `write_with`
/// and `omit_empty` beside `skip_write_if`.
///
/// The emitted paths are `::bedrock_addon_core::…` for the add-on items and
/// `::bedrock_addon_json::…` for the writer and the descriptors, so the user crate depends on
/// both.
///
/// ```
/// use bedrock_addon_core::schema::Schema;
/// use bedrock_addon_json::descriptor::Described;
///
/// #[derive(Clone, Debug, PartialEq, Schema)]
/// pub struct BreakDoor {
///     #[schema(fallback = 0)]
///     pub priority: Option<i32>,
///     #[schema(fallback = 1.0, min = 0.0)]
///     pub speed: Option<f32>,
/// }
///
/// let door = BreakDoor::default();
/// assert_eq!((door.priority, door.priority()), (None, 0));
/// assert_eq!(door.speed(), 1.0);
/// assert_eq!(<BreakDoor as Described>::DESCRIPTOR.fields()[1].name, "speed");
/// ```
#[proc_macro_derive(Schema, attributes(schema))]
pub fn derive_schema(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(&input, Mode::Schema)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Derives `MolangFields` alone: the walk of a type's Molang values, for a type whose reader and
/// writer are its own (a hand `FromJson`, a `Json` derive) and that holds Molang in its fields.
///
/// It walks as `Schema` does and reads the same JSON-shape keys `Json` does (`rename`,
/// `flatten`, `skip`, `transparent`, `untagged`, `tag`, ..): each field by its JSON key, a
/// Molang slot under the walk's default spec and any other type through its own
/// `MolangFields`; an externally tagged variant's fields one key down, under its name. It reads
/// no add-on key: a type that sets a spec or a hand walk derives `Schema`. Reached as
/// `bedrock_addon_core::molang::MolangFields`, beside the trait of the same name.
///
/// ```
/// use bedrock_addon_core::molang::{Molang, MolangFields};
///
/// #[derive(MolangFields)]
/// pub struct Wait {
///     pub seconds: Molang,
///     pub label: Option<String>,
/// }
/// ```
#[proc_macro_derive(MolangFields, attributes(schema))]
pub fn derive_molang_fields(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(&input, Mode::Molang)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Validates a type's JSON attributes and emits its writer (`ToJson`) and its wire shape
/// (`Described`). A type with a lifetime parameter (a view that borrows what it writes) gets
/// the writer alone: a `Descriptor` names only `'static` types.
///
/// It is the derive the JSON traits are emitted by (a writer and a description of the shape
/// today, a reader to come, from the same model `Schema` reads), held to the rules of the JSON
/// shape alone. It reads the shape's keys of `#[schema(..)]` (`rename`, `rename_all`, `default`,
/// `skip`, `skip_read`, `skip_write`, `skip_write_if`, `omit_empty`, `flatten`, `via`,
/// `write_with`, `transparent`, `untagged`, `tag`, ..) and the add-on keys the JSON shape
/// states: `fallback`, the bounds `min`, `max`, `above` and `below`, `multiple_of`, `min_len`
/// and `max_len`, each held to the placement and value rules `Schema` holds it to.
///
/// Every other add-on key (versions, Molang, the unknown-member rule, the getters, ..) is
/// refused at the key, naming `Schema`, the derive that reads it.
///
/// The emitted paths are `::bedrock_addon_json::…` only, so the user crate depends on
/// `bedrock_addon_json` and nothing else; with its `derive` feature the macro is reached as
/// `bedrock_addon_json::Json`.
///
/// ```
/// use bedrock_addon_derive::Json;
///
/// #[derive(Json)]
/// pub struct Range {
///     #[schema(min = 0)]
///     pub low: Option<i32>,
///     #[schema(rename = "max", omit_empty)]
///     pub high: Vec<i32>,
/// }
/// ```
#[proc_macro_derive(Json, attributes(schema))]
pub fn derive_json(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(&input, Mode::Json)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
