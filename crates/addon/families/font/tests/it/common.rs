//! What the font tests share: the two lists read from text, findings as tuples, the binary
//! files built from their parts, and the fixture files.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_core::document::{Content, Document};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_font::{EmoticonList, FontMetadata};

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use bedrock_addon_test_support::{as_authored, json};

/// A `ttf` font named `T` whose file is `font/t`.
pub const TTF: &str = r#"{ "font_format": "ttf", "font_name": "T", "font_file": "font/t" }"#;

/// The bytes of the fixture at `path`, below this crate's `tests/fixtures`.
pub fn fixture(path: &str) -> Vec<u8> {
    let root = bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR"));
    std::fs::read(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// `text` read as a `font/font_metadata.json` that loads.
pub fn metadata(text: &str) -> Document<FontMetadata> {
    FontMetadata::parse(
        &PackPath::from_static("font/font_metadata.json"),
        text.as_bytes(),
        &LoadContext::detached(),
    )
    .expect("a font list")
}

/// The findings `text` is refused with as a `font/font_metadata.json`, as
/// `(code, severity, text)`.
pub fn refused(text: &str) -> Vec<(&'static str, Severity, String)> {
    FontMetadata::parse(
        &PackPath::from_static("font/font_metadata.json"),
        text.as_bytes(),
        &LoadContext::detached(),
    )
    .expect_err("refused")
    .diagnostics
    .iter()
    .map(shown)
    .collect()
}

/// A font list with `fonts` and `aliases` as the two arrays' contents.
pub fn list(fonts: &str, aliases: &str) -> Document<FontMetadata> {
    metadata(&format!(
        r#"{{ "version": 1, "fonts": [{fonts}], "font_aliases": [{aliases}] }}"#
    ))
}

/// A document's findings as `(code, severity, JSON path, text)`.
pub fn texts(doc: &Document<FontMetadata>) -> Vec<(String, Severity, String, String)> {
    doc.diagnostics()
        .iter()
        .map(|d| {
            (
                d.code.id().to_owned(),
                d.severity,
                d.location.json_path.to_string(),
                d.code.to_string(),
            )
        })
        .collect()
}

/// `text` read as a `font/emoticons.json` that loads.
pub fn emoticons(text: &str) -> Document<EmoticonList> {
    EmoticonList::parse(
        &PackPath::from_static("font/emoticons.json"),
        text.as_bytes(),
        &LoadContext::detached(),
    )
    .expect("an emoticon list")
}

/// The start of a PNG file of the given size.
pub fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR".to_vec();
    bytes.extend(width.to_be_bytes());
    bytes.extend(height.to_be_bytes());
    bytes.extend([8, 6, 0, 0, 0]);
    bytes
}

/// A `.fontdata` file: the header, then the advances.
pub fn fontdata(header: u32, advances: &[f32]) -> Vec<u8> {
    let mut bytes = header.to_le_bytes().to_vec();
    for advance in advances {
        bytes.extend(advance.to_le_bytes());
    }
    bytes
}

/// A finding as `(code name, severity, text)`.
pub fn shown(diagnostic: &Diagnostic) -> (&'static str, Severity, String) {
    (
        diagnostic.code.id(),
        diagnostic.severity,
        diagnostic.code.to_string(),
    )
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

/// The game's own `font/font_metadata.json` (gdk-retail 1.26.45
/// `resource_packs/vanilla/font/font_metadata.json`, unchanged): its text and the list it reads
/// as.
pub fn vanilla_font_list() -> (String, Document<FontMetadata>) {
    let bytes = fixture("vanilla_1_26_45/font_metadata.json");
    let text = String::from_utf8(bytes).expect("UTF-8");
    let doc = metadata(&text);
    (text, doc)
}

/// The vanilla metrics of the smooth font's page `41` (gdk-retail 1.26.45
/// `resource_packs/vanilla/font/smooth/smooth_41.fontdata`, unchanged).
pub fn vanilla_page_41() -> Vec<u8> {
    fixture("vanilla_1_26_45/smooth/smooth_41.fontdata")
}

/// Nine aliases, seven of which the game drops: a font without a reference, ranges whose
/// bounds are no integers, no fonts, no `alias`, `fonts` that is no array, a reference that is
/// no string. `C` keeps wrongly typed ranges and language code, `G` has both `null`.
pub fn alias_failures() -> Document<FontMetadata> {
    list(
        TTF,
        r#"{ "alias": "A", "fonts": [{ "font_reference": "T" }, { "font_scale": 1.0 }] },
           { "alias": "B", "fonts": [{ "font_reference": "T", "font_ranges": [{ "first": 0, "last": "9" }] }] },
           { "alias": "C", "fonts": [{ "font_reference": "T", "font_ranges": 5, "font_language_code": 3 }] },
           { "alias": "D", "fonts": [] },
           { "fonts": [{ "font_reference": "T" }] },
           { "alias": "E", "fonts": { "font_reference": "T" } },
           { "alias": "F", "fonts": [{ "font_reference": 4 }] },
           { "alias": "G", "fonts": [{ "font_reference": "T", "font_ranges": null, "font_language_code": null }] },
           { "alias": "H", "fonts": [{ "font_reference": "T", "font_ranges": [{ "first": 1.0, "last": 2 }] }] }"#,
    )
}

/// Four aliases whose scales are written as a decimal, as an integer, as a string and as
/// `null`.
pub fn scales_of_every_kind() -> Document<FontMetadata> {
    list(
        TTF,
        r#"{ "alias": "a", "font_scale_factor_override": 1.5, "fonts": [{ "font_reference": "T", "font_scale": 0.65 }] },
           { "alias": "b", "font_scale_factor_override": 2, "fonts": [{ "font_reference": "T", "font_scale": 1 }] },
           { "alias": "c", "font_scale_factor_override": "1.5", "fonts": [{ "font_reference": "T", "font_scale": null }] },
           { "alias": "d", "font_scale_factor_override": null, "fonts": [{ "font_reference": "T", "font_scale": 2.0 }] }"#,
    )
}

/// The numbers beyond a float, of both signs, with their sign.
pub const BEYOND_A_FLOAT: [(&str, f64); 4] = [
    ("1e999", 1.0),
    ("-1e999", -1.0),
    ("1e39", 1.0),
    ("-1e39", -1.0),
];

/// An alias whose override and whose font's scale are both `number`.
pub fn scale_of(number: &str) -> Document<FontMetadata> {
    list(
        TTF,
        &format!(
            r#"{{ "alias": "a", "font_scale_factor_override": {number}, "fonts": [{{ "font_reference": "T", "font_scale": {number} }}] }}"#
        ),
    )
}

/// An emoticon list of entries the game skips (the first five), names it never matches (a
/// space, the empty name) and one entry with an unknown member.
pub const SKIPPED_EMOTICONS: &str = r#"[{ "name": 1, "code": "0x1" }, { "name": "a", "code": 1 }, { "name": "b" }, "s", null,
            { "name": "has space", "code": "0x1" }, { "name": "", "code": "0x2" },
            { "name": "ok_9Z", "code": "0x3", "tag": true }]"#;

/// Three whole remapping records, `U+4EBA` mapped twice, then `U+0041`: `from` and `to`, each a
/// little-endian `u16`.
pub fn remapping_records() -> Vec<u8> {
    let mut bytes = Vec::new();
    for (from, to) in [(0x4EBA_u16, 0x2100_u16), (0x4EBA, 0x2101), (0x0041, 0x2100)] {
        bytes.extend(from.to_le_bytes());
        bytes.extend(to.to_le_bytes());
    }
    bytes
}
