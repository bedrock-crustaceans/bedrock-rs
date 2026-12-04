//! `minecraft:color_grading_settings`: colour grading and tone mapping.

use super::read::{self, Range};
use super::value::Vec3;
use super::write;
use bedrock_addon_core::id::ColorGradingSettingsId;
use bedrock_addon_core::schema::Schema;
use bedrock_addon_json::UnknownMembers;

// The bounds of each component of the five controls.
const CONTRAST: Range = read::range(0.0, 4.0);
const GAIN: Range = read::range(0.0, 10.0);
const GAMMA: Range = read::range(0.0, 4.0);
const OFFSET: Range = read::range(-1.0, 1.0);
const SATURATION: Range = read::range(0.0, 10.0);
/// The game's bounds, wider than the published documentation's 1–4.
const HIGHLIGHTS_MIN: Range = read::range(1.0, 20.0);
/// The game's bounds, wider than the published documentation's 0.1–1.
const SHADOWS_MAX: Range = read::range(0.0, 1.0);
const TEMPERATURE: Range = read::range(1000.0, 15000.0);

/// The colour grading of the deferred renderer (`minecraft:color_grading_settings`, in
/// `color_grading/`), at the newest format version (1.21.90).
///
/// JSON: `{"format_version": "1.21.90", "minecraft:color_grading_settings": {"description"?:
/// {"identifier"?: "ns:name"}, "color_grading"?: {"midtones"?: {…}, "highlights"?: {…},
/// "shadows"?: {…}, "temperature"?: {…}}, "tone_mapping"?: {"operator"?: "…"}}}`. No member is
/// required, and one the document leaves out is not written back. Client biomes name the
/// settings by their identifier (`minecraft:color_grading_identifier`); the identifier of the
/// top pack's `color_grading/color_grading.json` is the default of every other biome. A file
/// without an identifier loads but can be named by no biome.
#[derive(Clone, Debug, Default, PartialEq, Schema)]
#[doc(alias = "minecraft:color_grading_settings")]
#[doc(alias = "color_grading")]
pub struct ColorGradingSettings {
    /// The settings' name (JSON `description`).
    pub description: Option<ColorGradingDescription>,
    /// The grading controls (JSON `color_grading`).
    pub color_grading: Option<ColorGrading>,
    /// The tone mapper (JSON `tone_mapping`).
    pub tone_mapping: Option<ToneMapping>,
    /// Members the game does not know, kept for write-back.
    pub extra: UnknownMembers,
}

/// The `description` of colour-grading settings: unlike the other settings, its `identifier`
/// is optional too.
#[derive(Clone, Debug, Default, PartialEq, Schema)]
pub struct ColorGradingDescription {
    /// The settings' name (JSON `identifier`).
    #[schema(read_with = read::identifier)]
    pub identifier: Option<ColorGradingSettingsId>,
    /// Members the game does not know, kept for write-back.
    pub extra: UnknownMembers,
}

/// The grading controls (JSON `color_grading`).
#[derive(Clone, Debug, Default, PartialEq, Schema)]
pub struct ColorGrading {
    /// The controls of the mid tones, which always apply (JSON `midtones`).
    pub midtones: Option<Midtones>,
    /// The controls of the bright tones (JSON `highlights`).
    pub highlights: Option<Highlights>,
    /// The controls of the dark tones (JSON `shadows`).
    pub shadows: Option<Shadows>,
    /// The white balance (JSON `temperature`).
    pub temperature: Option<Temperature>,
    /// Members the game does not know, kept for write-back.
    pub extra: UnknownMembers,
}

