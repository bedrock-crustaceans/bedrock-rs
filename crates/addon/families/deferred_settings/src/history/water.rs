//! Water settings as written before format 1.26.20.
//!
//! - 1.21.40: `description`, `particle_concentrations` and `waves` with `sampleWidth`.
//! - 1.21.80: adds `caustics` and `waves.direction_increment`.
//! - 1.21.120: `waves.sampleWidth` is gone (the step drops it).
//! - 1.26.0: adds `biome_water_color_contribution`.
//! - 1.26.20 (the newest): the same members; `description` is required.

use crate::WaterSettings;
use crate::read;
use crate::water::{
    DEPTH, DIRECTION_INCREMENT, FREQUENCY, MIX, OCTAVES, PULL, SAMPLE_WIDTH, SCALING, SHAPE, SPEED,
};
use crate::write;
use bedrock_addon_core::schema::Schema;
use bedrock_addon_json::UnknownMembers;

/// The waves of formats 1.21.40 and 1.21.80: with `sampleWidth`, which 1.21.120 dropped.
/// `direction_increment` is read from 1.21.80.
#[derive(Clone, Debug, Default, PartialEq, Schema)]
pub struct Waves {
    /// Whether the surface has waves (JSON `enabled`).
    pub enabled: Option<bool>,
    /// The frequency of the first wave, 0.01–3 (JSON `frequency`).
    #[schema(
        read_with = read::float_in(FREQUENCY),
        write_with = write::float_in(FREQUENCY)
    )]
    pub frequency: Option<f32>,
    /// How many waves are summed, 1–30 (JSON `octaves`).
    #[schema(
        read_with = read::whole_in(OCTAVES),
        write_with = write::whole_in(OCTAVES)
    )]
    pub octaves: Option<u8>,
    /// The height of the waves, 0–3 (JSON `depth`).
    #[schema(
        read_with = read::float_in(DEPTH),
        write_with = write::float_in(DEPTH)
    )]
    pub depth: Option<f32>,
    /// The width the surface is sampled over, 0.01–1 (JSON `sampleWidth`).
    #[schema(
        rename = "sampleWidth", read_with = read::float_in(SAMPLE_WIDTH),
        write_with = write::float_in(SAMPLE_WIDTH)
    )]
    pub sample_width: Option<f32>,
    /// How fast the waves move, 0.01–10 (JSON `speed`).
    #[schema(
        read_with = read::float_in(SPEED),
        write_with = write::float_in(SPEED)
    )]
    pub speed: Option<f32>,
    /// How strongly each wave drags the next, −1–1 (JSON `pull`).
    #[schema(
        read_with = read::float_in(PULL),
        write_with = write::float_in(PULL)
    )]
    pub pull: Option<f32>,
    /// How much each wave is blended with the next, 0–1 (JSON `mix`).
    #[schema(
        read_with = read::float_in(MIX),
        write_with = write::float_in(MIX)
    )]
    pub mix: Option<f32>,
    /// The frequency factor from one wave to the next, 0–2 (JSON `frequency_scaling`).
    #[schema(
        read_with = read::float_in(SCALING),
        write_with = write::float_in(SCALING)
    )]
    pub frequency_scaling: Option<f32>,
    /// The speed factor from one wave to the next, 0–2 (JSON `speed_scaling`).
    #[schema(
        read_with = read::float_in(SCALING),
        write_with = write::float_in(SCALING)
    )]
    pub speed_scaling: Option<f32>,
    /// The turn of direction from one wave to the next in degrees, 0–360 (JSON
    /// `direction_increment`; always `None` in a 1.21.40 document).
    #[schema(
        since_format = "1.21.80", read_with = read::float_in(DIRECTION_INCREMENT),
        write_with = write::float_in(DIRECTION_INCREMENT)
    )]
    pub direction_increment: Option<f32>,
    /// How sharp the wave crests are, 1–10 (JSON `shape`).
    #[schema(
        read_with = read::float_in(SHAPE),
        write_with = write::float_in(SHAPE)
    )]
    pub shape: Option<f32>,
    /// Members the game does not know, kept for write-back.
    pub extra: UnknownMembers,
}

