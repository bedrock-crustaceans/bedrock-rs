# bedrock_addon_core

The shared vocabulary of the `bedrock_addon` crate family: typed identifiers, pack and document versions, diagnostics, the document and collection types, the load context, the JSON reader and writer, the Molang re-exports and the version-chain machinery. It performs no I/O. Part of [bedrock-rs](https://github.com/bedrock-crustaceans/bedrock-rs).

**This crate is an implementation detail: depend on [`bedrock_addon`](../addon).** `bedrock_addon` re-exports the public modules of this crate at one documented path each (`bedrock_addon::id`, `bedrock_addon::diagnostic`, …; the table below has the two exceptions), and that path is the one its documentation, its README and its examples use. The crate is separate only so that `bedrock_addon` and its proc-macro, [`bedrock_addon_derive`](../derive), name one set of types.

## Installation

The crate uses edition 2024 and needs Rust 1.98 or newer.

```toml
[dependencies]
bedrock_addon = { git = "https://github.com/bedrock-crustaceans/bedrock-rs.git" }
```

## Modules

No type or function is re-exported at the crate root. (One macro is there, hidden: `version_chain!`, which `#[macro_export]` places at the root.)

| Module | Contents | Path in `bedrock_addon` |
| --- | --- | --- |
| `id` | typed identifiers: `Id<K>`, the `Kind` markers and one alias per kind (`BlockId`, `EntityId`, …) | `id` |
| `version` | pack versions (`SemVersion`), document versions (`FormatVersion`), the engine version (`ENGINE_VERSION`, 1.26.60) | `version` |
| `diagnostic` | findings as data: `Diagnostic`, `Diagnostics`, `Code` and `CodeDef` (the definitions of `codes`), `Kind`, `Severity`, `PackReport`, `Location` (whose `json_path` is the JSON layer's `JsonPath`); `DiagnosticDetail` (`Reference`, `TriedPaths`, `Note`, and `Molang` with the feature) | `diagnostic` |
| `document` | a loaded value with its provenance (`Document<T>`), the collections (`Registry`, `Files`, `Merged`; `Registry::all_layers` and `Files::all_layers` list every kept copy), `ComponentMap` | `document` |
| `load` | what loading depends on: `LoadOptions`, `LoadContext`, experiments, limits and the virtual locations loaders speak in | `load`, beside the loaders |
| `read` | the reader of a game file's JSON on top of `bedrock_addon_json`: the kit a reader walks a value with (`Node`, `Read`, `Profile`, `Texts`); the scalar rules (`Scalars`, `ScalarShape` and its error `StrictError`, `TokenType`, `judge`); the envelope of a versioned document (`RootProbe`, `EnvelopeVersion`, `probe_envelope`, whose signatures name the JSON layer's `JsonSlice` and the hidden `EnvelopeError`); `FiniteBytes`. Hidden from the docs and outside SemVer, for `bedrock_addon`'s own readers: the fixed-path readers (`read::fixed_path`), `StrictBool`, the clamps of numbers beyond their float and the null rules | hidden: `read` |
| `molang` | the molang types pack content holds (`Molang`, `MolangSource`, `MolangVersion`); with the `molang` feature, the compile check | `molang` |
| `shared` | value types several content modules use (descriptors, ranges, filters) | `shared` |
| `vanilla` | the game's tables of the `bedrock_addon_vanilla` data crate (identifier lists, commands, name lists, level sound events), `GeneratedBuiltIns` over them, and `ActorType` | `vanilla` |
| `pack_identity` | `PackPath`, `PackRef`, `PackIdVersion`, `PackType`, `PackSide`, `PackOrigin` | `storage` and `pack` |
| `versioning` | the version-chain machinery behind every family's `history`: `Family`, `Upgrade`, `version_chain!` | hidden: not public API of `bedrock_addon` |

## Features

| Feature | Contents | Implies |
| --- | --- | --- |
| `molang` | the load-time Molang compile check (`molang::MolangCheck`), over molang's `compiler`, `stdlib` and `cache` | |

## Dependencies

The parse is iterative, but the typed read, the walk for null members and the writer go by a call per level of nesting, and the crate gives them the stack they need on the thread that runs them, through the stack switch of [`bedrock_addon_json`](../json) (`stack`, over [`stacker`](https://crates.io/crates/stacker) on every target but WebAssembly). A document within the nesting limit (`bedrock_addon_json::MAX_JSON_DEPTH`, 128 levels) is therefore read on a thread with one megabyte of stack, in a debug build too. That crate's README names the two limits that come with the switch. What a level of each walk of this crate takes is measured by the margin test in `src/read/stack.rs` and by `tests/json_stack.rs`, in the build the tests run in; run them with `--release` for the optimised sizes.

`bedrock_addon_json` is the JSON layer under this crate: the value, the parser with spans, the writer and its settings, the path (`JsonPath`, whose display writes a key as an RFC 6901 token) and a document's unknown members (`Unknown`, `Extra`). Core's items name them at their paths there; `document` adds the writers that put a document's unknown members back (`merge_unknown`, `write_json_with`).

## License

Licensed under the **Apache License 2.0**; see [LICENSE](../../../LICENSE).
