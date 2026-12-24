# bedrock-rs agent notes

What the crates are: @README.md
Setup, checks, commits, PRs: @CONTRIBUTING.md

The two `@` files are loaded with this one; nothing here repeats them. This file is the working
method: how to drive a change through any crate test-first, what each crate's oracle is, and the
facts no config confesses.

## The loop

Every change is one pass of red, green, refactor. The test is written before the code it tests,
and it goes **red** for the reason you are about to fix. A test that cannot fail proves nothing;
a compile error is not red.

1. **Locate the file that owns the behaviour.** Each crate section below says where its logic
   lives and what data it is checked against. Done when you can name the file and the item you
   will change.
2. **Write the red test** where the test layout below puts it. Run only it:
   `cargo nextest run -p <crate> <test_name>`. Done when it fails and the assertion message names
   the missing behaviour.
3. **Go green** with the smallest change that passes. The neighbour you noticed gets its own
   test and its own commit.
4. **Refactor** with the test guarding: names, extracted functions, a derive instead of a hand
   impl. Rerun the one test after each step.
5. **Widen**: the crate's suite, then `just ready`, which runs every check CI runs. Done when it
   passes, with any excluded crate named in your report.
6. **Commit** the one change, test included.

Code with no test is not a licence to skip step 2. When the behaviour you inherit is unclear,
pin what it does today with a **characterization test**, then change it.

## Test shapes

**Real data is the oracle.** Every crate here mirrors a format Mojang defines, so the strongest
test feeds in something the real game produced and checks the crate reads it and writes it back
unchanged. Prefer, in order:

1. **Round trip a capture**: decode real bytes or JSON, encode, assert identical output, then
   assert the fields you care about. Store short captures inline; larger ones under the crate's
   `tests/fixtures/`.
2. **Golden value**: build the Rust value by hand and assert it equals the parsed capture
   (`PartialEq` on the type; derive it on anything new).
3. **Error variant**: for bad input, `matches!` on the variant, never on `Display` text.
4. **Two implementations agree**: where a fast path exists beside a plain one (SIMD unpacking in
   `level`), the plain one is the oracle for the fast one over a spread of inputs.

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use bedrock_network_core::ProtoCodec;
    use std::io::Cursor;

    /// Decode, encode, and require the encoding to match the capture byte for byte.
    fn round_trip(bytes: &[u8]) -> RecordStartedPacket<crate::V2193> {
        let packet = RecordStartedPacket::<crate::V2193>::deserialize(&mut Cursor::new(bytes)).unwrap();
        let mut encoded = Vec::new();
        packet.serialize(&mut encoded).unwrap();
        assert_eq!(encoded, bytes, "encoding differs from the capture");
        packet
    }

    #[test]
    fn record_started_decodes_a_capture() {
        let packet = round_trip(&[/* bytes from a client */]);
        assert_eq!(packet.server_sound_handle, 7);
    }
}
```

That test goes at the bottom of
`crates/network/versions/v2193/src/packets/record_started.rs`: `crate::V2193` is the crate's own
packet enum, generated behind its default `version` feature. A test that needs another version's
enum, or a crate the packet does not use, goes in `crates/network/protocol/tests/it/`: a version
crate's manifest has no dev-dependencies.

The same shape serves JSON (`Form::try_from(text)` then `String::try_from(form)` in `form`) and
LevelDB values (`from_disk` then `to_disk` in `level`).

## Test layout

Every crate follows it; a test or fixture anywhere else is in the wrong place.

- **Owner**: a test lives in the crate, and the file, that owns the behaviour it checks.
- **Own crate only**: a test runs its own crate's code on data and checks what comes out. It
  never reads source files or manifests as text to police how code is written or named, or
  which crate depends on which: that is a lint, not a test, and belongs to the compiler (crate
  and module boundaries, visibility), clippy or review. A test that reaches outside its own
  crate at all (another crate's sources, manifest or files) deserves a look before it is
  written or copied.
- **Unit tests**: a `#[cfg(test)] mod tests` at the bottom of that file.
- **Integration tests** (the public API, anything that needs a fixture on disk): the crate's one
  target, `tests/it/main.rs`, which holds a `//!` line and `mod` lines only. One module per
  concern (`parse`, `write`, `upgrade`, `keys`, ...), helpers in `common`. No other `.rs` file
  sits directly in `tests/`; no `#[path]`, no `include!` of code. A file no `mod` line names is
  never compiled, and its tests silently do not run.
