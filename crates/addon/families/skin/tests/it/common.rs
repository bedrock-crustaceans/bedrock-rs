//! What the skin tests share: skin lists built from entries, the two ways a list is read and
//! the findings shown the way the content log prints them.

#![allow(dead_code, reason = "each test module uses part of the helpers")]

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_core::document::{Content, Document};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_skin::SkinPack;

pub use bedrock_addon_test_support::json;

/// The example pack of learn.microsoft.com "Create a skin pack".
pub const DOCS: &str = r#"{
  "skins": [
    { "localization_name": "TemplateSkin1", "geometry": "geometry.humanoid.customSlim",
      "texture": "skin1.png", "type": "free" },
    { "localization_name": "TemplateSkin2", "geometry": "geometry.humanoid.custom",
      "texture": "skin2.png", "type": "free" }
  ],
  "serialize_name": "TemplateSkinPack",
  "localization_name": "TemplateSkinPack"
}"#;

/// `skins.json` read on its own: every skin is kept, whatever files the pack has.
pub fn parse(text: &str) -> Document<SkinPack> {
    SkinPack::parse(
        &PackPath::from_static("skins.json"),
        text.as_bytes(),
        &LoadContext::detached(),
    )
    .expect("a skin list")
}

/// `skins.json` loaded as the game loads the pack, against its `geometry.json` and files.
pub fn load(text: &str, geometry: Option<&str>, paths: &[&str]) -> Document<SkinPack> {
    SkinPack::load(
        Some(text.as_bytes()),
        geometry.map(str::as_bytes),
        paths.iter().copied(),
        &LoadContext::detached(),
    )
    .expect("the pack loads")
}

/// A pack named `p` with the given skin entries.
pub fn pack(skins: &str) -> String {
    format!(r#"{{ "serialize_name": "p", "localization_name": "p", "skins": [{skins}] }}"#)
}

/// A skin entry named `a` with its texture `a.png`, and the extra `members`.
pub fn skin(members: &str) -> String {
    format!(
        r#"{{ "localization_name": "a", "geometry": "geometry.humanoid.custom", "texture": "a.png"{members} }}"#
    )
}

/// The names of the skins a document kept, in order.
pub fn names(doc: &Document<SkinPack>) -> Vec<String> {
    doc.skins
        .iter()
        .flatten()
        .map(|skin| skin.name().into_owned())
        .collect()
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
