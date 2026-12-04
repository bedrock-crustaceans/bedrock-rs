//! The particle documents and load options of the stack, link and cost tests.

/// The description every test effect has.
pub const DESCRIPTION: &str = r#""description": {"identifier": "demo:spark", "basic_render_parameters": {"material": "particles_alpha", "texture": "textures/particle/particles"}}"#;

/// A lifetime and a rate component: what keeps the legacy parser's two lines away.
pub const BASE: &str = r#""minecraft:emitter_lifetime_once": {}, "minecraft:emitter_rate_instant": {"num_particles": 1}"#;

/// The two eras the tests name: a legacy version and a 1.20.80 one.
pub const LEGACY: &str = "1.10.0";
pub const CEREAL: &str = "1.26.10";

/// A document of `version` whose payload has `members` after the description.
pub fn document(version: &str, members: &str) -> String {
    format!(r#"{{"format_version": "{version}", "particle_effect": {{{DESCRIPTION}, {members}}}}}"#)
}

/// The load options: with the `molang` feature, the compile check is on.
pub fn options() -> bedrock_addon::load::LoadOptions {
    #[allow(unused_mut, reason = "changed with the `molang` feature")]
    let mut options = bedrock_addon::load::LoadOptions::default();
    #[cfg(feature = "molang")]
    {
        options.molang = Some(std::sync::Arc::new(
            bedrock_addon::molang::MolangCheck::new(),
        ));
    }
    options
}