- **Fixtures**: data under `tests/fixtures/` of the crate whose format they are, opened by one
  helper in `common` named for what it builds (`open_test_db()`, `vanilla_manifest()`), never
  `setup()`. Another crate reads them there, never from a copy.
- **One behaviour per test**, named for it: `manifest_without_dependencies_imports`, not
  `test_manifest`, and no phase, row or review ids. Two tests of one behaviour are one too many.
- Nothing in a test touches the network.

## Tests not to write

Each of these is a class the workspace once held hundreds of and deleted; review turns a new one
away. Ask of every test: what change to this crate's code would make it fail?

- **Code we did not write.** A derived `PartialEq`, `Hash`, `Clone`, `Debug` or `Default`,
  `thiserror`'s `source()`, an "implements `Debug`" check, std or a dependency behind a one-line
  delegation. A test that would pass for any type with the same derive tests the derive.
- **The implementation restated.** A constructor, `From` impl or setter read straight back; a
  wrapper compared with what it wraps; a pure function compared with itself; `ptr::eq` on an
  accessor that returns a cached reference.
- **A declaration mirrored.** A const, table, list or version chain copied into the test and
  compared with the source; the length of a table, of generated output or of a fixture folder.
  It fails on every intended edit and on nothing else. A count stays only where it is the one
  guard against a scan that silently finds nothing.
- **Message text.** An `#[error]` literal, a `Display` or `Debug` string, a finding's template or
  its wording. Match the variant; pin a finding by its code, path and arguments.
- **The generic stack, again per family.** Accessor caching, the preset `json` extension rule,
  layer order, keying by identifier, shadowed-definition notes and the default beta gate are
  pinned once in `core/tests/it` and `addon/src/pack/stack`. A family's stack tests pin what the
  family chose: one smoke test that its accessor reads its directory, its combine rule across
  packs with its notice, each walk setting it changed, and its own merge, parse and findings.
- **A case another test already runs.** Before writing a test, find the one that already feeds
  that input through that path, and add an assertion or a table row to it.
- **The suite's own helpers.** A test calls the crate. A helper that needs checking asserts
  inside itself.

## Per crate

**`network/core` and `network/macros`** (`bedrock_network_core`, `bedrock_network_macros`): the
`ProtoCodec` traits, primitive codecs in `core/src/types/`, and the derive. Red test: a tiny
struct using the new piece, asserting exact bytes both ways. A change here rebuilds every version
crate; check `bedrock_network_protocol` after.

**`network/protocol` and `network/versions`**: a packet, type or enum is one hand-written file
under `src/{packets,types,enums}/` of the newest version crate that changed it;
`versions/versions.def.rs` says which, and `CONTRIBUTING.md`'s "Protocol changes" says how to
edit it. Oracle: bytes a real client sent, from a bug report, a proxy, or the example server,
where `Connection::recv_raw` hands you a batch before decoding. An older version's item is
`bedrock_network_version_v662::packets::Foo`; its `V662` enum is not there, because a dependent
builds a version crate without its `version` feature. An edit to one version rebuilds it and the
later versions and facade that depend on it, nothing older; `cargo check -p
bedrock_network_version_v2259` checks one. The facade's default feature is the newest version
alone, so also check with `--all-features`.

