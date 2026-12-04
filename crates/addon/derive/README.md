# bedrock_addon_derive

The proc-macros of the `bedrock_addon` crate family. `#[derive(Components)]` on a family's component enum emits a `Component` impl per variant type, `From<T>` for the enum, and the sorted static component table the version-chain machinery looks components up in. `#[derive(Schema)]` on a typed document struct or string enum emits the impls its `#[schema(..)]` attributes state; it is reached as `bedrock_addon_core::schema::Schema`. `#[derive(Json)]` reads the same `#[schema(..)]` attributes, holds the JSON-level ones (the keys of the shape and `fallback`, the bounds, `multiple_of`, `min_len`, `max_len`) to the rules `Schema` holds them to, refuses every other add-on key naming `Schema`, and emits the type's writer (`ToJson`) and wire shape (`Described`), which `Schema` and `Components` emit too (a type with a lifetime parameter, a view that borrows what it writes, gets the writer alone). The emitted code names `::bedrock_addon_json::…` for the writer, the descriptors and `Value`, and `::bedrock_addon_core::…` for everything add-on (a crate that derives only `Json` needs `bedrock_addon_json` alone, with its `derive` feature for the macro). `#[derive(MolangFields)]` emits the Molang walk alone, as `Schema` emits it, for a type with its own reader that holds Molang in its fields; it reads the keys `Json` reads (`skip`, `flatten`, `transparent`, `untagged`, `tag`, `via`, ..) and no add-on key. Users never depend on this crate directly: `bedrock_addon` derives its own types with it and does not re-export it.

## Installation

The crate uses edition 2024 and needs Rust 1.98 or newer. Depend on `bedrock_addon` instead.

```toml
[dependencies]
bedrock_addon = { git = "https://github.com/bedrock-crustaceans/bedrock-rs.git" }
```

## Features

| Feature | Contents | Implies |
| --- | --- | --- |
| (always) | `#[derive(Components)]`, `#[derive(Schema)]`, `#[derive(Json)]` | |

## What the derive emits

For an enum with one variant per typed component (`Friction(Friction)`), plus optionally the family's `Custom(CustomComponent)`, `Unknown(Value)` and, for entities, `Dynamic(Value)` variants:

- `impl ComponentSet for <Enum>`, whose `name` is the JSON key of a typed variant and `None` for the `custom`, `unknown` and `dynamic` ones;
- per typed variant, `impl Component for <Type>` with `Set = <Enum>`, `NAME` = the JSON key and the conversions between the type and its variant (`from_set`, `from_set_mut`, `try_from_set`, `into_set`), so `map.get::<Friction>()`, `get_mut`, `insert` and `remove` work on the entry keyed `"minecraft:friction"`;
- per typed variant, `impl From<Type> for <Enum>`, so `ComponentMap::from_iter([Friction(0.4).into(), LightEmission(15).into()])` builds a map;
- `<Enum>::TABLE: &'static ComponentTable<F>` (hidden): one `ComponentMeta` per typed component and per dynamic key, sorted by name at expansion time so it can be binary-searched; the family's `Family::components()` returns it;
- `impl MolangFields for <Enum>` (hidden trait of `molang`): the Molang walk, which collects each Molang field for the version pass and the compile check, forwards to the types of the variants marked `molang` and does nothing for the others, so `ComponentMap<Enum>` (which forwards to each typed entry below its key) takes part in a version struct's walk.

The `custom` and `unknown` variants get no impl and no table row. Their payloads, and the `dynamic` one's, must be `CustomComponent` (`custom`) and `json::Value` (`unknown`, `dynamic`); another type is a type error at the payload.

An older version's enum (`vX::Component`) shares its component types with the newest one, which already owns their `Component` impls; `#[component(from_only)]` derives only the `From` impls and the `Described` impl for it (no `family`, no variant attributes, no table, no `MolangFields`: a version struct that holds such an enum implements its walk by hand; no `ToJson`: an older version's enum is read and upgraded, never written).

## Attributes

On the enum, `#[component(...)]`, each key at most once:

| Key | Value | Meaning |
| --- | --- | --- |
| `family` | a type | The family `F` of `ComponentTable<F>`. Required, except with `from_only`, which forbids it. |
| `custom` | a variant | The custom-component variant: no impl, no table row. |
| `unknown` | a variant | The variant for keys no table knows: no impl, no table row. |
| `dynamic` | a variant | The entity variant for keys vanilla parses at runtime: each `#[component(...)]` on it is one table row with no Rust type. |
| `from_only` | (flag) | Emit `From<Type> for <Enum>` per typed variant, with the payload type checks of the `custom`, `unknown` and `dynamic` variants, and nothing of the table. |
| `write` | (flag) | Emit `write_component(&self)`, the write dispatch: each typed variant through `versioning::write_payload`, the custom one as its parameters, the unknown and dynamic ones as written. |
| `write_with` | a function path | The write dispatch with `path(component)` for each typed variant instead (biome's null-stripping writer). One of `write` and `write_with`. |
| `versioned` | a generic function path | The goal parse by version, `fn<T: GoalMeta>(JsonSlice, FormatVersion, &LoadContext, &mut Diagnostics) -> Option<Enum>`: each `goal` row puts `path::<T>` in `VERSIONED`. Required by a `goal` row. |
| `typed_table` | a function path (a name in scope, or `crate::`/`::`) | `fn(&str) -> Option<Option<FormatVersion>>`, the generated game table's typed version of a key (`None`: the table does not list it): emit a test that holds every row's `typed` to it. |
| `triggers` | (flag) | Emit `triggers()`: `(key, member)` of every trigger member, from each payload's `Schema::trigger_members` and each row's `triggers = [..]`, sorted. |

On a typed variant (the keys may be spread over several attributes, each key at most once), and on each `#[component(...)]` of the `dynamic` variant; the keys up to `molang` are the fields of `ComponentMeta`, one to one:

| Key | Value | `ComponentMeta` field | When absent |
| --- | --- | --- | --- |
| `name` | `"minecraft:friction"` | `name`, and `Component::NAME` | error |
| `released` | `"1.19.20"` | `released`: the first format version that may use it | `None`: never released |
| `deprecated_since` | `"1.20.20"` | `deprecated_since` | `None` |
| `deprecated_message` | `"…"` | `deprecated_message`: the family's own text | `None`: the generic text |
| `supersedes` | `"minecraft:foil"` | `supersedes` | `None` |
| `requires` | `[expr, …]`, each a `LoadRequirement` | `requires`: unlocks it before `released` | `[]`: no gate |
| `area` | `Public`, `Vanilla` or `Internal` | `area` | `Public` |
| `fields` | `[{ name = "a.b", since_engine = "1.21.0" }, …]` | `fields` (`FieldMeta`) | `[]` |
| `parse` | a function path | `parse`: reads the component's JSON slice | error |
| `molang` | (flag) | not in `ComponentMeta`: the type implements `MolangFields`, and the enum's walk forwards to it | the variant holds no Molang |
| `typed` | `"1.26.30"` | not in `ComponentMeta`: `SCHEMA_ROWS` `typed`, `typed_since(key)`, and a goal's `GoalMeta::TYPED` | `None` |
| `shorthand` | `scalar` | `SCHEMA_ROWS` `shorthand`: a bare scalar stands for the component's one value | `None` |
| `goal` | (flag) | `SCHEMA_ROWS` `goal`; emits `impl GoalMeta for <Type>` (`TYPED` from `typed`, `priority()` from the goal's `fallback`) and its `VERSIONED` entry; needs `typed` and the enum's `versioned` | not a goal |
| `triggers` | `["member", …]` | `SCHEMA_ROWS` `triggers`: trigger members the payload does not list (an untyped row's) | `[]` |

`molang`, `goal` and `shorthand` are a typed variant's keys only: on a `dynamic` row (JSON, no typed fields) they are an error, and so is `molang` in a `from_only` enum, which takes none of the enum keys after `from_only` either.

With `family` and not `from_only`, the enum also gets `SCHEMA_ROWS` (one `schema::ComponentRow` per row, sorted by name), `schema_row(key)` and `typed_since(key)`. A goal row's `priority` fallback is checked at compile time: a goal struct whose `priority` has no `fallback = <integer>` fails the build.

Versions are `"major.minor.patch"` literals of decimal digits, checked at expansion time. A missing required key, an unknown or repeated key, a malformed version, a variant that is not `Name(Type)`, a component name used twice and a target that is not an enum are errors at the offending tokens. A non-enum target stops the derive at once; for an enum, the errors found in the enum's attributes and in its variants are collected and reported in one go.

## Keys of `#[schema(..)]`

A family declares its document as structs and enums with `#[derive(Schema)]` (or `#[derive(Json)]` for plain JSON data) and `#[schema(..)]` keys; the derive writes each type's `FromJson`, which reads it member by member, tells every finding to the `Read` (graded by its `Reading`, ordered by its `Profile`) and recovers per member. The entry points are `versioning::read_payload` / `read_payload_with` (a versioned payload), `versioning::read_component` / `read_component_with` (a component), `schema::read_document` (a root under a `Read` the family builds) and `schema::read_value` (a value alone). Hand code takes three shapes only: a leaf's `FromJson` impl, a field's `read_with` (or `read_beside`) function, and a rule (`rule`, `check_with`, `after_read`, `after_members`, `guard`); a key the derive cannot honour where it is written is a compile error. `crates/addon/core/src/schema/from_json/tests.rs` has the reader's unit tests, one per behaviour; `src/parse/attr.rs` here parses every key.

The keys of the JSON shape are `default`, `rename`, `rename_all` (`camelCase`, `snake_case`, `lowercase` or `UPPERCASE`), `alias`, `transparent`, `flatten`, `skip`, `skip_read`, `skip_write`, `skip_write_if` (a function path), `omit_empty` (a field left out when empty: a `Vec`, a map, a set, or any type with `is_empty(&self) -> bool`), `via` (the type the value reads and writes through), `write_with` (a function path), `untagged`, `tag`, `content` and `deny_unknown_fields`. The add-on's keys, each a bare name inside `#[schema(..)]`:

| Key | Value | Meaning |
| --- | --- | --- |
| `since_format` | `"1.21.60"` | the format version from which the member is read; in a document below it the member is an unknown one |
| `since_engine` | `"1.20.0"` | the engine version from which the member is read, judged by a validating check (an error below it on the game's own engine, an information in a pack whose `min_engine_version` is below it); the read reads it whatever the engine |
| `until_engine` | `"1.26.45"` | from this engine on the member is gone: an error in a validating check on the game's own engine |
| `unknown` | `"keep"`, `"report"`, `"reject"`, `"ignore"`, `"component"` or `"silent"` | on a field or a container: what an unknown member is where this struct differs from the slice's rule |
| `quiet` | `"a b"`, member names | on a struct: unknown members kept and told nothing of |
| `fallback` | an expression | on an `Option` field: the value absence stands for; the getter returns it, and it is never written into the data |
| `min`, `max`, `above`, `below` | a number, or the name of another field | the value is `>= min`, `<= max`, `> above`, `< below` |
| `min_len`, `max_len` | a whole number | the bounds of a list, array or map |
| `multiple_of` | a positive number | the value is a multiple of it, checked after the range as `value % n == 0.0` in `f64` |
| `low_code`, `high_code` | a `Code` expression | the code a broken bound is told under |
| `kept` | (marker) | a broken bound is a kept error |
| `keys` | a `schema::Keys` path | on a map keyed by `String` |
| `molang` | a `MolangFieldSpec` path | on a field: its spec where it is not the family's default; on a struct: the default spec of the walk below it |
| `molang_with` | a function path | a hand-written Molang walk of the field, or of the whole struct |
| `read_with` | a function path, `fn(&Node, &mut Read) -> Option<T>` | the field's read in place of its type's `FromJson` |
| `absent_with` | a function path, `fn(&Node, &mut Read) -> Option<T>` given the object | an `Option` field's value when the object lacks the member, or holds a `null` the reading takes for absence (asked in its place in a declared-order read, after the members in a file-order one) |
| `reads_absent` | (marker) | on a field: a member the object lacks is read all the same, by the field's type or `read_with`, at a node that knows it is absent (`Node::is_absent`), as jsoncpp's `operator[]` gives `null`; where it is declared in a declared-order read, after the members in a file-order one. Not beside `absent_with` or `read_beside` |
| `read_beside` | a function path, `fn(&Node, &Node, &mut Read) -> Option<T>` (the member, its object, the read) | on a struct's field: `read_with` for a member whose read follows its siblings |
| `members` | `["a", "b"]`, member names | on a field with a `default` or an `Option`: the field is fed by these members of its object (its type's `FromMembers`, or its `read_with`), read once, where the first of them is |
| `scope` | (marker) | on a field: once read (or found absent in a declared-order read), its value is in scope under its JSON name for the rest of the struct's read (`Read::scope`) |
| `ends` | (marker) | on a field: a member that fails, or a required one told missing where a declared-order read asks for it, ends its struct's read there; the struct fails and nothing after it is read or told |
| `era` | `era(RANGE, wrong_type = CODE, missing = CODE, invalid = CODE, molang = SPEC)`, `RANGE` a `schema::VersionRange` of format versions; repeatable | on a field: the codes and Molang spec that hold in a document whose format is in the range, in place of the field's own |
| `check_with` | a function path, `fn(&mut T, &mut SchemaCx)` | the field's check |
| `rule` | a function path, `fn(&mut Self, &mut SchemaCx)` | on a struct: a rule across its fields at the check |
| `after_members` | a function path, `fn(&mut Self, &Node, &mut Read)` | on a struct with an object: `after_read` run on the value the members built, before the unknown members a profile tells after them |
| `unknown_with` | a function path, `fn(&str, &Node, &mut Read) -> UnknownRule` | on a struct with an object: the rule each unknown member is told and kept by, from its name, in place of `unknown` |
| `after_read` | a function path, `fn(&mut Self, &Node, &mut Read)` | on a struct or a tagged enum (internally or externally): a rule at the read, with the object as written |
| `guard` | a function path, `fn(&Node, &mut Read) -> bool` | on a field (before the member is read) or a struct (after the members, before the unknown ones): `false` ends the struct's read there |
| `tag_with` | a function path, `fn(&Node, &mut Read) -> Option<&'static str>` | on an internally tagged enum, or on an externally tagged one whose every variant holds a value (flattened into a struct, the variant a member of the struct's object): names the variant |
| `arity` | a `CodeDef<0>` path | on a tuple struct: an array of another length is told under the code after its elements and read on (else it is a wrong type) |
| `trigger` | (marker) | on a struct: it is an event trigger itself |
| `foreign_event` | (marker) | on an `EventTrigger` field: the trigger is another document's, left out of `trigger_members` |
| `required` | (marker) | on an `Option` field |
| `wrong_type`, `missing`, `invalid`, `negative` | a `CodeDef<0>` or `CodeDef<1>` path | the code a wrong type, a missing member, a refused value or a negative number is told under; a `CodeDef<1>` is fed the read's subject (`Read::subject`: the block, the file), and a read without one tells its own code |
| `finite` | (marker) | on a float field |
| `iterated` | (marker) | on a list field |
| `drop` | (marker) | on a list field: a failed element is left out alone |
| `if_kind` | (marker) | on an `Option` field: a member of another JSON kind than its type takes is absent, told nothing |
| `reads_null` | (marker) | on an `Option` field: a `null` is read as a value |
| `or_kept` | `"told"` or `"silent"` | on an `Option` field: a value that fails is kept as written |
| `string_only` | (marker) | on a string enum |
| `order` | `"game"` | on a string enum |
| `read_by`, `getter` | a string: names split at spaces (at least one, none twice), a name | the parts of the game that read the member and its getter, in the field's row; the read does not look at them |

A key is checked by name at compile time, typos included, and its value is read from the tokens by `#[derive(Schema)]`, which also checks each string value (a version, or one of the words). Every key is spelled bare: `#[schema(min = 0.0)]`, never with a path.

## `#[derive(Schema)]`

It reads the keys of `#[schema(..)]`: the JSON shape's (`default`, `rename`, `rename_all`, `transparent`, `flatten`, `skip`, `skip_read`, `skip_write`, `skip_write_if`, `omit_empty`, `via`, `write_with`, `untagged`, `tag`, ..) and the add-on's (the table under "Keys of `#[schema(..)]`"), and emits impls only, never the item:

- on a struct: `impl Schema` with `check` (the bounds `min`, `max`, `above`, `below`, one range and one finding per field, graded by the slice's `on_member_failure` through `SchemaCx`, cross-field ones after the rest; then the walk into every field) and `trigger_members` (every `EventTrigger` field without `foreign_event`, at any depth); `impl MolangFields` (a Molang field under the walk's default spec, or its `molang`; `molang_with` for a hand walk; every other field nested); `impl Default` when no field is required, with a `#[cfg(test)]` test beside it that the default is the value `{}` reads (but for a transparent newtype) and reads back unchanged from what the writer makes of it (the test's module reaches the struct through `super::`, so a struct declared inside a function body does not compile in a test build: declare it at module level); and an accessor per `Option` field with a `fallback`; its descriptor's fields and variants link `schema::Facts` as `ext` where a key states one (the engines, `since_format`, `unknown`, `foreign_event`, `read_by`, `getter` and the bounds that name another field);
- on a unit-only enum: `ALL`, `NAMES`, `EXPECTED` (the names listed), `name`, `from_name`, `parse_name`, `Display`, and empty `Schema` and `MolangFields` impls.

A field is required (plain `T`), filled on read (plain `T` with `default = x`, the value written in the field's own type) or optional (`Option<T>`, with or without `fallback`). The derive refuses at compile time what a struct leaves unsaid or says twice: `default` on an `Option` or on the container, `fallback` on a plain field, a bound that is not a number or another field's name, a stored key whose value is not a string literal, a version that is not `major.minor.patch`, an `unknown` rule that is not `keep`, `report`, `reject`, `ignore`, `component` or `silent`, a key on the wrong item (`unknown` on a string enum, any key on a `skip` field among them), `foreign_event` off an `EventTrigger`, `molang` off a Molang field, a key of neither set (a misspelt one), one written with a path.

```rust
use bedrock_addon_core::schema::Schema;

#[derive(Clone, Debug, PartialEq, Schema)]
pub struct BreakDoor {
    #[schema(fallback = 0)]
    pub priority: Option<i32>,
    #[schema(fallback = 1.0, min = 0.0)]
    pub speed: Option<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Schema)]
#[schema(rename_all = "snake_case")]
#[repr(u8)]
pub enum EquipmentSlot {
    Head,
    MainHand,
}

assert_eq!(BreakDoor::default().speed(), 1.0);
assert_eq!(EquipmentSlot::from_name("main_hand"), Some(EquipmentSlot::MainHand));
```

## Examples

A family's component enum and the `Family` impl that hands its table to the version-chain machinery:

```rust
use std::convert::Infallible;

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::document::{Component, ComponentMap, CustomComponent};
use bedrock_addon_json::{JsonSlice, Value};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{
    ComponentTable, ConvertMode, Family, Loaded, NoStable, UpgradeCx, VersionChain,
};
use bedrock_addon_derive::{Components, Json};

/// A component's payload writes and describes itself: the enum's writer and descriptor name it.
#[derive(Json)]
#[schema(transparent)]
pub struct Friction(pub f32);

#[derive(Components)]
#[component(family = Block, custom = Custom, unknown = Unknown)]
pub enum BlockComponent {
    #[component(name = "minecraft:friction", released = "1.19.20", parse = parse_friction)]
    Friction(Friction),
    Custom(CustomComponent),
    Unknown(Value),
}

fn parse_friction(
    _: JsonSlice<'_>,
    _: ConvertMode,
    _: &LoadContext,
    _: &mut Diagnostics,
) -> Option<BlockComponent> {
    Some(Friction(0.4).into())
}

pub struct Block;
pub enum BlockHistory {}

impl VersionChain<Block> for BlockHistory {
    const VERSIONS: &'static [FormatVersion] = &[];
    fn parse(_: JsonSlice<'_>, _: FormatVersion, _: &LoadContext, _: &mut Diagnostics) -> Option<Self> {
        None
    }
    fn upgrade_to_end(self, _: &mut UpgradeCx<'_>) -> Loaded<Block> {
        match self {}
    }
}

impl Family for Block {
    const NAME: &'static str = "block";
    const PAYLOAD_KEY: &'static str = "minecraft:block";
    const FLOOR: FormatVersion = FormatVersion { major: 1, minor: 10, patch: 0 };
    type Latest = NoStable;
    type Beta = Infallible;
    type Component = BlockComponent;
    type History = BlockHistory;
    fn components() -> &'static ComponentTable<Self> {
        BlockComponent::TABLE
    }
}

assert_eq!(Friction::NAME, "minecraft:friction");
assert_eq!(Block::components().0[0].name, "minecraft:friction");

let mut components: ComponentMap<BlockComponent> = ComponentMap::from_iter([Friction(0.4).into()]);
assert_eq!(components.get::<Friction>().map(|f| f.0), Some(0.4));
assert_eq!(components.insert(Friction(0.6)).map(|f| f.0), Some(0.4));
```

## Contributing

See [CONTRIBUTING.md](../../../CONTRIBUTING.md).

## License

Licensed under the **Apache License 2.0**; see [LICENSE](../../../LICENSE).
