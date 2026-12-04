//! What the render controller tests share: contexts per `min_engine_version`, finding
//! diagnostics by code and vanilla text, the fixture files and the documents built from
//! members. `bedrock_addon`'s stack tests include this file too.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use std::sync::Arc;

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::{LoadContext, LoadOptions};
use bedrock_addon_core::pack_identity::{PackPath, PackType};
use bedrock_addon_core::version::MinEngineVersion;
use bedrock_addon_family_render_controller::{RenderController, RenderControllerFile};
use uuid::Uuid;

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use bedrock_addon_test_support::{clean, loaded, rejected, round_trip};

/// A resource pack's context at `min_engine_version` `version` (`None`: one that did not
/// parse, Molang version −1), the Molang compile check on when the feature is.
pub fn context(version: Option<(u16, u16, u16)>) -> LoadContext {
    #[cfg_attr(not(feature = "molang"), allow(unused_mut))]
    let mut cx = LoadContext::for_pack(
        &LoadOptions::default(),
        Uuid::from_u128(7),
        PackType::Resource,
        version.map(|(a, b, c)| MinEngineVersion::new(a, b, c)),
        false,
    );
    #[cfg(feature = "molang")]
    {
        cx.molang = Some(Arc::new(bedrock_addon_core::molang::MolangCheck::new()));
    }
    let _ = Arc::<()>::new;
    cx
}

/// A resource pack at `min_engine_version` `a.b.c`.
pub fn rp(a: u16, b: u16, c: u16) -> LoadContext {
    context(Some((a, b, c)))
}

/// A resource pack at 1.21.100 without the Molang compile check.
pub fn unchecked() -> LoadContext {
    #[cfg_attr(not(feature = "molang"), allow(unused_mut))]
    let mut cx = rp(1, 21, 100);
    #[cfg(feature = "molang")]
    {
        cx.molang = None;
    }
    cx
}

/// One finding as a line: severity, code name, path and text.
pub fn line(f: &Diagnostic) -> String {
    let detail = f.detail.as_deref().map(ToString::to_string);
    format!(
        "{:?} {} {} {}{}",
        f.severity,
        f.code.id(),
        f.location.json_path,
        f.code,
        detail.unwrap_or_default()
    )
}

/// The findings, one line each.
pub fn lines(d: &Diagnostics) -> Vec<String> {
    d.iter().map(line).collect()
}

/// The finding with code `name` and severity, if any.
pub fn find<'d>(d: &'d Diagnostics, name: &str, severity: Severity) -> Option<&'d Diagnostic> {
    d.iter()
        .find(|f| f.code.id() == name && f.severity == severity)
}

/// How many findings have code `name` and `severity`.
pub fn count(d: &Diagnostics, name: &str, severity: Severity) -> usize {
    d.iter()
        .filter(|f| f.code.id() == name && f.severity == severity)
        .count()
}

/// Requires a finding with code `name`, `severity` and vanilla's `text` exactly.
#[track_caller]
pub fn expect(d: &Diagnostics, name: &str, severity: Severity, text: &str) {
    assert!(
        d.iter()
            .any(|f| f.code.id() == name && f.severity == severity && f.code.to_string() == text),
        "no {severity:?} {name} \"{text}\" in\n{}",
        lines(d).join("\n")
    );
}

/// Requires a finding with code `name`, `severity` and `text` at the JSON path `at`.
#[track_caller]
pub fn expect_at(d: &Diagnostics, name: &str, severity: Severity, text: &str, at: &str) {
    assert!(
        d.iter().any(|f| f.code.id() == name
            && f.severity == severity
            && f.code.to_string() == text
            && f.location.json_path.to_string() == at),
        "no {severity:?} {name} \"{text}\" at {at} in\n{}",
        lines(d).join("\n")
    );
}

/// Requires a finding with code `name` and `severity` whose text starts with `prefix`.
#[track_caller]
pub fn expect_prefix(d: &Diagnostics, name: &str, severity: Severity, prefix: &str) {
    assert!(
        d.iter().any(|f| f.code.id() == name
            && f.severity == severity
            && f.code.to_string().starts_with(prefix)),
        "no {severity:?} {name} \"{prefix}…\" in\n{}",
        lines(d).join("\n")
    );
}

