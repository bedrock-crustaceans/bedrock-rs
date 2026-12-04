//! What the client entity tests share: resource-pack contexts, loading one file, finding
//! diagnostics by code and vanilla text, round trips and the fixture files. `bedrock_addon`'s
//! client entity tests include this file; their in-memory resource stacks are its
//! `tests/common/min_engine_stacks.rs`.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use std::path::PathBuf;

use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_entity_client::EntityClient;

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use bedrock_addon_test_support::{clean, line, lines, loaded, rejected, round_trip};

pub use crate::diagnostics::*;

/// The path the single-file tests load their document as; vanilla's texts name it.
pub const PATH: &str = "entity/x.entity.json";

/// The payload key of the documents: the first segment of the paths of their findings.
pub const PAYLOAD: &str = "minecraft:client_entity";

/// Loads `text` as a client entity file.
pub fn entity(text: &str, cx: &LoadContext) -> Result<Document<EntityClient>, Rejected> {
    EntityClient::parse(&PackPath::from_static(PATH), text.as_bytes(), cx)
}

/// A client entity document of `version` whose description is `description` (a JSON object).
pub fn doc(version: &str, description: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:client_entity": {{"description": {description}}}}}"#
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

/// A file of `version` with a client entity payload and an attachable payload.
pub fn both_payloads(version: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:client_entity": {{"description": {{"identifier": "demo:ghost"}}}}, "minecraft:attachable": {{"description": {{"identifier": "demo:sword"}}}}}}"#
    )
}

/// The code of a member no schema of the description declares.
pub const NOT_VALID: &str = "core/child_not_valid";

/// The text of a wrong JSON type, before the types the schema allows.
pub const TYPE_ERROR: &str = "unknown child schema option type.  Allowed types: ";

/// The schema's text for the undeclared member `name`.
pub fn child(name: &str) -> String {
    format!("child '{name}' not valid here.")
}

/// The path of `held_item_scale`.
pub fn scale_at() -> String {
    format!("{PAYLOAD}/description/held_item_scale")
}

/// The findings of `text` read as a client entity in the fixtures' context, loaded or not.
pub fn entity_findings(text: &str) -> bedrock_addon_core::diagnostic::Diagnostics {
    findings(entity(text, &cx()))
}

/// The clamp notes of `d`: the path below the description and the token each is on.
pub fn clamp_warnings(d: &bedrock_addon_core::diagnostic::Diagnostics, text: &str) -> Vec<String> {
    d.iter()
        .filter(|f| {
            f.code.id() == "core/invalid_value"
                && f.severity == bedrock_addon_core::diagnostic::Severity::Info
                && f.code.to_string() == "invalid value"
        })
        .map(|f| {
            let span = f.location.span.expect("the number's token");
            let (from, to) = (span.offset as usize, (span.offset + span.len) as usize);
            let path = f.location.json_path.to_string();
            let path = path
                .strip_prefix("minecraft:client_entity/description/")
                .unwrap_or(&path)
                .to_owned();
            format!("{path} {}", &text[from..to])
        })
        .collect()
}

/// A named script beyond `f32`, at every version that declares it.
pub fn named_scripts_beyond_f32(version: &str) -> String {
    ghost(version, r#""scripts": {"scale": 1e39, "scalex": -1e999}"#)
}

/// The conditions of `render_controllers[]` and `scripts.animate[]` objects beyond `f32`.
pub fn list_conditions_beyond_f32(version: &str) -> String {
    ghost(
        version,
        r#""animations": {"walk": "animation.walk"}, "render_controllers": ["controller.render.a", {"controller.render.b": 1e39}], "scripts": {"animate": ["walk", {"walk": -1e39}]}"#,
    )
}

/// A scale whose token stands three times before the number itself (in a key, in a string and
/// as a number of another member that a float holds once its sign is read).
pub fn scale_after_its_own_text() -> String {
    let members = r#""materials": {"1e39": "1e39"}, "textures": {"default": "textures/1e39"}, "held_item_scale": 1e39, "hide_armor": true"#;
    ghost("1.26.0", members)
}

/// A 1.26.0 document whose `held_item_scale` is `token`, a number beyond `f32`, after the
/// same characters in comments, a string value, a key and a string naming the member; and the
/// byte offset of the scale's own token.
pub fn scale_after_its_text_elsewhere(token: &str) -> (String, usize) {
    let text = format!(
        r#"{{"format_version": "1.26.0", /* {token} */ "{PAYLOAD}": {{"description": {{
  // "held_item_scale": {token}
  "identifier": "demo:ghost",
  "min_engine_version": "{token}",
  "textures": {{"default": "textures/{token}", "{token}": "{token}"}},
  "particle_emitters": {{"a": "held_item_scale: {token}"}},
  "held_item_scale": {token},
  "queryable_geometry": "{token}"
}}}}}}"#
    );
    let member = "\"held_item_scale\": ";
    let at = text.rfind(member).unwrap() + member.len();
    assert!(text.matches(token).count() >= 8, "{text}");
    assert!(text.find(token).unwrap() < at);
    (text, at)
}

/// The fixture directory of the client entity family. `bedrock_addon`'s tests include this
/// file too, so the folder is named by the family's crate, not by the package that compiles it.
pub fn fixtures() -> PathBuf {
    bedrock_addon_test_support::fixture::of("families/entity_client")
}

/// A fixture file's text.
pub fn fixture(name: &str) -> String {
    std::fs::read_to_string(fixtures().join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}
