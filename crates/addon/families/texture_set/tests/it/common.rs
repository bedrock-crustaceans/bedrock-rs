//! Helpers of the texture-set tests: one pack's files read through the family's own loader,
//! the sets and findings it gives, and the expected findings the tests compare with.

#![allow(
    dead_code,
    reason = "a helper module shared by the test files of this folder; none of them uses every helper"
)]

use std::path::PathBuf;

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_core::document::{Content as _, Document};
use bedrock_addon_core::load::{
    ListedFile, LoadContext, LoadOptions, StackCx, StackPack, WalkFile,
};
use bedrock_addon_core::pack_identity::{PackOrigin, PackPath, PackSide, PackType};
use bedrock_addon_family_texture_set::{LOADER, Rgb, Rgba, TextureSet, TextureSets};
use bedrock_addon_test_support::files_below;
use bedrock_addon_test_support::packs::stack_pack;

/// The texture most fixtures are about, and its set.
pub const STONE: &str = "textures/blocks/stone";
pub const STONE_SET: &str = "textures/blocks/stone.texture_set.json";
/// The textures of the fixtures that hold two sets.
pub const A: &str = "textures/blocks/a";
pub const B: &str = "textures/blocks/b";
/// The payload member of every set.
pub const PAYLOAD: &str = "minecraft:texture_set";

/// The folder of fixture `name`: the root of one pack.
pub fn fixture_dir(name: &str) -> PathBuf {
    bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR")).join(name)
}

/// The text of `file` in fixture `name`.
pub fn fixture_text(name: &str, file: &str) -> String {
    let path = fixture_dir(name).join(file);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The sets the family's loader makes of one user pack holding `files` (path, bytes). The
/// pack lists every file and declares `pbr`, so the capability lints have nothing to say.
pub fn load_files(files: &[(&str, &[u8])]) -> Loaded {
    let pack = stack_pack(0, PackType::Resource);
    let cx = LoadContext::detached();
    let mut paths: Vec<PackPath> = files
        .iter()
        .map(|(path, _)| PackPath::new(path).expect("a pack path"))
        .collect();
    paths.sort_by(|a, b| a.as_str().cmp(b.as_str()));
    let listed = paths.iter().map(|path| ListedFile {
        path: path.clone(),
        key: path.clone(),
    });
    let mut entry = StackPack::new(pack.clone(), PackOrigin::User, cx.clone()).with_files(listed);
    entry.capabilities = vec!["pbr".into()];
    let parsed = files
        .iter()
        .filter_map(|(path, bytes)| {
            let path = PackPath::new(path).expect("a pack path");
            LOADER.walk.matches(&path)?;
            let file = WalkFile {
                pack: pack.clone(),
                side: PackSide::Resource,
                path: path.clone(),
                key: path,
                bytes: bytes::Bytes::from(bytes.to_vec()),
            };
            Some((LOADER.parse)(&file, &cx))
        })
        .collect();
    let options = LoadOptions::default();
    let packs = [entry];
    Loaded {
        sets: (LOADER.combine)(parsed, &StackCx::new(&options, &packs)),
    }
}

/// The sets of the pack in fixture `name`.
pub fn load_fixture(name: &str) -> Loaded {
    let files = files_below(&fixture_dir(name));
    let files: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(path, bytes)| (path.as_str(), bytes.as_slice()))
        .collect();
    load_files(&files)
}

/// The sets of a pack whose one file is `textures/blocks/stone.texture_set.json` with `text`.
pub fn load_stone(text: &str) -> Loaded {
    load_files(&[(STONE_SET, text.as_bytes())])
}

/// What the family's loader made of one pack.
pub struct Loaded {
    pub sets: TextureSets,
}

impl Loaded {
    /// The set beside `texture` that loaded.
    #[track_caller]
    pub fn set(&self, texture: &str) -> &Document<TextureSet> {
        self.sets
            .sets()
            .find_map(|(beside, set)| (beside == texture).then_some(set))
            .unwrap_or_else(|| panic!("{texture}: no set loaded: {:#?}", self.findings()))
    }

