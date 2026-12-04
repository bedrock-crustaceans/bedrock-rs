//! The client entity documents the stack tests build and the check that a load is silent. Their
//! in-memory resource stacks are `tests/it/common/min_engine_stacks.rs`.

use bedrock_addon_core::diagnostic::Diagnostics;

use bedrock_addon_test_support::lines;

/// Requires no finding at all.
#[track_caller]
pub fn silent(d: &Diagnostics) {
    assert!(d.is_empty(), "{}", lines(d).join("\n"));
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
