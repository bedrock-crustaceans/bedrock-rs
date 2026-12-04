//! What the deferred-settings stack tests share: the payload keys, the documents built from
//! members, and a document's origin and the findings as compared tuples.

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_core::document::Document;

pub const LIGHTING: &str = "minecraft:lighting_settings";
pub const WATER: &str = "minecraft:water_settings";
pub const ATMOSPHERE: &str = "minecraft:atmosphere_settings";
pub const GRADING: &str = "minecraft:color_grading_settings";
pub const CUBEMAP: &str = "minecraft:cubemap_settings";
pub const SHADOWS: &str = "minecraft:shadow_settings";
pub const PBR: &str = "minecraft:pbr_fallback_settings";
pub const LOCAL: &str = "minecraft:local_light_settings";

/// A document at `version` whose payload `key` has `members` (a JSON object's members).
pub fn doc(version: &str, key: &str, members: &str) -> String {
    format!(r#"{{"format_version": "{version}", "{key}": {{{members}}}}}"#)
}

/// `members` after a `description` naming `identifier`.
pub fn named(identifier: &str, members: &str) -> String {
    let comma = if members.is_empty() { "" } else { ", " };
    format!(r#""description": {{"identifier": "{identifier}"}}{comma}{members}"#)
}

/// `(pack index, path)` of a document's origin.
pub fn origin<T>(document: &Document<T>) -> (Option<usize>, &str) {
    (
        document.origin().pack.index(),
        document.origin().path.as_str(),
    )
}

/// `(code name, pack index, file path, message)` of each finding of `severity`.
pub fn located<'a>(
    d: impl IntoIterator<Item = &'a Diagnostic>,
    severity: Severity,
) -> Vec<(&'static str, Option<usize>, String, String)> {
    d.into_iter()
        .filter(|f| f.severity == severity)
        .map(|f| {
            (
                f.code.id(),
                f.location
                    .pack
                    .as_ref()
                    .and_then(bedrock_addon_core::pack_identity::PackRef::index),
                f.location.path.as_ref().map_or_default(ToString::to_string),
                f.code.to_string(),
            )
        })
        .collect()
}
