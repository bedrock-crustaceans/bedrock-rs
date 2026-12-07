//! What the animation tests share: pack contexts of either side, loading one file, finding
//! diagnostics by code and vanilla text, and the fixture files.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use std::sync::Arc;

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::{LoadContext, LoadOptions};
use bedrock_addon_core::molang::RawVersion;
use bedrock_addon_core::pack_identity::{PackPath, PackType};
use bedrock_addon_core::version::MinEngineVersion;
use bedrock_addon_family_animation::{Animation, AnimationFile};
use uuid::Uuid;

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use bedrock_addon_test_support::{clean, lines, loaded, rejected, round_trip, with_code};

/// The text of a wrong JSON type, before the types the schema allows.
pub const TYPE_ERROR: &str = "unknown child schema option type.  Allowed types: ";

/// A context of a pack of `pack_type` with `min_engine_version` `version` (`None`: absent), the
/// Molang compile check on when the feature is.
pub fn context(pack_type: PackType, version: Option<(u16, u16, u16)>) -> LoadContext {
    let mut cx = LoadContext::for_pack(
        &LoadOptions::default(),
        Uuid::from_u128(7),
        pack_type,
        version.map(|(a, b, c)| MinEngineVersion::new(a, b, c)),
        false,
    );
    cx.molang_version =
        bedrock_addon_core::molang::pack_molang_version(cx.min_engine_version.as_ref());
    #[cfg(feature = "molang")]
    {
        cx.molang = Some(Arc::new(bedrock_addon_core::molang::MolangCheck::new()));
    }
    let _ = Arc::<()>::new;
    cx
}

/// A behaviour pack at `min_engine_version` `a.b.c`.
pub fn bp(a: u16, b: u16, c: u16) -> LoadContext {
    context(PackType::Behavior, Some((a, b, c)))
}

/// A resource pack at `min_engine_version` `a.b.c`.
pub fn rp(a: u16, b: u16, c: u16) -> LoadContext {
    context(PackType::Resource, Some((a, b, c)))
}

/// Loads `text` as an animation file.
pub fn animation(text: &str, cx: &LoadContext) -> Result<Document<AnimationFile>, Rejected> {
    AnimationFile::parse(
        &PackPath::from_static("animations/x.json"),
        text.as_bytes(),
        cx,
    )
}

/// An animation file of `version` with one animation `animation.x` of `body`.
pub fn file(version: &str, body: &str) -> String {
    format!(r#"{{"format_version": "{version}", "animations": {{"animation.x": {body}}}}}"#)
}

/// [`file`] at 1.8.0, the version vanilla's own files use.
pub fn anim(body: &str) -> String {
    file("1.8.0", body)
}

/// The animation `animation.x` of `file`.
pub fn the(file: &AnimationFile) -> &Animation {
    &file.animations["animation.x"]
}

/// The Molang version of a pack at `min_engine_version` `a.b.c`.
pub fn pack_molang(a: u16, b: u16, c: u16) -> RawVersion {
    RawVersion::from(MinEngineVersion::new(a, b, c).molang_version())
}

/// The finding with code `name` and severity, if any.
pub fn find<'d>(d: &'d Diagnostics, name: &str, severity: Severity) -> Option<&'d Diagnostic> {
    d.iter()
        .find(|f| f.code.id() == name && f.severity == severity)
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

/// Requires a finding with code `name` and `severity` at the JSON path `path`.
#[track_caller]
pub fn expect_at(d: &Diagnostics, name: &str, severity: Severity, path: &str) {
    assert!(
        d.iter().any(|f| f.code.id() == name
            && f.severity == severity
            && f.location.json_path.to_string() == path),
        "no {severity:?} {name} at {path} in\n{}",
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

/// A fixture file's text.
pub fn fixture(name: &str) -> String {
    let path = bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR")).join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"))
}
