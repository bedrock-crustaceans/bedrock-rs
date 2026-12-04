//! Helpers of the `blocks.json` tests: one pack's file read through the family's own loader,
//! and the findings of what it gave.

#![allow(
    dead_code,
    reason = "a helper module shared by the test files of this folder; none of them uses every helper"
)]

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_core::document::{Document, Registry};
use bedrock_addon_core::id::BlockId;
use bedrock_addon_core::load::{LoadContext, LoadOptions, StackCx, WalkFile};
use bedrock_addon_core::pack_identity::{PackPath, PackSide, PackType};
use bedrock_addon_family_block_client::{BlockClient, FaceTextures, LOADER};
use bedrock_addon_test_support::packs::stack_pack;

/// The text of the fixture file `path`, below this family's `tests/fixtures`.
pub fn fixture(path: &str) -> String {
    let file = bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(&file).unwrap_or_else(|error| panic!("{}: {error}", file.display()))
}

/// The registry the family's loader makes of one pack whose `blocks.json` is `text`: the pack
/// is the base game's when `base_game` is set. Every finding is located in `pack 0`.
pub fn read_in(text: &str, base_game: bool) -> Loaded {
    let mut cx = LoadContext::detached();
    cx.is_base_game_pack = base_game;
    let file = WalkFile {
        pack: stack_pack(0, PackType::Resource),
        side: PackSide::Resource,
        path: PackPath::from_static("blocks.json"),
        key: PackPath::from_static("blocks.json"),
        bytes: bytes::Bytes::from(text.to_owned().into_bytes()),
    };
    let parsed = vec![(LOADER.parse)(&file, &cx)];
    let options = LoadOptions::default();
    Loaded {
        registry: (LOADER.combine)(parsed, &StackCx::new(&options, &[])),
    }
}

/// Reads one user pack's `blocks.json`.
pub fn load_one(text: &str) -> Loaded {
    read_in(text, false)
}

/// Reads one base-game pack's `blocks.json`.
pub fn load_base(text: &str) -> Loaded {
    read_in(text, true)
}

/// A read file's registry.
pub struct Loaded {
    registry: Registry<BlockClient>,
}

impl Loaded {
    pub fn registry(&self) -> &Registry<BlockClient> {
        &self.registry
    }

    /// The block `id` (`minecraft:` may be left out).
    #[track_caller]
    pub fn block(&self, id: &str) -> &Document<BlockClient> {
        self.get(id)
            .unwrap_or_else(|| panic!("no block {id}: {:#?}", self.found()))
    }

    pub fn get(&self, id: &str) -> Option<&Document<BlockClient>> {
        self.registry.get(&block_id(id))
    }

    /// The six face textures of `id`, up, down, north, south, west, east.
    #[track_caller]
    pub fn textures(&self, id: &str) -> [String; 6] {
        self.block(id).face_textures().map(str::to_owned)
    }

    /// Every finding of the registry.
    pub fn found(&self) -> Vec<Found> {
        self.registry.diagnostics().map(Found::of).collect()
    }

    /// The findings at warning level or above.
    pub fn problems(&self) -> Vec<Found> {
        self.found()
            .into_iter()
            .filter(|f| f.severity >= Severity::Warning)
            .collect()
    }
}

/// A block identifier; a bare name is a vanilla block's.
pub fn block_id(id: &str) -> BlockId {
    if id.contains(':') {
        BlockId::parse(id)
    } else {
        BlockId::parse(format!("minecraft:{id}"))
    }
}

/// One finding, as the tests compare it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub code: &'static str,
    pub severity: Severity,
    /// The JSON path.
    pub at: String,
    /// Vanilla's text; empty for a finding of ours (`text: None`), which `Display` words itself.
    pub text: String,
    pub pack: String,
}

impl Found {
    pub fn of(f: &Diagnostic) -> Self {
        Self {
            code: f.code.id(),
            severity: f.severity,
            at: f.location.json_path.to_string(),
            text: if f.code.vanilla().is_some() {
                f.code.to_string()
            } else {
                String::new()
            },
            pack: f
                .location
                .pack
                .as_ref()
                .map_or_default(|pack| pack.name().to_owned()),
        }
    }
}

/// A finding of ours (no vanilla text) in the read pack.
pub fn ours(code: &'static str, severity: Severity, at: &str) -> Found {
    Found {
        code,
        severity,
        at: at.to_owned(),
        text: String::new(),
        pack: "pack 0".to_owned(),
    }
}

/// A finding with vanilla's `text` in the read pack.
pub fn vanilla(code: &'static str, severity: Severity, at: &str, text: &str) -> Found {
    Found {
        text: text.to_owned(),
        ..ours(code, severity, at)
    }
}

/// A file at 1.21.40 with `entries` (the members after `format_version`).
pub fn file(entries: &str) -> String {
    file_at(r#""1.21.40""#, entries)
}

/// A file whose `format_version` is the JSON `version`, with `entries`.
pub fn file_at(version: &str, entries: &str) -> String {
    if entries.trim().is_empty() {
        format!(r#"{{"format_version": {version}}}"#)
    } else {
        format!(r#"{{"format_version": {version}, {entries}}}"#)
    }
}

/// Six times `name`.
pub fn six(name: &str) -> [String; 6] {
    std::array::from_fn(|_| name.to_owned())
}

/// `FaceTextures::SixFaces` of up, down, north, south, west, east.
pub fn faces(names: [&str; 6]) -> FaceTextures {
    let [up, down, north, south, west, east] = names.map(str::to_owned);
    FaceTextures::SixFaces {
        up,
        down,
        north,
        south,
        west,
        east,
    }
}

pub const W: Severity = Severity::Warning;
pub const E: Severity = Severity::Error;
pub const I: Severity = Severity::Info;
