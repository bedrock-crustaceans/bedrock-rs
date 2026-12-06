//! Helpers of the structure tests.

#![allow(dead_code)]

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_structure::Structure;
use bedrock_addon_family_structure::history::{StructureHistory, v1};

/// The fixture directory of the structure family, whichever package compiles this file.
pub fn dir() -> String {
    bedrock_addon_test_support::fixture::of("families/structure")
        .to_string_lossy()
        .into_owned()
}

/// A file's bytes under the fixture directory.
pub fn read(name: &str) -> Vec<u8> {
    let path = format!("{}/{name}", dir());
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The NBT tree of an SNBT text (lines starting with `//` are comments).
pub fn tree(snbt: &str) -> nbtx::Value {
    let text: String = snbt
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    nbtx::from_string::<nbtx::Value>(&text).unwrap_or_else(|e| panic!("{e}\n{text}"))
}

/// Little-endian NBT bytes of an SNBT text, with an empty root name: what `/structure save`
/// writes.
pub fn bytes(snbt: &str) -> Vec<u8> {
    nbtx::to_le_bytes(&tree(snbt)).expect("encodes")
}

/// The `.mcstructure` bytes of fixture `name`: the capture `<name>.mcstructure` if there is
/// one, else `<name>.snbt` encoded.
pub fn fixture(name: &str) -> Vec<u8> {
    let capture = format!("{}/{name}.mcstructure", dir());
    if std::path::Path::new(&capture).exists() {
        return read(&format!("{name}.mcstructure"));
    }
    bytes(&String::from_utf8(read(&format!("{name}.snbt"))).unwrap())
}

/// A third-party behaviour pack at the engine version.
pub fn cx() -> LoadContext {
    LoadContext::detached()
}

/// Loads `bytes` as a structure file.
pub fn load(bytes: &[u8]) -> Result<Document<Structure>, Rejected> {
    Structure::parse(
        &PackPath::from_static("structures/demo/test.mcstructure"),
        bytes,
        &cx(),
    )
}

/// Loads `bytes`, which must load.
#[track_caller]
pub fn loads(bytes: &[u8]) -> Document<Structure> {
    match load(bytes) {
        Ok(document) => document,
        Err(rejected) => panic!("rejected: {:#?}", rejected.diagnostics),
    }
}

/// Reads `bytes` as written, without upgrading, which must load.
#[track_caller]
pub fn as_written(bytes: &[u8]) -> StructureHistory {
    let path = PackPath::from_static("structures/demo/test.mcstructure");
    match Structure::parse_as_written(&path, bytes, &cx()) {
        Ok(document) => document.into_value(),
        Err(rejected) => panic!("rejected: {:#?}", rejected.diagnostics),
    }
}

/// Reads `bytes` as a format 1 structure, as written.
#[track_caller]
pub fn loads_v1(bytes: &[u8]) -> v1::Structure {
    match as_written(bytes) {
        StructureHistory::V1(structure) => structure,
        StructureHistory::V2(_) => panic!("a format 2 file"),
    }
}

/// Reads `bytes` as a format 2 structure.
#[track_caller]
pub fn loads_v2(bytes: &[u8]) -> Structure {
    match as_written(bytes) {
        StructureHistory::V2(structure) => structure,
        StructureHistory::V1(_) => panic!("a format 1 file"),
    }
}

/// Loads `bytes`, which must be rejected; its findings.
#[track_caller]
pub fn rejects(bytes: &[u8]) -> Diagnostics {
    match load(bytes) {
        Ok(document) => panic!("loaded: {:#?}", document.value()),
        Err(rejected) => rejected.diagnostics,
    }
}

/// The one finding of a rejected file, which must be an error with `code` (a code name) and
/// vanilla's `text`.
#[track_caller]
pub fn fails_with(bytes: &[u8], code: &str, text: &str) -> Diagnostic {
    let d = rejects(bytes);
    let found: Vec<&Diagnostic> = d.iter().collect();
    assert_eq!(found.len(), 1, "one finding: {d:#?}");
    let finding = found[0];
    assert_eq!(finding.severity, Severity::Error, "{finding:#?}");
    assert_eq!(finding.code.id(), code, "{finding:#?}");
    assert_eq!(finding.code.to_string(), text, "{finding:#?}");
    finding.clone()
}

/// A raw block palette entry `{name, states: {}, version}`.
pub fn block(name: &str, version: i32) -> nbtx::Compound {
    nbtx::Compound::from_iter([
        ("name".into(), nbtx::Value::String(name.into())),
        (
            "states".into(),
            nbtx::Value::Compound(nbtx::Compound::new()),
        ),
        ("version".into(), nbtx::Value::Int(version)),
    ])
}

/// Vanilla's required-field text for `field`.
pub fn required(field: &str) -> String {
    format!("\"{field}\" field, a required field, is missing from the structure.")
}

/// A valid `structure` compound: one stone block in the `default` palette.
pub const BODY: &str = r#"block_indices: [[0], [-1]], entities: [], palette: {default: {block_palette: [{name: "minecraft:stone"}], block_position_data: {}}}"#;

/// A 1x1x1 structure with `root` as its root members after `format_version` and `size`
/// (each ending in a comma), `body` as the members of `structure`.
pub fn one_block(root: &str, body: &str) -> Vec<u8> {
    bytes(&format!(
        "{{format_version: 1, size: [1, 1, 1], {root} structure: {{{body}}}}}"
    ))
}

/// A 1x1x1 structure at the origin whose `default` palette has the members `palette` and
/// whose entities are `entities`.
pub fn with_palette(palette: &str, entities: &str) -> Vec<u8> {
    one_block(
        "structure_world_origin: [0, 0, 0],",
        &format!(
            "block_indices: [[0], [-1]], entities: {entities}, palette: {{default: {{{palette}}}}}"
        ),
    )
}

/// The SNBT of a structure with the root members `root` (after `format_version`) and the
/// `structure` members `body`.
pub fn document(root: &str, body: &str) -> String {
    format!("{{format_version: 1, {root}, structure: {{{body}}}}}")
}

/// The root members of a 1x1x1 structure at the origin.
pub const ROOT: &str = "size: [1, 1, 1], structure_world_origin: [0, 0, 0]";

/// A `structure` compound of one index and no palettes.
pub const NO_PALETTES: &str = "block_indices: [[0], [-1]], entities: [], palette: {}";

/// A 1x1x1 structure whose `default` palette has one stone block and the block position data
/// `positions`.
pub fn positions(positions: &str) -> Vec<u8> {
    bytes(&document(
        ROOT,
        &format!(
            "block_indices: [[0], [-1]], entities: [], palette: {{default: {{block_palette: [{{name: \"minecraft:stone\"}}], block_position_data: {{{positions}}}}}}}"
        ),
    ))
}

/// A structure whose entities and `default` block palette are empty lists of Int and of
/// String tags: SNBT cannot spell an empty list of Int tags, so the tree is built by hand.
pub fn empty_lists_of_other_tags() -> Vec<u8> {
    let nbtx::Value::Compound(mut root) = tree(&document(
        ROOT,
        "block_indices: [[0], [-1]], entities: [], palette: {default: {block_palette: [], block_position_data: {}}}",
    )) else {
        panic!("a compound");
    };
    let Some(nbtx::Value::Compound(body)) = root.get_mut(b"structure".as_slice()) else {
        panic!("structure");
    };
    body.insert(
        "entities".into(),
        nbtx::Value::List(nbtx::ValueList::Int(Vec::new())),
    );
    let Some(nbtx::Value::Compound(palettes)) = body.get_mut(b"palette".as_slice()) else {
        panic!("palette");
    };
    let Some(nbtx::Value::Compound(default)) = palettes.get_mut(b"default".as_slice()) else {
        panic!("default");
    };
    default.insert(
        "block_palette".into(),
        nbtx::Value::List(nbtx::ValueList::String(Vec::new())),
    );
    nbtx::to_le_bytes(&nbtx::Value::Compound(root)).unwrap()
}
