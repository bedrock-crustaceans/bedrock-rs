//! The atomic client entity documents the stack tests build, their identifiers and the check that
//! a load is silent. Their in-memory resource stacks are `tests/it/common/min_engine_stacks.rs`.

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::id::EntityClientAtomicId;

pub use bedrock_addon_test_support::line;
use bedrock_addon_test_support::lines;

/// Requires no finding at all.
#[track_caller]
pub fn silent(d: &Diagnostics) {
    assert!(d.is_empty(), "{}", lines(d).join("\n"));
}

/// A beta document whose payload is `payload` (a JSON object).
pub fn beta(payload: &str) -> String {
    format!(r#"{{"format_version": "beta", "minecraft:atomic_client_entity": {payload}}}"#)
}

/// A beta `demo:wisp` with `members` after the identifier and `rest` after the description.
pub fn wisp(members: &str, rest: &str) -> String {
    let comma = if members.is_empty() { "" } else { ", " };
    let rest_comma = if rest.is_empty() { "" } else { ", " };
    beta(&format!(
        r#"{{"description": {{"identifier": "demo:wisp"{comma}{members}}}{rest_comma}{rest}}}"#
    ))
}

/// A `demo:wisp` whose box is `width` by `height`.
pub fn boxed(width: &str, height: &str) -> String {
    wisp(
        "",
        &format!(
            r#""components": {{"minecraft:aabb_dimensions": {{"width": {width}, "height": {height}}}}}"#
        ),
    )
}

/// The identifier `text`.
pub fn id(text: &str) -> EntityClientAtomicId {
    EntityClientAtomicId::parse(text)
}
