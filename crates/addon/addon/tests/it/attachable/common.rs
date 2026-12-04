//! What the attachable stack tests share: loading one file, the documents built from members,
//! the pack contexts and the family's fixture folder.

use std::path::PathBuf;
use std::sync::Arc;

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::{LoadContext, LoadOptions};
use bedrock_addon_core::pack_identity::{PackPath, PackType};
use bedrock_addon_core::version::MinEngineVersion;
use bedrock_addon_family_attachable::Attachable;
use uuid::Uuid;

pub use bedrock_addon_test_support::{line, loaded};

/// The path the single-file tests load their document as; vanilla's texts name it.
pub const PATH: &str = "attachables/x.json";

/// Loads `text` as an attachable file.
pub fn attachable(text: &str, cx: &LoadContext) -> Result<Document<Attachable>, Rejected> {
    Attachable::parse(&PackPath::from_static(PATH), text.as_bytes(), cx)
}

/// An attachable document of `version` whose description is `description` (a JSON object).
pub fn doc(version: &str, description: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:attachable": {{"description": {description}}}}}"#
    )
}

/// A description of `demo:ghost` with `members` after the identifier.
pub fn ghost(version: &str, members: &str) -> String {
    let comma = if members.is_empty() { "" } else { ", " };
    doc(
        version,
        &format!(r#"{{"identifier": "demo:ghost"{comma}{members}}}"#),
    )
}

/// The attachable fixture directory, which the family's crate owns.
pub fn fixtures() -> PathBuf {
    bedrock_addon_test_support::fixture::of("families/attachable")
}

/// A resource pack at `min_engine_version` `a.b.c`, the Molang compile check on when the
/// feature is.
pub fn rp(a: u16, b: u16, c: u16) -> LoadContext {
    let mut cx = LoadContext::for_pack(
        &LoadOptions::default(),
        Uuid::from_u128(7),
        PackType::Resource,
        Some(MinEngineVersion::new(a, b, c)),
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

/// The fixtures' context: `min_engine_version` 1.21.0.
pub fn cx() -> LoadContext {
    rp(1, 21, 0)
}

/// The finding with code `name` and severity, if any.
pub fn find<'d>(d: &'d Diagnostics, name: &str, severity: Severity) -> Option<&'d Diagnostic> {
    d.iter()
        .find(|f| f.code.id() == name && f.severity == severity)
}