**`network/network`** (`bedrock_network`): `codec.rs` (batching), `compression.rs` and
`encryption.rs` are pure functions over `Vec<u8>` and need no socket; test them there.
`encode_packets` and `decode_packets` take compression and encryption as options, so a test can
cover one layer at a time. The crate root, including the `login` helpers (plain-data functions a
server or client calls between its own recv and send; no packet sequencing), is sans-io;
everything async lives under `src/tokio/` (feature `tokio`): connection, listener, client and
their errors. The transport is `raknet-tokio`; `bedrock/examples/server.rs` is the end-to-end
check for it and for a login flow.

**`auth`**: does no I/O of its own and must never pull in tokio. `ConnectionRequest::verify` and
`AuthData::validate` check the chain, or the token against the cached JWKS, and never fetch.
Fetching (`AuthOIDC::fetch`, `refresh`, the `*_refreshing` variants) is generic over the
`http::HttpClient` and `http::AsyncHttpClient` traits; the `ureq` and `reqwest` features only add
impls of them. Each fetching function has a sync and an `_async` twin; a change to one is a change
to both. Tests use a key generated in the test, an `AuthOIDC` built by hand around it, and
`test_support::FakeHttp` with `block_on` for anything that fetches.

**`form`**: the JSON forms the client renders, read and written by serde (feature `serde`, the
default) or facet (`facet`). The types derive both under `cfg_attr`, each wire attribute spelled
once per backend: a change to one spelling is a change to both. `src/serde.rs` and `src/facet.rs`
each give `from_str` and `to_string`; `Form`'s `TryFrom` uses serde when its feature is on.
Oracle: the JSON the client accepts. Every test runs through each backend the build has
(`backends()` in `forms/mod.rs`, `Backend::all()` in `tests/it/common`): `forms/mod.rs` compares
a parsed literal against a hand-built value, `tests/it/write.rs` requires every backend to write
the text under `tests/fixtures/golden/`, and `tests/it/read.rs` pins, per backend, what a spread
of texts reads as or is refused with (facet-json takes texts serde_json refuses); add to them.
Run them under the default features, `--no-default-features --features facet` and
`--all-features`, as CI does: each build gates different code.

**`level`**: LevelDB keys (`key.rs`), sub-chunks, biomes, player and settings NBT. The LevelDB
backend itself is `db.rs`, `iter.rs` and `level.rs`, blocking calls over `leveldb-tokio` behind the
`blocking` feature; without it the crate only encodes and decodes. The integration tests need it.
`Database::keys()` is fallible (`Result<Keys<'_>>`). Oracle: real worlds, the 1.26 seed world
`tests/fixtures/level.tar.gz` and the older ones beside it (listed in `index.json`); the helpers in
`tests/it/common` unpack one into a temp dir. Every reader has a writer; a test is
`from_disk`, `to_disk`, `from_disk`, equal. `greedy.rs` has a SIMD unpacker under `unsafe`;
`unpack_nonsimd` is its oracle (`tests/it/subchunk/simd.rs` shows the shape). A test whose
reader is incomplete is `#[ignore]`d with the reason
(`world::seed_world_reads::seed_world_local_player_record_reads`): un-ignore one as your red
test. Benches under `benches/` are Criterion; run one before and after a performance change and
put the numbers in the commit body.

**`shared`**: plain data: newtyped IDs, vectors, world enums. Nothing here reads a disk or a
socket; a unit test beside the type is enough.