    /// The findings of the set beside `texture` that did not load.
    #[track_caller]
    pub fn rejected(&self, texture: &str) -> Vec<Rendered> {
        let rejected = self
            .sets
            .rejected_sets()
            .find_map(|(beside, rejected)| (beside == texture).then_some(rejected))
            .unwrap_or_else(|| panic!("{texture}: the set loads"));
        rendered(rejected.diagnostics.iter())
    }

    /// Every finding of the sets.
    pub fn findings(&self) -> Vec<Rendered> {
        rendered(self.sets.diagnostics())
    }
}

/// The path of the stone set.
pub fn stone_path() -> PackPath {
    PackPath::new(STONE_SET).unwrap()
}

/// A document of `version` with the payload members `layers`.
pub fn doc(version: &str, layers: &str) -> String {
    format!(r#"{{ "format_version": "{version}", "{PAYLOAD}": {{ {layers} }} }}"#)
}

/// The set `text` reads as, read on its own.
pub fn parse(text: &str) -> TextureSet {
    TextureSet::parse(&stone_path(), text.as_bytes(), &LoadContext::detached())
        .unwrap_or_else(|rejected| panic!("{rejected}"))
        .into_value()
}

/// The path of layer `key` in the document.
pub fn layer(key: &str) -> String {
    format!("{PAYLOAD}/{key}")
}

/// What a test compares of a finding: the code's name, the severity, the place in the document
/// and the rendered text.
pub type Rendered = (&'static str, Severity, String, String);

/// Every finding of `diagnostics`, in order.
pub fn rendered<'a>(diagnostics: impl IntoIterator<Item = &'a Diagnostic>) -> Vec<Rendered> {
    diagnostics
        .into_iter()
        .map(|finding| {
            (
                finding.code.id(),
                finding.severity,
                finding.location.json_path.to_string(),
                finding.code.to_string(),
            )
        })
        .collect()
}

/// One expected finding.
pub fn finding(code: &'static str, severity: Severity, at: &str, text: &str) -> Rendered {
    (code, severity, at.to_owned(), text.to_owned())
}

/// An expected error.
pub fn error(code: &'static str, at: &str, text: &str) -> Rendered {
    finding(code, Severity::Error, at, text)
}

/// An expected warning of the loader's: a version or parse failure.
pub fn warning(code: &'static str, at: &str, text: &str) -> Rendered {
    finding(code, Severity::Warning, at, text)
}

/// The line the client logs after a failed schema pass.
pub fn schema_failed() -> Rendered {
    error(
        "texture_set/set_schema_failed",
        "",
        "Failed to validate schema",
    )
}

/// The line the client logs after a failed post-validation (with its trailing space).
pub fn post_failed() -> Rendered {
    error(
        "texture_set/set_post_failed",
        "",
        "Failed to post-validate schema ",
    )
}

/// The value of the schema-failure line when a value fits none of the member's schema children
/// (`allowed` lists them, each after a space).
pub fn unknown_option(at: &str, allowed: &str) -> Rendered {
    error(
        "core/unknown_child_option",
        at,
        &format!("unknown child schema option type.  Allowed types:{allowed}"),
    )
}

/// The children of a colour layer.
pub const COLOUR_TYPES: &str = " 'color' 'string'";
/// The client logs nothing of its own for an unknown member; the text is ours.
pub const UNKNOWN: &str = "unrecognized field";
/// The text of a clamped channel, ours.
pub const CLAMPED: &str = "value clamped into its range";

/// Four channels from bytes.
pub fn rgba(r: u8, g: u8, b: u8, a: u8) -> Rgba {
    Rgba {
        r: r.into(),
        g: g.into(),
        b: b.into(),
        a: a.into(),
    }
}

/// Three channels from bytes.
pub fn rgb(r: u8, g: u8, b: u8) -> Rgb {
    Rgb {
        r: r.into(),
        g: g.into(),
        b: b.into(),
    }
}
