//! The biome documents the stack tests build from members.

/// A document of `version` with `payload` as `minecraft:biome`.
pub fn document(version: &str, payload: &str) -> String {
    format!(r#"{{"format_version": "{version}", "minecraft:biome": {payload}}}"#)
}

/// A payload named `identifier` with `components` (a JSON object's members).
pub fn payload(identifier: &str, components: &str) -> String {
    format!(
        r#"{{"description": {{"identifier": "{identifier}"}}, "components": {{{components}}}}}"#
    )
}

/// A document of `version` named `identifier` with `components`.
pub fn biome(version: &str, identifier: &str, components: &str) -> String {
    document(version, &payload(identifier, components))
}