/// Format 1.21.40.
pub mod v1_21_40 {
    use super::Waves;
    use crate::{Description, ParticleConcentrations};
    use bedrock_addon_core::id::kind;
    use bedrock_addon_core::schema::Schema;
    use bedrock_addon_json::UnknownMembers;

    /// Water settings at format 1.21.40.
    #[derive(Clone, Debug, Default, PartialEq, Schema)]
    pub struct WaterSettings {
        /// The settings' name (JSON `description`).
        pub description: Option<Description<kind::WaterSettings>>,
        /// What is dissolved in the water (JSON `particle_concentrations`).
        pub particle_concentrations: Option<ParticleConcentrations>,
        /// The waves of the surface (JSON `waves`).
        #[schema(write_with = crate::water::write_waves_1_21_40)]
        pub waves: Option<Waves>,
        /// Members the game does not know, kept for write-back.
        pub extra: UnknownMembers,
    }
}

/// Format 1.21.80.
pub mod v1_21_80 {
    use super::Waves;
    use crate::{Caustics, Description, ParticleConcentrations};
    use bedrock_addon_core::id::kind;
    use bedrock_addon_core::schema::Schema;
    use bedrock_addon_json::UnknownMembers;

    /// Water settings at format 1.21.80: with `caustics` and `waves.direction_increment`.
    #[derive(Clone, Debug, Default, PartialEq, Schema)]
    pub struct WaterSettings {
        /// The settings' name (JSON `description`).
        pub description: Option<Description<kind::WaterSettings>>,
        /// What is dissolved in the water (JSON `particle_concentrations`).
        pub particle_concentrations: Option<ParticleConcentrations>,
        /// The light patterns on surfaces under water (JSON `caustics`).
        pub caustics: Option<Caustics>,
        /// The waves of the surface (JSON `waves`).
        pub waves: Option<Waves>,
        /// Members the game does not know, kept for write-back.
        pub extra: UnknownMembers,
    }
}

/// Format 1.21.120.
pub mod v1_21_120 {
    use crate::{Caustics, Description, ParticleConcentrations, Waves};
    use bedrock_addon_core::id::kind;
    use bedrock_addon_core::schema::Schema;
    use bedrock_addon_json::UnknownMembers;

    /// Water settings at format 1.21.120: `waves` without `sampleWidth`.
    #[derive(Clone, Debug, Default, PartialEq, Schema)]
    pub struct WaterSettings {
        /// The settings' name (JSON `description`).
        pub description: Option<Description<kind::WaterSettings>>,
        /// What is dissolved in the water (JSON `particle_concentrations`).
        pub particle_concentrations: Option<ParticleConcentrations>,
        /// The light patterns on surfaces under water (JSON `caustics`).
        pub caustics: Option<Caustics>,
        /// The waves of the surface (JSON `waves`).
        pub waves: Option<Waves>,
        /// Members the game does not know, kept for write-back.
        pub extra: UnknownMembers,
    }
}

/// Format 1.26.0.
pub mod v1_26_0 {
    use bedrock_addon_core::schema::Schema;

    /// Water settings at format 1.26.0: the members of the newest struct, `description` still
    /// optional.
    #[derive(Clone, Debug, Default, PartialEq, Schema)]
    #[schema(transparent)]
    pub struct WaterSettings(pub crate::WaterSettings);
}

chain! {
    latest = WaterSettings;
    /// A water-settings file parsed by the struct its `format_version` selects, not upgraded.
    enum WaterHistory {
        /// Format 1.21.40.
        V1_21_40(v1_21_40::WaterSettings),
        /// Format 1.21.80.
        V1_21_80(v1_21_80::WaterSettings),
        /// Format 1.21.120.
        V1_21_120(v1_21_120::WaterSettings),
        /// Format 1.26.0.
        V1_26_0(v1_26_0::WaterSettings),
        /// Format 1.26.20: the newest water settings.
        V1_26_20(WaterSettings),
    }
}
