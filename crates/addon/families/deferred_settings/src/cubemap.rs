//! `minecraft:cubemap_settings`: how a cubemap (skybox) is lit.

use super::read::{self, Range};
use super::value::{Description, Keyframe, Keyframes};
use super::write;
use bedrock_addon_core::id::{CubemapSettingsId, kind};
use bedrock_addon_core::schema::Schema;
use bedrock_addon_json::UnknownMembers;

/// The bounds of each `ambient_light_illuminance` value.
const ILLUMINANCE: Range = read::range(0.0, 100_000.0);
/// The bounds of the two contributions.
const CONTRIBUTION: Range = read::range(0.0, 1.0);

/// The lighting of a cubemap (`minecraft:cubemap_settings`, in `cubemaps/`), at its only
/// format version (1.21.130).
///
/// JSON: `{"format_version": "1.21.130", "minecraft:cubemap_settings": {"description"?:
/// {"identifier": "ns:name"}, "lighting"?: {…}}}`. Client biomes name the settings by their
/// identifier (`minecraft:cubemap_identifier`); a biome without one uses the settings named
/// `minecraft:default_cubemap`, or the game's own values when no pack defines them. A file
/// without `description` loads but can be named by no biome.
#[derive(Clone, Debug, Default, PartialEq, Schema)]
#[doc(alias = "minecraft:cubemap_settings")]
#[doc(alias = "cubemaps")]
#[doc(alias = "skybox")]
pub struct CubemapSettings {
    /// The settings' name (JSON `description`).
    pub description: Option<Description<kind::CubemapSettings>>,
    /// How the cubemap is lit (JSON `lighting`).
    pub lighting: Option<CubemapLighting>,
    /// Members the game does not know, kept for write-back.
    pub extra: UnknownMembers,
}

/// How a cubemap is lit (JSON `lighting`); every member is optional and not written back when
/// left out.
#[derive(Clone, Debug, Default, PartialEq, Schema)]
pub struct CubemapLighting {
    /// The ambient light the cubemap gives off over the day, each value 0–100000 (JSON
    /// `ambient_light_illuminance`).
    #[schema(
        read_with = read::keyframed_in(ILLUMINANCE),
        write_with = write::keyframes_in(ILLUMINANCE)
    )]
    pub ambient_light_illuminance: Option<Keyframes<f32>>,
    /// How much the sky light lights the cubemap, 0–1 (JSON `sky_light_contribution`).
    #[schema(
        read_with = read::float_in(CONTRIBUTION),
        write_with = write::float_in(CONTRIBUTION)
    )]
    pub sky_light_contribution: Option<f32>,
    /// How much the sun and moon light the cubemap, 0–1 (JSON
    /// `directional_light_contribution`).
    #[schema(
        read_with = read::float_in(CONTRIBUTION),
        write_with = write::float_in(CONTRIBUTION)
    )]
    pub directional_light_contribution: Option<f32>,
    /// Whether atmospheric scattering is drawn over the cubemap (JSON
    /// `affected_by_atmospheric_scattering`).
    pub affected_by_atmospheric_scattering: Option<bool>,
    /// Whether volumetric fog is drawn over the cubemap (JSON
    /// `affected_by_volumetric_scattering`).
    pub affected_by_volumetric_scattering: Option<bool>,
    /// Members the game does not know, kept for write-back.
    pub extra: UnknownMembers,
}

super::defaults! {
    CubemapLighting {
        ambient_light_illuminance: Keyframes<f32> = Keyframes::Keys(vec![
            Keyframe { time: 0.0, value: 5.625 },
            Keyframe { time: 1.0, value: 5.625 },
        ]);
        sky_light_contribution: f32 = 1.0;
        directional_light_contribution: f32 = 0.0;
        affected_by_atmospheric_scattering: bool = false;
        affected_by_volumetric_scattering: bool = true;
    }
}

mod codec {
    //! Reading and writing `minecraft:cubemap_settings`.

    use super::CubemapSettings;
    use crate::read;
    use crate::write;
    use bedrock_addon_core::diagnostic::Diagnostics;
    use bedrock_addon_core::versioning::{ParseCx, VersionStruct};
    use bedrock_addon_json::{EncodeError, JsonSlice, Value};

    impl VersionStruct for CubemapSettings {
        fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
            read::payload(payload, cx, d)
        }

        fn write(&self) -> Result<Value, EncodeError> {
            write::json(self, "minecraft:cubemap_settings")
        }
    }
}

impl CubemapSettings {
    /// Cubemap settings named `identifier` that set nothing.
    #[must_use]
    pub fn new(identifier: CubemapSettingsId) -> Self {
        Self {
            description: Some(Description::new(identifier)),
            ..Self::default()
        }
    }
}