/// The five controls of one tonal range, each a value per colour channel.
macro_rules! tones {
    (
        $(#[$meta:meta])*
        $name:ident { $($(#[$fmeta:meta])* $field:ident: $t:ty,)* }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Debug, Default, PartialEq, Schema)]
        pub struct $name {
            $($(#[$fmeta])* pub $field: Option<$t>,)*
            /// The contrast per channel, each 0–4 (JSON `contrast`).
            #[schema(
                read_with = read::vec3_in(CONTRAST),
                write_with = write::vec3_in(CONTRAST)
            )]
            pub contrast: Option<Vec3>,
            /// The gain per channel, each 0–10 (JSON `gain`).
            #[schema(
                read_with = read::vec3_in(GAIN),
                write_with = write::vec3_in(GAIN)
            )]
            pub gain: Option<Vec3>,
            /// The gamma per channel, each 0–4 (JSON `gamma`).
            #[schema(
                read_with = read::vec3_in(GAMMA),
                write_with = write::vec3_in(GAMMA)
            )]
            pub gamma: Option<Vec3>,
            /// The offset per channel, each −1–1 (JSON `offset`).
            #[schema(
                read_with = read::vec3_in(OFFSET),
                write_with = write::vec3_in(OFFSET)
            )]
            pub offset: Option<Vec3>,
            /// The saturation per channel, each 0–10 (JSON `saturation`).
            #[schema(
                read_with = read::vec3_in(SATURATION),
                write_with = write::vec3_in(SATURATION)
            )]
            pub saturation: Option<Vec3>,
            /// Members the game does not know, kept for write-back.
            pub extra: UnknownMembers,
        }

        super::defaults! {
            $name {
                contrast: Vec3 = Vec3::splat(1.0);
                gain: Vec3 = Vec3::splat(1.0);
                gamma: Vec3 = Vec3::splat(2.2);
                offset: Vec3 = Vec3::splat(0.0);
                saturation: Vec3 = Vec3::splat(1.0);
            }
        }
    };
}

tones! {
    /// The controls of the mid tones (JSON `midtones`); they always apply.
    Midtones {}
}

tones! {
    /// The controls of the bright tones (JSON `highlights`).
    Highlights {
        /// Whether the highlight controls apply (JSON `enabled`).
        enabled: bool,
        /// The luminance from which a tone is a highlight, 1–20 (JSON `highlightsMin`).
        #[schema(
            rename = "highlightsMin",
            read_with = read::float_in(HIGHLIGHTS_MIN),
            write_with = write::float_in(HIGHLIGHTS_MIN)
        )]
        highlights_min: f32,
    }
}

tones! {
    /// The controls of the dark tones (JSON `shadows`).
    Shadows {
        /// Whether the shadow controls apply (JSON `enabled`).
        enabled: bool,
        /// The luminance up to which a tone is a shadow, 0–1 (JSON `shadowsMax`).
        #[schema(
            rename = "shadowsMax",
            read_with = read::float_in(SHADOWS_MAX),
            write_with = write::float_in(SHADOWS_MAX)
        )]
        shadows_max: f32,
    }
}

super::defaults! {
    Highlights {
        enabled: bool = false;
        highlights_min: f32 = 1.0;
    }
}

super::defaults! {
    Shadows {
        enabled: bool = false;
        shadows_max: f32 = 1.0;
    }
}

/// The white balance (JSON `temperature`, from format 1.21.90).
#[derive(Clone, Debug, Default, PartialEq, Schema)]
pub struct Temperature {
    /// Whether the white balance applies (JSON `enabled`).
    pub enabled: Option<bool>,
    /// The colour temperature in kelvin, 1000–15000 (JSON `temperature`).
    #[schema(
        read_with = read::float_in(TEMPERATURE),
        write_with = write::float_in(TEMPERATURE)
    )]
    pub temperature: Option<f32>,
    /// How the temperature is applied (JSON `type`).
    #[schema(rename = "type")]
    pub kind: Option<TemperatureType>,
    /// Members the game does not know, kept for write-back.
    pub extra: UnknownMembers,
}

super::defaults! {
    Temperature {
        enabled: bool = false;
        temperature: f32 = 6500.0;
        kind: TemperatureType = TemperatureType::WhiteBalance;
    }
}

/// How a colour temperature is applied.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Schema)]
#[schema(string_only, rename_all = "snake_case")]
#[repr(u8)]
#[non_exhaustive]
pub enum TemperatureType {
    /// `"white_balance"`: the scene is corrected for a light of that temperature; the default.
    #[default]
    WhiteBalance,
    /// `"color_temperature"`: the scene is tinted to that temperature.
    ColorTemperature,
}

