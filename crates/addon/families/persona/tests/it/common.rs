//! Packs built in memory for the persona-piece tests (the rows of fixtures.md are built here,
//! not kept on disk), and the reading of a load's findings as short lines.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_core::document::{Content as _, Document};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::{PackIdVersion, PackPath, PackType};
use bedrock_addon_core::version::SemVersion;
use bedrock_addon_family_persona::{
    BUILTIN_PACK, PersonaPiece, PersonaPieces, PieceMetadata, PieceSource,
};
use bytes::Bytes;
use uuid::Uuid;

/// The header UUID of the `persona_piece` packs the tests build.
pub const PIECE_PACK: Uuid = Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0051);
/// The header UUID of the ordinary resource packs the tests build.
pub const ORDINARY_PACK: Uuid = Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0052);

/// The one piece of a load that has exactly one.
pub fn only(pieces: &PersonaPieces) -> &PersonaPiece {
    assert_eq!(pieces.pieces.len(), 1, "{:#?}", lines(pieces));
    &pieces.pieces[0]
}

/// The variant name of a finding's code.
pub fn code_name(found: &Diagnostic) -> String {
    found.code.id().to_owned()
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
        code_name(found),
        found.location.json_path
    )
    .trim_end()
    .to_owned()
}

/// Every finding of a load, one line each, in report order.
pub fn lines(pieces: &PersonaPieces) -> Vec<String> {
    pieces.report().map(line).collect()
}

/// The text the game prints for a finding (the code's `Display`).
pub fn message(found: &Diagnostic) -> String {
    found.code.to_string()
}

/// Whether two values are the same JSON, members compared by key and numbers by value.
pub fn same_value(a: &bedrock_addon_json::Value, b: &bedrock_addon_json::Value) -> bool {
    if let (Some(a), Some(b)) = (a.as_object(), b.as_object()) {
        return a.len() == b.len()
            && a.iter().all(|(key, value)| {
                b.get(key.as_str())
                    .is_some_and(|other| same_value(value, other))
            });
    }
    if let (Some(a), Some(b)) = (a.as_array(), b.as_array()) {
        return a.len() == b.len()
            && a.as_slice()
                .iter()
                .zip(b.as_slice())
                .all(|(a, b)| same_value(a, b));
    }
    if let (Some(a), Some(b)) = (a.as_number(), b.as_number()) {
        return a.as_f64().to_bits() == b.as_f64().to_bits();
    }
    a == b
}

/// Whether two JSON texts hold the same JSON ([`same_value`]).
pub fn same_json(a: &str, b: &str) -> bool {
    let read = |text: &str| {
        bedrock_addon_json::from_str_jsonc(text).unwrap_or_else(|e| panic!("{text}: {e}"))
    };
    same_value(&read(a), &read(b))
}

/// The error findings of the one meta file `pieces` rejects, each as a [`line`] with the file
/// `file` cut off. The closing line ("Could not parse metafile json file") is checked and
/// left out.
pub fn refused_at(pieces: &PersonaPieces, file: &str) -> Vec<String> {
    assert!(
        pieces.pieces.is_empty(),
        "a piece loaded: {:#?}",
        lines(pieces)
    );
    assert_eq!(pieces.rejected.len(), 1, "{:#?}", lines(pieces));
    let diagnostics: Vec<&Diagnostic> = pieces.rejected[0].diagnostics.iter().collect();
    let last = diagnostics.last().expect("a finding");
    assert_eq!(line(last), format!("error persona/meta_not_parsed {file}"));
    assert_eq!(
        message(last),
        format!("Could not parse metafile json file {file}")
    );
    diagnostics[..diagnostics.len() - 1]
        .iter()
        .filter(|found| found.severity == Severity::Error)
        .map(|found| line(found).replace(&format!(" {file}"), ""))
        .collect()
}

/// A pack held in memory, as the load asks for its files.
pub struct Files {
    id: PackIdVersion,
    files: BTreeMap<PackPath, Bytes>,
}

