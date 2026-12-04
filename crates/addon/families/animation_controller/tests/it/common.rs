//! What the animation controller tests share: pack contexts of either side, loading one file,
//! documents built from a state, finding diagnostics by code and vanilla text, and the fixture
//! files.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use std::sync::Arc;

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::{LoadContext, LoadOptions};
use bedrock_addon_core::molang::RawVersion;
use bedrock_addon_core::pack_identity::{PackPath, PackType};
use bedrock_addon_core::version::MinEngineVersion;
use bedrock_addon_family_animation_controller::{AnimationControllerFile, State};
use uuid::Uuid;

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use bedrock_addon_test_support::{clean, lines, loaded, rejected, round_trip};

/// The text of a wrong JSON type, before the types the schema allows.
pub const TYPE_ERROR: &str = "unknown child schema option type.  Allowed types: ";

/// The path the single-file tests load their document as.
pub const PATH: &str = "animation_controllers/x.json";

/// The path of state `default` of [`ctrl`]'s controller.
pub const STATE: &str = "animation_controllers/controller.animation.x/states/default";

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

/// A resource pack at 1.16.0 without the Molang compile check: the upgrade fixtures use
/// placeholder queries (`query.x`), which name no real query.
pub fn unchecked() -> LoadContext {
    #[cfg_attr(not(feature = "molang"), allow(unused_mut))]
    let mut cx = rp(1, 16, 0);
    #[cfg(feature = "molang")]
    {
        cx.molang = None;
    }
    cx
}

/// Loads `text` as a controller file.
pub fn controller(
    text: &str,
    cx: &LoadContext,
) -> Result<Document<AnimationControllerFile>, Rejected> {
    AnimationControllerFile::parse(&PackPath::from_static(PATH), text.as_bytes(), cx)
}

/// A file of `version` with controller `controller.animation.x`, state `default` = `state` and
/// a second state `idle`.
pub fn ctrl(version: &str, state: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "animation_controllers": {{"controller.animation.x": {{"initial_state": "default", "states": {{"default": {state}, "idle": {{}}}}}}}}}}"#
    )
}

/// A 1.10.0 file whose controller `controller.animation.x` has `states` and no
/// `initial_state`.
pub fn no_initial(states: &str) -> String {
    format!(
        r#"{{"format_version": "1.10.0", "animation_controllers": {{"controller.animation.x": {{"states": {states}}}}}}}"#
    )
}

/// State `default` of [`ctrl`]'s controller.
pub fn state(file: &AnimationControllerFile) -> &State {
    &file.animation_controllers["controller.animation.x"].states["default"]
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
