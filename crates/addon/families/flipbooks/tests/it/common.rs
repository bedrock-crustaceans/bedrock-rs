//! Helpers of the flipbook tests: one pack's `textures/flipbook_textures.json` read through the
//! family's own loader, what `rp.flipbooks()` gives for a stack of that one pack, and the
//! findings of what it gave.

#![allow(
    dead_code,
    reason = "a helper module shared by the test files of this folder; none of them uses every helper"
)]

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_core::document::{Content, Merged, RawLayer};
use bedrock_addon_core::load::{LoadContext, LoadOptions, StackCx, WalkFile};
use bedrock_addon_core::pack_identity::{PackPath, PackSide, PackType};
use bedrock_addon_family_flipbooks::{Flipbook, Flipbooks, LOADER};
use bedrock_addon_test_support::stack_pack;

/// The file's path in a resource pack.
pub const FILE: &str = "textures/flipbook_textures.json";

/// One entry whose every member but its texture and tile is written `null`.
pub const NULLS: &[u8] = br#"[{"flipbook_texture": "textures/x", "atlas_tile": "x", "atlas_index": null, "atlas_tile_variant": null, "ticks_per_frame": null, "replicate": null, "blend_frames": null}]"#;

/// The file's path, as a pack path.
pub fn path() -> PackPath {
    PackPath::from_static(FILE)
}

/// The file `bytes` read on its own as a document (`Content::parse`), not through the loader.
pub fn parse(bytes: &[u8]) -> Flipbooks {
    Flipbooks::parse(&path(), bytes, &LoadContext::detached())
        .unwrap_or_else(|rejected| panic!("{:?}", rejected.diagnostics))
        .into_value()
}

/// The bytes of the fixture `name`, a `.json` file below this family's `tests/fixtures`.
pub fn fixture(name: &str) -> Vec<u8> {
    let path = bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR"))
        .join(format!("{name}.json"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The flipbooks the family's loader makes of one pack whose file is `bytes`: the copy is
/// read as the walk reads it, then merged on its own. Every finding is located in `pack 0`.
pub fn load(bytes: &[u8]) -> Merged<Flipbooks, RawLayer> {
    let file = WalkFile {
        pack: stack_pack(0, PackType::Resource),
        side: PackSide::Resource,
        path: PackPath::from_static(FILE),
        key: PackPath::from_static(FILE),
        bytes: bytes::Bytes::copy_from_slice(bytes),
    };
    let parsed = vec![(LOADER.parse)(&file, &LoadContext::detached())];
    let options = LoadOptions::default();
    (LOADER.combine)(parsed, &StackCx::new(&options, &[]))
}

/// The flipbooks of the fixture `name`, read as one pack's file.
pub fn load_fixture(name: &str) -> Merged<Flipbooks, RawLayer> {
    load(&fixture(name))
}

/// The merged entries.
pub fn entries(flipbooks: &Merged<Flipbooks, RawLayer>) -> &[Flipbook] {
    &flipbooks.entries
}

/// The tiles of the merged entries, in order.
pub fn tiles(flipbooks: &Merged<Flipbooks, RawLayer>) -> Vec<&str> {
    entries(flipbooks)
        .iter()
        .map(Flipbook::atlas_tile)
        .collect()
}

/// What a test compares of a finding: the code's name, the severity, the place in the document
/// and the rendered text.
pub type Rendered = (&'static str, Severity, String, String);

/// Every finding of `flipbooks`, in order.
pub fn findings(flipbooks: &Merged<Flipbooks, RawLayer>) -> Vec<Rendered> {
    rendered(flipbooks.diagnostics())
}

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

/// The information a member of the wrong type gives at `at`.
pub fn invalid(at: &str) -> Rendered {
    finding("core/invalid_value", Severity::Info, at, "invalid value")
}

/// The information a `ticks_per_frame` below 1 gives at `at`.
pub fn clamped(at: &str) -> Rendered {
    finding(
        "core/clamped_value",
        Severity::Info,
        at,
        "value clamped into its range",
    )
}