impl Files {
    /// A pack with the header UUID `uuid` and the type `pack_type`, holding `files`.
    pub fn new(uuid: Uuid, pack_type: PackType, files: &[(&str, &str)]) -> Files {
        Files {
            id: PackIdVersion::new(uuid, SemVersion::new(1, 0, 0), pack_type),
            files: files
                .iter()
                .map(|(path, text)| {
                    (
                        PackPath::new(path).expect("a pack path"),
                        Bytes::from((*text).to_owned()),
                    )
                })
                .collect(),
        }
    }
}

impl PieceSource for Files {
    fn id(&self) -> &PackIdVersion {
        &self.id
    }

    fn name(&self) -> &'static str {
        "the pack"
    }

    fn paths(&self) -> impl Iterator<Item = &PackPath> + '_ {
        self.files.keys()
    }

    fn read(&self, path: &PackPath) -> Result<Bytes, std::io::ErrorKind> {
        self.files
            .get(path)
            .cloned()
            .ok_or(std::io::ErrorKind::NotFound)
    }
}

/// A `persona_piece` pack (a Marketplace piece) with `files`.
pub fn piece_pack(files: &[(&str, &str)]) -> Files {
    Files::new(PIECE_PACK, PackType::PersonaPiece, files)
}

/// The client's built-in persona pack (a resource pack with its UUID) with `files`.
pub fn builtin_pack(files: &[(&str, &str)]) -> Files {
    Files::new(BUILTIN_PACK, PackType::Resource, files)
}

/// An ordinary resource pack with `files`.
pub fn ordinary_pack(files: &[(&str, &str)]) -> Files {
    Files::new(ORDINARY_PACK, PackType::Resource, files)
}

/// An ordinary behaviour pack with `files`.
pub fn behavior_pack(files: &[(&str, &str)]) -> Files {
    Files::new(ORDINARY_PACK, PackType::Behavior, files)
}

/// The pieces of `pack`.
pub fn load(pack: &Files) -> PersonaPieces {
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

/// The meta file of the piece every test below `pieces/hat` builds.
pub const META: &str = "pieces/hat/hat.meta.json";
/// The store-info file beside it.
pub const STORE: &str = "pieces/hat/hat.store_info.json";
/// The pack-wide name of the piece `hat`.
pub const HAT_NAME: &str = "persona.hat.title=Hat\n";
/// The pack-wide names: `hat`, and the store name `cool_hat`.
pub const NAMES: &str = "persona.hat.title=Hat\npersona.cool_hat.title=Cool Hat\n";
/// A piece id of the built-in pack.
pub const FIRST: &str = "4c8ae710-df2e-47cd-814d-cc7bf21a3d67";
/// Another piece id of the built-in pack.
pub const SECOND: &str = "5c8ae710-df2e-47cd-814d-cc7bf21a3d67";
/// The members every hair piece needs, ahead of a hat's own.
pub const HAIR: &str = r#""piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "hat", "piece_type": "persona_hair""#;

/// A hair piece named `hat` with `members`, loaded from a piece pack.
pub fn hat_with(members: &str) -> PersonaPieces {
    load_hat(&meta(members))
}

/// The meta file `text` as the piece `pieces/hat`, loaded from a piece pack.
pub fn load_hat(text: &str) -> PersonaPieces {
    let pack = piece_pack(&[(META, text), ("texts/en_US.lang", HAT_NAME)]);
    PersonaPiece::load_all(&pack)
}

/// The findings of `pieces`, each line with the meta file's name cut off.
pub fn found(pieces: &PersonaPieces) -> Vec<String> {
    lines(pieces)
        .into_iter()
        .map(|line| line.replace(&format!(" {META}"), ""))
        .collect()
}

/// The first finding of `pieces` whose line contains `wanted`.
pub fn first(pieces: &PersonaPieces, wanted: &str) -> Diagnostic {
    pieces
        .report()
        .find(|found| line(found).contains(wanted))
        .unwrap_or_else(|| panic!("no {wanted} in {:?}", lines(pieces)))
        .clone()
}

/// The message of the first finding whose line contains `wanted`.
pub fn text_of(pieces: &PersonaPieces, wanted: &str) -> String {
    pieces
        .report()
        .find(|found| line(found).contains(wanted))
        .map_or_else(|| panic!("no {wanted} in {:?}", lines(pieces)), message)
}

/// The error findings of the rejected meta file of `pieces` ([`refused_at`]).
pub fn refused(pieces: &PersonaPieces) -> Vec<String> {
    refused_at(pieces, META)
}

/// The metadata of the one piece of `pieces`.
pub fn value(pieces: &PersonaPieces) -> &PieceMetadata {
    only(pieces).meta.value()
}

/// A hair piece whose one geometry source names `geometry.hat`, with `files` beside it.
pub fn with_geometry(files: &[(&str, &str)]) -> PersonaPieces {
    hat(
        &meta(r#""geometry_sources": [{ "geometry": "geometry.hat" }]"#),
        files,
    )
}

/// One animation source, `animation.wave` of `wave.animation.json`.
pub const WAVE: &str = r#"[{ "name": "animation.wave", "animationFile": "wave.animation.json" }]"#;

/// An emote piece with `sources` as its `animation_sources` and `files` beside it.
pub fn emote(sources: &str, files: &[(&str, &str)]) -> PersonaPieces {
    hat(
        &format!(
            r#"{{ "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "hat", "piece_type": "persona_emote", "animation_sources": {sources} }}"#
        ),
        files,
    )
}

/// A hair piece named `a` with the store-info `store`, in a pack that names `a` and `b`.
pub fn with_store(store: &str) -> PersonaPieces {
    let pack = piece_pack(&[
        (
            META,
            r#"{ "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "a", "piece_type": "persona_hair" }"#,
        ),
        (STORE, store),
        ("textures/x.png", "png"),
        ("texts/en_US.lang", "persona.a.title=A\npersona.b.title=B\n"),
    ]);
    load(&pack)
}

/// A pack that refuses to read `unreadable` and records every read.
pub struct Watched<'a> {
    pack: &'a Files,
    unreadable: &'a [&'a str],
    read: std::cell::RefCell<Vec<String>>,
}