/// The tone mapper (JSON `tone_mapping`).
#[derive(Clone, Debug, Default, PartialEq, Schema)]
pub struct ToneMapping {
    /// The curve that maps scene luminance to the display (JSON `operator`).
    pub operator: Option<ToneMappingOperator>,
    /// Members the game does not know, kept for write-back.
    pub extra: UnknownMembers,
}

super::defaults! {
    ToneMapping {
        operator: ToneMappingOperator = ToneMappingOperator::Reinhard;
    }
}

/// A tone-mapping curve.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Schema)]
#[schema(string_only, rename_all = "snake_case")]
#[repr(u8)]
#[non_exhaustive]
pub enum ToneMappingOperator {
    /// `"reinhard"`; the default.
    #[default]
    Reinhard,
    /// `"reinhard_luma"`.
    ReinhardLuma,
    /// `"reinhard_luminance"`.
    ReinhardLuminance,
    /// `"hable"`.
    Hable,
    /// `"aces"`.
    Aces,
    /// `"generic"`: what vanilla's own files use.
    Generic,
}

mod codec {
    //! Reading and writing `minecraft:color_grading_settings` at both format versions, and
    //! the step between them.

    use super::{ColorGrading, ColorGradingSettings, Temperature, TemperatureType};
    use crate::V1_21_90;
    use crate::history::color_grading::v1_21_40;
    use crate::read;
    use crate::write;
    use bedrock_addon_core::diagnostic::Diagnostics;
    use bedrock_addon_core::versioning::{ParseCx, Upgrade, UpgradeCx, VersionStruct};
    use bedrock_addon_json::UnknownMembers;
    use bedrock_addon_json::{EncodeError, JsonSlice, Value};

    const KEY: &str = "minecraft:color_grading_settings";

    /// The game's temperature of a file that names none.
    const DEFAULT_TEMPERATURE: f32 = 6500.0;

    /// `temperature` is a member of 1.21.90, which 1.21.40 does not know.
    const TEMPERATURE_LATER: &[read::Hint] = &[(
        "color_grading/temperature",
        &crate::codes::NEEDS_FORMAT_VERSION,
        V1_21_90,
    )];

    impl VersionStruct for v1_21_40::ColorGradingSettings {
        fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
            read::payload_hinted(payload, cx, d, TEMPERATURE_LATER)
        }

        fn write(&self) -> Result<Value, EncodeError> {
            write::json(self, KEY)
        }
    }

    impl VersionStruct for ColorGradingSettings {
        fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
            read::payload(payload, cx, d)
        }

        fn write(&self) -> Result<Value, EncodeError> {
            write::json(self, KEY)
        }
    }

    /// 1.21.40 → 1.21.90: every member is copied, and `color_grading.temperature` is written
    /// switched off, 6500 K, `white_balance`, whether or not the file has `color_grading`
    /// (the game runs the conversion unconditionally). An unknown `temperature` member of the
    /// old document is superseded by it.
    impl Upgrade for v1_21_40::ColorGradingSettings {
        type Next = ColorGradingSettings;

        fn upgrade(self, _: &mut UpgradeCx<'_>) -> ColorGradingSettings {
            let old = self.color_grading.unwrap_or_default();
            let mut extra = old.extra;
            extra.remove("temperature");
            ColorGradingSettings {
                description: self.description,
                color_grading: Some(ColorGrading {
                    midtones: old.midtones,
                    highlights: old.highlights,
                    shadows: old.shadows,
                    temperature: Some(Temperature {
                        enabled: Some(false),
                        temperature: Some(DEFAULT_TEMPERATURE),
                        kind: Some(TemperatureType::WhiteBalance),
                        extra: UnknownMembers::default(),
                    }),
                    extra,
                }),
                tone_mapping: self.tone_mapping,
                extra: self.extra,
            }
        }
    }
}

impl ColorGradingSettings {
    /// Colour-grading settings named `identifier` that set nothing.
    #[must_use]
    pub fn new(identifier: ColorGradingSettingsId) -> Self {
        Self {
            description: Some(ColorGradingDescription {
                identifier: Some(identifier),
                ..ColorGradingDescription::default()
            }),
            ..Self::default()
        }
    }
}
