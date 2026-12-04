//! The fog document below 1.26.20, one payload for the three roots of the game's strict
//! schema `fog_description_schema`: 1.16.100, 1.21.0 (which adds `volumetric.density.weather`)
//! and 1.21.90 (which adds `volumetric.henyey_greenstein_g`). Each era is
//! `Legacy<FogPayload, ..>`: it reads the document with its root, which refuses a member a later
//! root adds (an unknown member fails the file), and writes it without those members.

pub use crate::DistanceType;
use crate::jsonutil::{distance_type, height, identifier, no_molang, positive, scattering_g, unit};
use crate::read_document;
use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::schema::{Json, Schema, write_value_with};
use bedrock_addon_core::version::{FormatVersion, known};
use bedrock_addon_core::versioning::{LegacyPayload, ParseCx};
use bedrock_addon_json::Writing;
use bedrock_addon_json::{EncodeError, JsonSlice, ToJson, Value, Writer};

/// The whole document: below 1.26.20 the game reads `format_version` and the payload with one
/// schema, so a third root member fails the file like any unknown member. The members a later
/// era adds are `None` in a document an earlier era read.
#[derive(Clone, Debug, PartialEq)]
pub struct FogPayload {
    /// `format_version`, as written.
    pub format_version: String,
    /// `minecraft:fog_settings.description`.
    pub description: Description,
    /// `minecraft:fog_settings.distance`.
    pub distance: Option<Distance>,
    /// `minecraft:fog_settings.volumetric`.
    pub volumetric: Option<Volumetric>,
}

// A fog document has no Molang field.
bedrock_addon_core::impl_no_molang!(FogPayload);

/// The format that adds `volumetric.density.weather`.
const V1_21_0: FormatVersion = FormatVersion::new(1, 21, 0);

impl LegacyPayload for FogPayload {
    fn parse(
        document: JsonSlice<'_>,
        version: FormatVersion,
        cx: &ParseCx<'_>,
        d: &mut Diagnostics,
    ) -> Option<Self> {
        read_document(document, version, &cx.at, d)
    }

    fn write(&self, version: FormatVersion) -> Result<Value, EncodeError> {
        write_value_with(&Written(self, version), Writing::WHOLE)
    }
}

/// A payload as the document of one era: `format_version`, then the settings with the members
/// a later era adds left out (`density.weather` below 1.21.0, `henyey_greenstein_g` below
/// 1.21.90).
struct Written<'a>(&'a FogPayload, FormatVersion);

impl ToJson for Written<'_> {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        let Self(payload, version) = self;
        w.begin_object()?;
        w.member("format_version", &payload.format_version)?;
        w.key("minecraft:fog_settings")?;
        w.begin_object()?;
        w.member("description", &payload.description)?;
        w.member_opt("distance", &payload.distance)?;
        if let Some(volumetric) = &payload.volumetric {
            let mut volumetric = volumetric.clone();
            if *version < known::V1_21_90 {
                volumetric.henyey_greenstein_g = None;
            }
            if *version < V1_21_0
                && let Some(density) = &mut volumetric.density
            {
                density.weather = None;
            }
            w.member("volumetric", &volumetric)?;
        }
        w.end_object()?;
        w.end_object()
    }
}

/// `description`.
#[derive(Clone, Debug, PartialEq, Eq, Schema)]
#[schema(molang_with = no_molang)]
pub struct Description {
    /// `identifier`: lower-cased, it must be `namespace:name` over `a`–`z`, digits, `.` and
    /// `_`; kept as written.
    #[schema(read_with = identifier)]
    pub identifier: String,
}

/// `distance`: one setting per medium.
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(molang_with = no_molang)]
pub struct Distance {
    /// `air`.
    pub air: Option<FogSetting>,
    /// `weather`.
    pub weather: Option<FogSetting>,
    /// `water`.
    pub water: Option<FogSetting>,
    /// `lava`.
    pub lava: Option<FogSetting>,
    /// `lava_resistance`.
    pub lava_resistance: Option<FogSetting>,
    /// `powder_snow`.
    pub powder_snow: Option<FogSetting>,
}

/// One distance setting: the four members are required.
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(molang_with = no_molang)]
pub struct FogSetting {
    /// `fog_color`.
    pub fog_color: FogColorJu,
    /// `fog_start`: any number.
    pub fog_start: f32,
    /// `fog_end`: at least 0.
    #[schema(read_with = positive)]
    pub fog_end: f32,
    /// `render_distance_type`: `"fixed"` or `"render"`, in any case.
    #[schema(read_with = distance_type)]
    pub render_distance_type: DistanceType,
    /// `transition_fog`: allowed on every entry, used for water.
    pub transition_fog: Option<TransitionFog>,
}

