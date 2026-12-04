//! What the persona-piece stack tests share: packs opened from memory with a manifest, and a
//! load's findings as short lines.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use bedrock_addon::diagnostic::{Diagnostic, Severity};
use bedrock_addon::families::persona::{BUILTIN_PACK, PersonaPiece, PersonaPieces};
use bedrock_addon::pack::{OpenOptions, Pack};
use bedrock_addon::storage::PackPath;
use bytes::Bytes;
use uuid::Uuid;

/// The header UUID of the `persona_piece` packs the tests build.
pub const PIECE_PACK: Uuid = Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0051);
/// The header UUID of the ordinary resource packs the tests build.
pub const ORDINARY_PACK: Uuid = Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0052);

/// A format-2 manifest with one module of `module` type.
pub fn manifest(uuid: Uuid, module: &str, min_engine: Option<&str>) -> String {
    let min_engine =
        min_engine.map_or_default(|version| format!(r#", "min_engine_version": {version}"#));
    format!(
        r#"{{
  "format_version": 2,
  "header": {{ "name": "pieces", "description": "", "uuid": "{uuid}", "version": [1, 0, 0]{min_engine} }},
  "modules": [{{ "type": "{module}", "uuid": "{}", "version": [1, 0, 0] }}]
}}"#,
        Uuid::from_u128(uuid.as_u128() ^ 0xabcd)
    )
}

/// A pack opened from memory: `manifest_json` and `files`.
pub fn open(manifest_json: &str, files: &[(&str, &str)]) -> Pack {
    let mut all: Vec<(PackPath, Bytes)> = vec![(
        PackPath::from_static("manifest.json"),
        Bytes::from(manifest_json.to_owned()),
    )];
    for (path, text) in files {
        all.push((
            PackPath::new(path).expect("a pack path"),
            Bytes::from((*text).to_owned()),
        ));
    }
    Pack::from_files(all, &OpenOptions::default()).expect("the pack opens")
}

/// A `persona_piece` pack (a Marketplace piece) with `files`.
pub fn piece_pack(files: &[(&str, &str)]) -> Pack {
    open(&manifest(PIECE_PACK, "persona_piece", None), files)
}

/// The client's built-in persona pack (a `resources` pack with its UUID) with `files`.
pub fn builtin_pack(files: &[(&str, &str)]) -> Pack {
    open(
        &manifest(BUILTIN_PACK, "resources", Some("[1, 14, 0]")),
        files,
    )
}

/// An ordinary resource pack with `files`.
pub fn ordinary_pack(files: &[(&str, &str)]) -> Pack {
    open(
        &manifest(ORDINARY_PACK, "resources", Some("[1, 14, 0]")),
        files,
    )
}

/// An ordinary behaviour pack with `files`.
pub fn behavior_pack(files: &[(&str, &str)]) -> Pack {
    open(&manifest(ORDINARY_PACK, "data", Some("[1, 14, 0]")), files)
}

/// A meta file of a hair piece named `hat` with `members` after its name and type.
pub fn meta(members: &str) -> String {
    let comma = if members.is_empty() { "" } else { ", " };
    // `piece_id` is required from 1.26.40: a made-up one unless `members` has its own.
    let id = if members.contains(r#""piece_id""#) {
        ""
    } else {
        r#""piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "#
    };
    format!(r#"{{ {id}"piece_name": "hat", "piece_type": "persona_hair"{comma}{members} }}"#)
}

/// The pieces of `pack`, read through the `PieceSource` impl of `Pack`.
pub fn load(pack: &Pack) -> PersonaPieces {
    PersonaPiece::load_all(pack)
}

/// A `persona_piece` pack with the one piece `pieces/hat/hat.meta.json` = `meta` and `files`
/// beside it (paths relative to `pieces/hat/`), loaded.
pub fn hat(meta: &str, files: &[(&str, &str)]) -> PersonaPieces {
    let mut all = vec![
        ("pieces/hat/hat.meta.json".to_owned(), meta.to_owned()),
        // The pack-wide name of the piece.
        (
            "texts/en_US.lang".to_owned(),
            "persona.hat.title=Hat\n".to_owned(),
        ),
    ];
    for (path, text) in files {
        all.push((format!("pieces/hat/{path}"), (*text).to_owned()));
    }
    let all: Vec<(&str, &str)> = all
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    load(&piece_pack(&all))
}

/// The one piece of a load that has exactly one.
pub fn only(pieces: &PersonaPieces) -> &bedrock_addon::families::persona::PersonaPiece {
    assert_eq!(pieces.pieces.len(), 1, "{:#?}", lines(pieces));
    &pieces.pieces[0]
}

/// One finding as `<severity> <Code> <file> <json path>`.
pub fn line(found: &Diagnostic) -> String {
    let severity = match found.severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
        Severity::Info => "info",
        Severity::Debug => "other",
    };
    let file = found
        .location
        .path
        .as_ref()
        .map_or_default(|path| path.as_str().to_owned());
    format!(
        "{severity} {} {file} {}",
        found.code.id(),
        found.location.json_path
    )
    .trim_end()
    .to_owned()
}

/// Every finding of a load, one line each, in report order.
pub fn lines(pieces: &PersonaPieces) -> Vec<String> {
    pieces.report().map(line).collect()
}