**`crates/addon/*`**: the add-on toolkit. `core` holds identifiers, versions, diagnostics and the
version-chain machinery; `manifest` reads and writes `manifest.json` on top of core; `storage`
reads the pack containers (zip, marketplace encryption, brarchive, MCB) over bytes; each
content family (`families/<name>`) owns the types and rules of one kind of game file; `addon`
composes them into packs, stacks, the link pass and the writer, and `std` drives them over the
file system. A family reads its JSON as typed structs with `#[derive(Schema)]`, read
member by member by the derived `FromJson`; the `#[schema(..)]` keys are documented on the
derive in `crates/addon/macros`. Oracle: the game's own files. Red tests are small JSON
documents, asserting the typed value and the findings the game's content log would print; write
the document back and require it to read the same. A family's concerns are `parse`,
`versions`, `upgrade`, `rules` (the findings), `molang`, `write` and `corpus` (gated on the game's
files); a finding is pinned by its code and path, not its text. Where a test goes: a document
read alone, its family crate; pack stacks, the link pass (`link/`, one module per rule, gated on
the features the rule reads) and rules across families, `addon/tests/it`, one module per family
behind its feature; what needs the file system or the `Driver`, `std/tests/it`. Another crate
reads a family's fixtures with `bedrock_addon_test_support::fixture::of("families/<name>")`; the
helpers the add-on crates share are in `bedrock_addon_test_support`.
The tests that load whole trees of the game's packs (`full` in `std/tests/it`) and the vanilla
gate (`vanilla_gate`) need files that are not in the repository: they read
`BEDROCK_ADDON_CORPUS` and `BEDROCK_ADDON_VANILLA_1_26_70` (the experiment-pack rows of `addon`'s
`pack::vanilla` also read `BEDROCK_ADDON_VANILLA_1_26_60`) and skip without them, which is not a
pass; report which ran. A skipped test prints `SKIPPED (not a pass): <what>: <reason>`, which
nextest shows at the end of the run for the corpus-gated tests (`.config/nextest.toml` names
them by `binary_id(=<package>::it)` and module path; a new one joins it); count them with
`cargo nextest run ... 2>&1 | rg -c 'SKIPPED \(not a pass\)'`. `bedrock_addon` is sans-IO by
convention: no file, thread or clock access outside `std`. The add-on crates read every text
with `bedrock_addon_json`'s `parse` and write with its `Writer`. The tables under
`core/src/vanilla/generated/`, `vanilla/src/generated/`, `families/script/src/meta/generated/`
and the entity schema tables are generator output (`cargo xtask script-meta`, `actor-types`,
`entity-schemas`): change `xtask/` and regenerate, never edit by hand. So are the family blocks
between the marker comments of `crates/addon/addon/Cargo.toml` (`cargo xtask addon-features`).
`just check-generated` runs every generator and fails when one rewrites a file; `script-meta`
and `actor-types` read a checkout of Mojang's `bedrock-samples` repository at a release or preview
tag from `$BEDROCK_ADDON_CORPUS/bedrock-samples` and run only when it is set. `addon/benches/skeleton.rs` is the Criterion bench of the
four loader kinds (registry, files, merged, hand-written); run it before and after a change to
`core/src/load` with the command in its header and put the numbers in the commit body.

## Facts no config confesses

- nextest runs each test in its own process. A new crate joins a test group in `ci.yml`.
- An API mismatch in `bedrock_network` may be `raknet-tokio` drift, not your change (a stale
  local `Cargo.lock` makes `just ready` red too): `cargo update -p raknet-tokio` first, then
  diagnose. Report what you excluded; never present an excluded crate as passing.
- Feature-gated code compiles only with the feature on: `auth-ureq`, `auth-reqwest`,
  `protocol`'s per-version features, `form`'s `facet`, and every crate behind the `bedrock`
  facade. A change that builds under a crate's default features has not been built the way CI
  builds it (`--all-features`).
- `bedrock_addon_core::test_cost` (the linear-cost measure the addon tests use) and
  `bedrock_addon_core::read::fixed_path::testing` build only under core's `test-cost` feature: a
  crate whose tests reach them turns it on in a `[dev-dependencies]` line on core.
- Errors are `thiserror` enums per crate; a new failure is a new variant, never a `String`.
  Library code propagates with `?`; `unwrap` and `expect` belong in tests, benches and `xtask`.