/// `transition_fog`: every member is required.
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(molang_with = no_molang)]
pub struct TransitionFog {
    /// `init_fog`.
    pub init_fog: InitFog,
    /// `min_percent`: 0 to 1.
    #[schema(read_with = unit)]
    pub min_percent: f32,
    /// `mid_seconds`: at least 0.
    #[schema(read_with = positive)]
    pub mid_seconds: f32,
    /// `mid_percent`: 0 to 1.
    #[schema(read_with = unit)]
    pub mid_percent: f32,
    /// `max_seconds`: at least 0.
    #[schema(read_with = positive)]
    pub max_seconds: f32,
}

/// `transition_fog.init_fog`: a distance setting without a transition of its own.
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(molang_with = no_molang)]
pub struct InitFog {
    /// `fog_color`.
    pub fog_color: FogColorJu,
    /// `fog_start`.
    pub fog_start: f32,
    /// `fog_end`: at least 0.
    #[schema(read_with = positive)]
    pub fog_end: f32,
    /// `render_distance_type`.
    #[schema(read_with = distance_type)]
    pub render_distance_type: DistanceType,
}

/// One density setting. No rule ties `uniform` to the heights at these versions.
#[derive(Clone, Copy, Debug, PartialEq, Schema)]
#[schema(molang_with = no_molang)]
pub struct DensitySetting {
    /// `max_density`: required, 0 to 1.
    #[schema(read_with = unit)]
    pub max_density: f32,
    /// `max_density_height`: −64 to 320.
    #[schema(read_with = height)]
    pub max_density_height: Option<f32>,
    /// `zero_density_height`: −64 to 320.
    #[schema(read_with = height)]
    pub zero_density_height: Option<f32>,
    /// `uniform`.
    pub uniform: Option<bool>,
}

/// `volumetric.media_coefficients`.
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(molang_with = no_molang)]
pub struct MediaCoefficients {
    /// `air`.
    pub air: Option<Coefficients>,
    /// `water`.
    pub water: Option<Coefficients>,
    /// `cloud`.
    pub cloud: Option<Coefficients>,
}

/// The coefficients of one medium: both are required.
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(molang_with = no_molang)]
pub struct Coefficients {
    /// `scattering`.
    pub scattering: CoeffColorJu,
    /// `absorption`.
    pub absorption: CoeffColorJu,
}

/// A `fog_color` of the old schema: `"#rrggbb"` (hex digits of either case) or an array of at
/// least three integers.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Json)]
#[schema(untagged)]
#[repr(u8)]
pub enum FogColorJu {
    /// `"#rrggbb"`, as written.
    Hex(String),
    /// The first three elements, each clamped to 0–255 as the game clamps it; an element that
    /// is no integer (`0.5`, `1.0`) is 255.
    Array([i32; 3]),
}

/// A coefficient colour of the old schema: `"#rrggbb"` or an array of at least three numbers.
#[derive(Clone, Debug, PartialEq, Json)]
#[schema(untagged)]
#[repr(u8)]
pub enum CoeffColorJu {
    /// `"#rrggbb"`, as written.
    Hex(String),
    /// The first three elements as written; the game clamps each to 0–1.
    Array([f32; 3]),
}

/// `volumetric.density`, with `weather`.
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(molang_with = no_molang)]
pub struct Density {
    /// `air`.
    pub air: Option<DensitySetting>,
    /// `weather`: new at 1.21.0.
    #[schema(since_format = "1.21.0")]
    pub weather: Option<DensitySetting>,
    /// `water`.
    pub water: Option<DensitySetting>,
    /// `lava`.
    pub lava: Option<DensitySetting>,
    /// `lava_resistance`.
    pub lava_resistance: Option<DensitySetting>,
}

/// `volumetric`, with `henyey_greenstein_g`.
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(molang_with = no_molang)]
pub struct Volumetric {
    /// `density`.
    pub density: Option<Density>,
    /// `media_coefficients`.
    pub media_coefficients: Option<MediaCoefficients>,
    /// `henyey_greenstein_g`: new at 1.21.90.
    #[schema(since_format = "1.21.90")]
    pub henyey_greenstein_g: Option<HenyeyGreensteinG>,
}

/// `volumetric.henyey_greenstein_g`.
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(molang_with = no_molang)]
pub struct HenyeyGreensteinG {
    /// `air`.
    pub air: Option<HgSetting>,
    /// `water`.
    pub water: Option<HgSetting>,
}

/// The scattering direction of one medium.
#[derive(Clone, Copy, Debug, PartialEq, Schema)]
#[schema(molang_with = no_molang)]
pub struct HgSetting {
    /// `henyey_greenstein_g`: required, −1 to 1.
    #[schema(read_with = scattering_g)]
    pub henyey_greenstein_g: f32,
}