impl<'a> Watched<'a> {
    pub fn new(pack: &'a Files, unreadable: &'a [&'a str]) -> Self {
        Watched {
            pack,
            unreadable,
            read: std::cell::RefCell::new(Vec::new()),
        }
    }

    /// The paths read so far, sorted.
    pub fn reads(&self) -> Vec<String> {
        let mut read = self.read.borrow().clone();
        read.sort();
        read
    }

    /// The paths read so far, in the order of the reads.
    pub fn reads_in_order(&self) -> Vec<String> {
        self.read.borrow().clone()
    }
}

impl PieceSource for Watched<'_> {
    fn id(&self) -> &PackIdVersion {
        self.pack.id()
    }

    fn name(&self) -> &str {
        self.pack.name()
    }

    fn paths(&self) -> impl Iterator<Item = &PackPath> + '_ {
        self.pack.paths()
    }

    fn read(&self, path: &PackPath) -> Result<Bytes, std::io::ErrorKind> {
        self.read.borrow_mut().push(path.as_str().to_owned());
        if self.unreadable.contains(&path.as_str()) {
            Err(std::io::ErrorKind::PermissionDenied)
        } else {
            self.pack.read(path)
        }
    }
}

/// The folder the 66 files are copied to.
fn vanilla_pieces() -> PathBuf {
    bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR")).join("vanilla")
}

/// Every `*.meta.json` below `dir`, by path.
fn meta_files(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).expect("the fixture folder") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            found.extend(meta_files(&path));
        } else if path.to_string_lossy().ends_with(".meta.json") {
            found.push(path);
        }
    }
    found.sort();
    found
}

/// Each vanilla meta file as the reader takes it: its name, its text and the document read.
pub fn vanilla_documents() -> Vec<(String, String, Document<PieceMetadata>)> {
    let root = vanilla_pieces();
    meta_files(&root)
        .into_iter()
        .map(|path| {
            let name = path
                .strip_prefix(&root)
                .expect("below the root")
                .to_string_lossy()
                .replace('\\', "/");
            let text = std::fs::read_to_string(&path).expect("the file");
            let document = PieceMetadata::parse(
                &PackPath::new(&format!("pieces/{name}")).expect("a pack path"),
                text.as_bytes(),
                &LoadContext::detached(),
            )
            .unwrap_or_else(|rejected| panic!("{name}: {:?}", rejected.diagnostics));
            (name, text, document)
        })
        .collect()
}
