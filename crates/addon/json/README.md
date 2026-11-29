# bedrock_addon_json

The JSON layer of the `bedrock_addon` crate family: the parser with the spans of its parts (`parse`, `from_str`, `from_str_jsonc`, `Span`), the path of a member in a document (`JsonPath`), the writer of typed values (`ToJson` and one `Writer` with a text and a `Value` backend), the wire shape of a type (`Described`, `Descriptor`), the table of members a document keeps beside its typed value (`Unknown`), the nesting limit (`MAX_JSON_DEPTH`) and the stack of a recursive walk. It knows no add-on concept: no pack, no format version, no diagnostic. Part of [bedrock-rs](https://github.com/bedrock-crustaceans/bedrock-rs).

**A public dependency of the family and of `bedrock_form`:** its `Value`, `JsonPath`, `ToJson` and `Span` appear in their public signatures. An add-on user reaches it as `bedrock_addon::json`; depend on it directly when you read or write JSON without the add-on crates.

## Installation

The crate uses edition 2024 and needs Rust 1.98 or newer.

```toml
[dependencies]
bedrock_addon_json = { git = "https://github.com/bedrock-crustaceans/bedrock-rs.git" }
```

## Contents

| Item | What |
| --- | --- |
| `ToJson` | a type that writes itself as events on a `Writer`: an object opened, a key, a scalar, the object closed; object-safe |
| `Writer` | one concrete writer: the position (for the path of a refusal), the depth (refused past `MAX_JSON_DEPTH`) and one backend. `Writer::text` lays the text out by a `WriteStyle`; `Writer::value` builds the `Value` that parsing that text gives, numbers with the same int / real tag |
| `write_text`, `to_text`, `to_text_with`, `to_value` | the entry points: a value appended to a buffer (nothing appended on failure), as a string (`to_text` in the default style with `Writing::REAL`, `to_text_with` in a given style by given settings), as a `Value` |
| `Writing`, `Floats`, `Unknowns` | the writer's settings: the form of an `f32` (`Real`, or `Whole` numbers as integers), what becomes of a struct's unknown members, whether a Molang bool is refused |
| `parse`, `from_str`, `from_str_jsonc`, `Span` | the text parser: a `Value` and the spans of its parts, or the `Fault` of the first syntax error; strict JSON or JSON with comments, nesting past `MAX_JSON_DEPTH` refused |
| `JsonSlice`, `Prepared` | a part of a file with its offset, and a file's bytes made ready to parse (BOM blanked, depth checked) |
| `Coerce`, `jsoncpp`, `lossy` | the integer coercions and readers of the game's JSON library, which accept what a strict parser refuses |
| `last_wins`, `first_wins`, `Winner` | the rules for a member written twice |
| `Unknown`, `Extra`, `UnknownMembers`, `Precedence` | the members a typed read does not take, kept by the path of their object and merged back into a written value |
| `compact_text` | a `Value` on one line |
| `JsonKey` | a map key: the member name it is written as |
| `EncodeError`, `Unrepresentable` | the one error of a write: what had no JSON form, at its `JsonPath` |
| `JsonPath`, `JsonPathSegment` | the breadcrumb of a member in a document; its display writes a key as an RFC 6901 token |
| `WriteStyle`, `Indent` | the layout of written text: two spaces and a trailing newline by default |
| `Described`, `descriptor` | the wire shape of a type as `'static` data (`Descriptor`): kind, fields and variants in order with their JSON names, constraints, and an `ext` link for what a crate family knows beyond the wire |
| `MAX_JSON_DEPTH`, `TooDeep` | the nesting limit every reader and writer of the crate family holds a text to (128 levels) |
| `ToJsonMembers`, `Members` (hidden) | what a derived writer calls: the members a value writes into an object its owner opened (a flattened field), and the unknown members written after the object's own, by the writing's rule |
| `stack` (hidden) | the stack switch the recursive walks of the crate family (the typed read, the writer) run under |
| `Value`, `Number`, `Object`, `JsonType`, `json!` | the untyped value: a number with the int / real tag of its token, an object with its members in insertion order (equal in any order), the value's JSON type, and the macro that builds one from JSON-like syntax |

`ToJson` and `Described` are implemented for the scalars, `String` and `str`, `Option`, `Vec`, slices, arrays, tuples, `Box`, `Arc`, `Cow<'static, _>`, `IndexMap`, `IndexSet`, `BTreeMap`, `BTreeSet`, `bytes::Bytes`, `PathBuf`, `uuid::Uuid` and `Value`. Not for `HashMap` or `HashSet`: their order is no order, so a written document would change from one run to the next.

## Features

| Feature | Contents |
| --- | --- |
| `molang` | `ToJson` and `Described` for the molang crate's JSON types (`MolangValueRepr`, `MolangSource`, `RawVersion`), `molang::ConstToken`, the token a Molang constant is written as (`1`, `0.1`), and molang's `JsonType` from this crate's |

## Dependencies and the build script

A typed value is written by a call per level of nesting; `Writer::write` gives each level the stack it needs on the thread that runs it: on every target but WebAssembly the crate depends on [`stacker`](https://crates.io/crates/stacker) for that, called in one file (`src/stack.rs`), which core's typed read uses too. A value within the nesting limit is therefore written on a thread with one megabyte of stack, in a debug build too. Two limits come with the dependency:

- where the host cannot map the extra stack (an address-space limit such as `RLIMIT_AS`, strict overcommit, a full 32-bit address space), `stacker` panics, so a walk panics where it would have returned. The stack for a text at the limit is 65 MiB of address space; its pages are taken as they are touched;
- on a target `stacker` has no stack switch for, the walk runs on the stack there is and nothing says so.

On WebAssembly the dependency is not built: a module has the one stack it was linked with, and the embedder sizes it. What a level of each walk takes is measured by core's margin test (`src/json/stack.rs` there) and its `tests/json_stack.rs`.

`build.rs` reads the profile's `opt-level` and sets the cfg `unoptimised` for a build without optimisation, where a level of a walk takes several times the stack; the crate decides by it when a walk may run on the stack there is. It reads nothing else and writes no file.

## License

Licensed under the **Apache License 2.0**; see [LICENSE](../../../LICENSE).
