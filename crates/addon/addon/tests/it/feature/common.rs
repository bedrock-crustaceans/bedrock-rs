//! What the scatter tests share: a context, loading one feature file and the documents built
//! from members. Only the scatter module uses them, and it builds with the `feature_rules` family.

#![cfg(feature = "feature_rules")]

use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_feature::Feature;

/// A third-party behaviour pack at the engine version.
pub fn cx() -> LoadContext {
    LoadContext::detached()
}

/// Loads `json` as a feature file.
pub fn load(json: &str, cx: &LoadContext) -> Result<Document<Feature>, Rejected> {
    Feature::parse(
        &PackPath::from_static("features/test.json"),
        json.as_bytes(),
        cx,
    )
}

/// Loads `json`, which must load.
#[track_caller]
pub fn loads(json: &str, cx: &LoadContext) -> Document<Feature> {
    match load(json, cx) {
        Ok(document) => document,
        Err(rejected) => panic!("rejected: {:#?}", rejected.diagnostics),
    }
}

/// A document of `version` with the payload `key` holding `members` (a JSON object's members
/// after the description of `demo:x`).
pub fn doc(version: &str, key: &str, members: &str) -> String {
    let sep = if members.trim().is_empty() { "" } else { ", " };
    format!(
        r#"{{"format_version": "{version}", "minecraft:{key}": {{"description": {{"identifier": "demo:x"}}{sep}{members}}}}}"#
    )
}
