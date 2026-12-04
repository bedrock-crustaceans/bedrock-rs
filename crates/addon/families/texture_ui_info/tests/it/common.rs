//! Helpers of the side-file tests: a file read on its own (`Content::parse`), the fixture files,
//! and the findings of what it gave.

#![allow(
    dead_code,
    reason = "a helper module shared by the test files of this folder; none of them uses every helper"
)]

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_texture_ui_info::{SliceSize, TextureUiInfo};

pub use bedrock_addon_test_support::json;

/// The text of the fixture file `path`, below this family's `tests/fixtures`.
pub fn fixture(path: &str) -> String {
    let file = bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(&file).unwrap_or_else(|error| panic!("{}: {error}", file.display()))
}

/// `text` read on its own as the side file at `path`.
pub fn read_at<T: Content>(path: &str, text: &str) -> Result<Document<T>, Rejected> {
    T::parse(
        &PackPath::new(path).unwrap(),
        text.as_bytes(),
        &LoadContext::detached(),
    )
}

/// `text` read as `textures/ui/x.json`; it must load.
pub fn parse(text: &str) -> Document<TextureUiInfo> {
    read_at::<TextureUiInfo>("textures/ui/x.json", text).expect("a side file")
}

/// The slice size and base size of a nine-slice description.
pub fn nineslice(doc: &Document<TextureUiInfo>) -> (Option<SliceSize>, Option<[f32; 2]>) {
    match doc.value() {
        TextureUiInfo::Nineslice(nineslice) => (nineslice.nineslice_size, nineslice.base_size),
        other => panic!("a nine-slice description, not {other:?}"),
    }
}

/// Findings as `(code name, severity)`, in order.
pub fn codes<'a>(
    diagnostics: impl IntoIterator<Item = &'a Diagnostic>,
) -> Vec<(&'static str, Severity)> {
    diagnostics
        .into_iter()
        .map(|d| (d.code.id(), d.severity))
        .collect()
}

/// Findings as `(code name, severity, JSON path)`, in order.
pub fn located<'a>(
    diagnostics: impl IntoIterator<Item = &'a Diagnostic>,
) -> Vec<(&'static str, Severity, String)> {
    diagnostics
        .into_iter()
        .map(|d| (d.code.id(), d.severity, d.location.json_path.to_string()))
        .collect()
}

/// Findings of `doc` as `(code name, severity, rendered text)`, in order.
pub fn texts(doc: &Document<TextureUiInfo>) -> Vec<(&'static str, Severity, String)> {
    doc.diagnostics()
        .iter()
        .map(|d| (d.code.id(), d.severity, d.code.to_string()))
        .collect()
}

/// An Aseprite sheet of two frames that passes every test.
pub const SHEET: &str = r#"{ "frames": [{ "frame": { "x": 0, "y": 0, "w": 8, "h": 8 }, "duration": 100 }, { "frame": { "x": 8, "y": 0, "w": 8, "h": 8 }, "duration": 50 }], "meta": { "image": "x.png", "size": { "w": 16, "h": 8 } } }"#;

/// Edits of [`SHEET`] (from, to) that each make one test of the sheet fail, with the member
/// the finding names.
pub const REJECTED_SHEETS: &[(&str, &str, &str)] = &[
    ("\"duration\": 100", "\"duration\": 0", "frames/0/duration"),
    ("\"duration\": 100", "\"duration\": -5", "frames/0/duration"),
    (
        "\"duration\": 100",
        "\"duration\": \"100\"",
        "frames/0/duration",
    ),
    ("\"duration\": 50", "\"duration\": 1.5", "frames/1/duration"),
    ("\"x\": 0", "\"x\": -1", "frames/0/frame/x"),
    (
        "\"y\": 0, \"w\": 8, \"h\": 8 }, \"duration\": 50",
        "\"y\": -1 }, \"duration\": 50",
        "frames/1/frame/y",
    ),
    (
        "\"x\": 8, \"y\": 0, \"w\": 8, \"h\": 8 }",
        "\"x\": 8 }",
        "frames/1/frame/y",
    ),
    ("\"x\": 8", "\"x\": \"8\"", "frames/1/frame/x"),
    (
        "\"frame\": { \"x\": 0, \"y\": 0, \"w\": 8, \"h\": 8 }",
        "\"frame\": 3",
        "frames/0/frame",
    ),
    ("\"image\": \"x.png\"", "\"image\": 3", "meta/image"),
    ("\"image\": \"x.png\", ", "", "meta/image"),
    (
        "\"size\": { \"w\": 16, \"h\": 8 }",
        "\"size\": [16, 8]",
        "meta/size",
    ),
    ("\"w\": 16", "\"w\": 16.5", "meta/size/w"),
    ("\"h\": 8 } }", "\"h\": \"8\" } }", "meta/size/h"),
    (
        "\"meta\": { \"image\": \"x.png\", \"size\": { \"w\": 16, \"h\": 8 } }",
        "\"meta\": 4",
        "meta",
    ),
];

/// `text` reads as a rejected sheet: no size, no frames, and one information at `member`.
#[track_caller]
pub fn rejected_sheet(text: &str, member: &str) {
    let doc = parse(text);
    assert!(
        matches!(doc.value(), TextureUiInfo::RejectedAseprite(_)),
        "{text}"
    );
    assert_eq!(doc.base_size(), [0.0, 0.0], "{text}");
    assert!(doc.frames().is_empty(), "{text}");
    assert_eq!(
        located(doc.diagnostics()),
        [("core/invalid_value", Severity::Info, member.to_owned())],
        "{text}"
    );
}
