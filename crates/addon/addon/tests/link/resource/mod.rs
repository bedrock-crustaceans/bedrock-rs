//! The link tests of the resource data (20 rows R27 to R57, B8, I6).
#[cfg(any(
    feature = "deferred_settings",
    all(
        feature = "biome_server",
        feature = "biome_client",
        feature = "biome_client_legacy"
    )
))]
use bedrock_addon::diagnostic::{Diagnostic, DiagnosticDetail, Phase, Severity};

// The client block data.
#[cfg(all(feature = "block_server", feature = "block_client"))]
mod block_client;
#[cfg(all(feature = "block_server", feature = "block_culling"))]
mod block_culling;

// The atlases and textures.
#[cfg(all(
    feature = "flipbooks",
    feature = "texture_atlas",
    feature = "texture_file"
))]
mod flipbook;
#[cfg(all(feature = "item", feature = "texture_atlas"))]
mod item_texture;
#[cfg(all(feature = "item", not(feature = "texture_atlas")))]
mod item_texture_off;
#[cfg(all(
    feature = "texture_atlas",
    feature = "texture_list",
    feature = "texture_set"
))]
mod texture_audit;
#[cfg(all(feature = "texture_set", feature = "texture_file"))]
mod texture_set;

// The client biomes and the render settings.
#[cfg(all(
    feature = "biome_server",
    feature = "biome_client",
    feature = "biome_client_legacy"
))]
mod biome_client_legacy;
#[cfg(feature = "deferred_settings")]
mod deferred_settings;

// The effects and the texts.
#[cfg(feature = "sound_bindings")]
mod audit_sound;
#[cfg(feature = "font")]
mod font;
#[cfg(feature = "loading_messages")]
mod loading_messages;
#[cfg(feature = "particle")]
mod particle;
#[cfg(all(
    feature = "sound_definitions_server",
    feature = "sound_definitions_client"
))]
mod sound;

/// What a finding says: its code, severity, phase, pack, file, JSON path and the kind and
/// name of its detail.
#[cfg(any(
    feature = "deferred_settings",
    all(
        feature = "biome_server",
        feature = "biome_client",
        feature = "biome_client_legacy"
    )
))]
type Told = (
    &'static str,
    Severity,
    Phase,
    String,
    String,
    String,
    &'static str,
    String,
);

#[cfg(any(
    feature = "deferred_settings",
    all(
        feature = "biome_server",
        feature = "biome_client",
        feature = "biome_client_legacy"
    )
))]
fn told(finding: &Diagnostic) -> Told {
    let (kind, id) = match finding.detail.as_deref() {
        Some(DiagnosticDetail::Reference { kind, id, .. }) => (*kind, id.clone()),
        _ => ("", String::new()),
    };
    (
        finding.code.id(),
        finding.severity,
        finding.phase,
        finding
            .location
            .pack
            .as_ref()
            .map_or_default(|pack| pack.name().to_owned()),
        finding
            .location
            .path
            .as_ref()
            .map_or_default(|path| path.as_str().to_owned()),
        finding.location.json_path.to_string(),
        kind,
        id,
    )
}
