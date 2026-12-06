//! Helpers of the structure tests.

#![allow(dead_code)]

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_structure::Structure;
use bedrock_addon_family_structure::history::{StructureHistory, v1};

pub fn dir() -> String {
    bedrock_addon_test_support::fixture::of("families/structure")
        .to_string_lossy()
        .into_owned()
}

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

pub fn bytes(snbt: &str) -> Vec<u8> {
    nbtx::to_le_bytes(&tree(snbt)).expect("encodes")
}

pub fn fixture(name: &str) -> Vec<u8> {
    let capture = format!("{}/{name}.mcstructure", dir());
    if std::path::Path::new(&capture).exists() {
        return read(&format!("{name}.mcstructure"));
    }
    bytes(&String::from_utf8(read(&format!("{name}.snbt"))).unwrap())
}

pub fn cx() -> LoadContext {
    LoadContext::detached()
}

pub fn load(bytes: &[u8]) -> Result<Document<Structure>, Rejected> {
    Structure::parse(
        &PackPath::from_static("structures/demo/test.mcstructure"),
        bytes,
        &cx(),
    )
}

#[track_caller]
pub fn loads(bytes: &[u8]) -> Document<Structure> {
    match load(bytes) {
        Ok(document) => document,
        Err(rejected) => panic!("rejected: {:#?}", rejected.diagnostics),
    }
}

#[track_caller]
pub fn as_written(bytes: &[u8]) -> StructureHistory {
    let path = PackPath::from_static("structures/demo/test.mcstructure");
    match Structure::parse_as_written(&path, bytes, &cx()) {
        Ok(document) => document.into_value(),
        Err(rejected) => panic!("rejected: {:#?}", rejected.diagnostics),
    }
}

#[track_caller]
pub fn loads_v1(bytes: &[u8]) -> v1::Structure {
    match as_written(bytes) {
        StructureHistory::V1(structure) => structure,
        StructureHistory::V2(_) => panic!("a format 2 file"),
    }
}

#[track_caller]
pub fn loads_v2(bytes: &[u8]) -> Structure {
    match as_written(bytes) {
        StructureHistory::V2(structure) => structure,
        StructureHistory::V1(_) => panic!("a format 1 file"),
    }
}

#[track_caller]
pub fn rejects(bytes: &[u8]) -> Diagnostics {
    match load(bytes) {
        Ok(document) => panic!("loaded: {:#?}", document.value()),
        Err(rejected) => rejected.diagnostics,
    }
}

#[track_caller]
pub fn fails_with_code(bytes: &[u8], code: &str) -> Diagnostic {
    let d = rejects(bytes);
    let found: Vec<&Diagnostic> = d.iter().collect();
    assert_eq!(found.len(), 1, "one finding: {d:#?}");
    assert_eq!(found[0].severity, Severity::Error, "{:#?}", found[0]);
    assert_eq!(found[0].code.id(), code, "{:#?}", found[0]);
    found[0].clone()
}

#[track_caller]
pub fn fails_with(bytes: &[u8], code: &str, text: &str) -> Diagnostic {
    let finding = fails_with_code(bytes, code);
    assert_eq!(finding.code.to_string(), text, "{finding:#?}");
    finding
}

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

pub fn required(field: &str) -> String {
    format!("\"{field}\" field, a required field, is missing from the structure.")
}

pub const BODY: &str = r#"block_indices: [[0], [-1]], entities: [], palette: {default: {block_palette: [{name: "minecraft:stone"}], block_position_data: {}}}"#;

/// `root` is the root members after `format_version` and `size`, each ending in a comma.
pub fn one_block(root: &str, body: &str) -> Vec<u8> {
    bytes(&format!(
        "{{format_version: 1, size: [1, 1, 1], {root} structure: {{{body}}}}}"
    ))
}

pub fn with_palette(palette: &str, entities: &str) -> Vec<u8> {
    one_block(
        "structure_world_origin: [0, 0, 0],",
        &format!(
            "block_indices: [[0], [-1]], entities: {entities}, palette: {{default: {{{palette}}}}}"
        ),
    )
}

pub fn document(root: &str, body: &str) -> String {
    format!("{{format_version: 1, {root}, structure: {{{body}}}}}")
}

pub const ROOT: &str = "size: [1, 1, 1], structure_world_origin: [0, 0, 0]";

pub const NO_PALETTES: &str = "block_indices: [[0], [-1]], entities: [], palette: {}";

pub fn positions(positions: &str) -> Vec<u8> {
    bytes(&document(
        ROOT,
        &format!(
            "block_indices: [[0], [-1]], entities: [], palette: {{default: {{block_palette: [{{name: \"minecraft:stone\"}}], block_position_data: {{{positions}}}}}}}"
        ),
    ))
}

/// SNBT cannot spell an empty list of Int tags, so the tree is built by hand.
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

pub fn deflate(data: &[u8]) -> Vec<u8> {
    use std::io::Write;
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::new(7));
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

pub fn compressed(document: &str) -> Vec<u8> {
    let nbtx::Value::Compound(mut root) = tree(document) else {
        panic!("a compound");
    };
    let inner = root
        .swap_remove(b"structure".as_slice())
        .expect("structure");
    let inner = nbtx::to_le_bytes(&nbtx::Named::new("", inner)).unwrap();
    root.insert("compression".into(), nbtx::Value::Int(1));
    root.insert("structure".into(), nbtx::Value::ByteArray(deflate(&inner)));
    nbtx::to_le_bytes(&nbtx::Value::Compound(root)).unwrap()
}

pub fn with_structure(compression: Option<nbtx::Value>, structure: Option<nbtx::Value>) -> Vec<u8> {
    let nbtx::Value::Compound(mut root) = tree(&document(ROOT, "")) else {
        panic!("a compound");
    };
    root.swap_remove(b"structure".as_slice());
    if let Some(structure) = structure {
        root.insert("structure".into(), structure);
    }
    if let Some(compression) = compression {
        root.insert("compression".into(), compression);
    }
    nbtx::to_le_bytes(&nbtx::Value::Compound(root)).unwrap()
}