/// Requires a finding whose whole line (code text and detail) contains `needle`.
#[track_caller]
pub fn expect_line(d: &Diagnostics, name: &str, severity: Severity, needle: &str) {
    assert!(
        d.iter()
            .any(|f| f.code.id() == name && f.severity == severity && line(f).contains(needle)),
        "no {severity:?} {name} with \"{needle}\" in\n{}",
        lines(d).join("\n")
    );
}

/// Requires no finding at all.
#[track_caller]
pub fn silent(d: &Diagnostics) {
    assert!(d.is_empty(), "{}", lines(d).join("\n"));
}

/// A fixture file's text, from this family's `tests/fixtures` (by name, so that the file reads
/// the same folder from `bedrock_addon`'s tests).
pub fn fixture(name: &str) -> String {
    let path = bedrock_addon_test_support::fixture::of("families/render_controller").join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The start of the text of a value of the wrong type.
pub const TYPE_ERROR: &str = "unknown child schema option type.  Allowed types: ";
/// The text of an empty array where one element is required.
pub const NO_ELEMENT: &str = "Required child  not found";

/// Loads `text` as `render_controllers/x.json`.
pub fn parse(text: &str, cx: &LoadContext) -> Result<Document<RenderControllerFile>, Rejected> {
    RenderControllerFile::parse(
        &PackPath::from_static("render_controllers/x.json"),
        text.as_bytes(),
        cx,
    )
}

/// A file at 1.8.0 holding `controllers` (the members of `render_controllers`).
pub fn file(controllers: &str) -> String {
    format!(r#"{{"format_version": "1.8.0", "render_controllers": {{{controllers}}}}}"#)
}

/// `controller.render.test` with the three members of vanilla's unit test and `more`.
pub fn test_controller(more: &str) -> String {
    let more = if more.is_empty() {
        String::new()
    } else {
        format!(", {more}")
    };
    format!(
        r#""controller.render.test": {{"geometry": "Geometry.default", "materials": [{{"*": "Material.default"}}], "textures": ["Texture.default"]{more}}}"#
    )
}

/// A valid sibling.
pub const OK: &str =
    r#""controller.render.ok": {"geometry": "Geometry.default", "textures": ["Texture.default"]}"#;

/// A file whose one controller has `more` beside the three usual members.
pub fn with(more: &str) -> String {
    file(&test_controller(more))
}

/// The controller `controller.render.test` of `document`.
pub fn test_of(document: &Document<RenderControllerFile>) -> &RenderController {
    &document.render_controllers["controller.render.test"]
}

/// A file whose comment's apostrophe stops the fold before everything else, so the controller
/// key, a bone pattern, an array name and the Molang identifiers keep their capitals.
pub const UNFOLDED: &str = "{\"format_version\": \"1.8.0\", \"render_controllers\": {\n// it's\n\"controller.render.Foo\": {\n\"arrays\": {\"textures\": {\"array.Skins\": [\"Texture.A\"]}},\n\"geometry\": \"Geometry.Default\",\n\"materials\": [{\"Head*\": \"Material.Default\"}],\n\"textures\": [\"array.Skins[Q.Variant]\", \"Q.Get_Name == 'Toast' ? Texture.T : Texture.A\"]}}}";

/// `text` with each ASCII capital as the JSON escape the game's fold does not reach.
pub fn esc(text: &str) -> String {
    let backslash = char::from(92_u8);
    text.chars()
        .map(|c| {
            if c.is_ascii_uppercase() {
                format!("{backslash}u{:04x}", u32::from(c))
            } else {
                c.to_string()
            }
        })
        .collect()
}

/// The text of an expression, empty for a constant.
pub fn expr(value: &bedrock_addon_core::molang::Molang) -> &str {
    value.source().map_or("", |s| s.as_str())
}
