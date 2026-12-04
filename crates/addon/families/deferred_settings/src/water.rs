//! `minecraft:water_settings`: how water is drawn.

use super::read::{self, Range};
use super::value::Description;
use super::write;
use crate::history::water as history;
use bedrock_addon_core::id::{WaterSettingsId, kind};
use bedrock_addon_core::schema::Schema;
use bedrock_addon_json::UnknownMembers;
use bedrock_addon_json::{EncodeError, Unrepresentable, Writer};

pub(crate) const CHLOROPHYLL: Range = read::range(0.0, 10.0);
pub(crate) const SUSPENDED_SEDIMENT: Range = read::range(0.0, 300.0);
pub(crate) const CDOM: Range = read::range(0.0, 15.0);
pub(crate) const FREQUENCY: Range = read::range(0.01, 3.0);
pub(crate) const OCTAVES: (u8, u8) = (1, 30);
pub(crate) const DEPTH: Range = read::range(0.0, 3.0);
pub(crate) const SAMPLE_WIDTH: Range = read::range(0.01, 1.0);
pub(crate) const SPEED: Range = read::range(0.01, 10.0);
pub(crate) const PULL: Range = read::range(-1.0, 1.0);
pub(crate) const MIX: Range = read::range(0.0, 1.0);
pub(crate) const SCALING: Range = read::range(0.0, 2.0);
pub(crate) const DIRECTION_INCREMENT: Range = read::range(0.0, 360.0);
pub(crate) const SHAPE: Range = read::range(1.0, 10.0);
pub(crate) const FRAME_LENGTH: Range = read::range(0.01, 5.0);
pub(crate) const SCALE: Range = read::range(0.1, 5.0);
pub(crate) const POWER: Range = read::range(1.0, 6.0);
pub(crate) const CONTRIBUTION: Range = read::range(0.0, 1.0);

/// The water of the deferred renderer (`minecraft:water_settings`, in `water/`), at the newest
/// format version (1.26.20).
///
/// JSON: `{"format_version": "1.26.20", "minecraft:water_settings": {"description":
/// {"identifier": "ns:name"}, "particle_concentrations"?: {…}, "caustics"?: {…}, "waves"?:
/// {…}, "biome_water_color_contribution"?: 0–1}}`. Client biomes name the settings by their
/// identifier (`minecraft:water_identifier`); the identifier of the top pack's
/// `water/water.json` is the default of every other biome. A member the document leaves out is
/// not written back; the accessors of each part give the value the game then uses.
///
/// A 1.26.20 file must have `description`; an older file may leave it out, and then loads
/// without a name no biome can use ([`WaterSettings::description`] is `None`).
#[derive(Clone, Debug, Default, PartialEq, Schema)]
#[doc(alias = "minecraft:water_settings")]
#[doc(alias = "water")]
pub struct WaterSettings {
    /// The settings' name (JSON `description`); `None` only in a document upgraded from an
    /// older file without one.
    pub description: Option<Description<kind::WaterSettings>>,
    /// What is dissolved in the water, which colours it (JSON `particle_concentrations`).
    pub particle_concentrations: Option<ParticleConcentrations>,
    /// The light patterns on surfaces under water (JSON `caustics`, from format 1.21.80).
    pub caustics: Option<Caustics>,
    /// The waves of the surface (JSON `waves`).
    pub waves: Option<Waves>,
    /// How much the biome's water colour tints the water, 0–1 (JSON
    /// `biome_water_color_contribution`, from format 1.26.0).
    #[schema(
        read_with = read::float_in(CONTRIBUTION),
        write_with = write::float_in(CONTRIBUTION)
    )]
    pub biome_water_color_contribution: Option<f32>,
    /// Members the game does not know, kept for write-back.
    pub extra: UnknownMembers,
}

/// What is dissolved in the water (JSON `particle_concentrations`).
#[derive(Clone, Debug, Default, PartialEq, Schema)]
pub struct ParticleConcentrations {
    /// Chlorophyll, which tints the water green, 0–10 (JSON `chlorophyll`).
    #[schema(
        read_with = read::float_in(CHLOROPHYLL),
        write_with = write::float_in(CHLOROPHYLL)
    )]
    pub chlorophyll: Option<f32>,
    /// Suspended sediment, which makes the water murky, 0–300 (JSON `suspended_sediment`).
    #[schema(
        read_with = read::float_in(SUSPENDED_SEDIMENT),
        write_with = write::float_in(SUSPENDED_SEDIMENT)
    )]
    pub suspended_sediment: Option<f32>,
    /// Coloured dissolved organic matter, which tints the water yellow-brown, 0–15 (JSON
    /// `cdom`).
    #[schema(
        read_with = read::float_in(CDOM),
        write_with = write::float_in(CDOM)
    )]
    pub cdom: Option<f32>,
    /// Members the game does not know, kept for write-back.
    pub extra: UnknownMembers,
}

super::defaults! {
    ParticleConcentrations {
        chlorophyll: f32 = 0.5;
        suspended_sediment: f32 = 1.0;
        cdom: f32 = 0.5;
    }
}

/// The waves of the water surface (JSON `waves`).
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
    /// `direction_increment`, from format 1.21.80).
    #[schema(
        read_with = read::float_in(DIRECTION_INCREMENT),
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

super::defaults! {
    Waves {
        enabled: bool = false;
        frequency: f32 = 1.0;
        octaves: u8 = 28;
        depth: f32 = 1.0;
        speed: f32 = 2.0;
        pull: f32 = 0.38;
        mix: f32 = 0.2;
        frequency_scaling: f32 = 1.2;
        speed_scaling: f32 = 1.03;
        direction_increment: f32 = 80.0;
        shape: f32 = 1.5;
    }
}

/// The light patterns on surfaces under water (JSON `caustics`).
#[derive(Clone, Debug, Default, PartialEq, Schema)]
pub struct Caustics {
    /// Whether caustics are drawn (JSON `enabled`).
    pub enabled: Option<bool>,
    /// The seconds each frame of the caustics texture is shown, 0.01–5 (JSON `frame_length`).
    #[schema(
        read_with = read::float_in(FRAME_LENGTH),
        write_with = write::float_in(FRAME_LENGTH)
    )]
    pub frame_length: Option<f32>,
    /// The caustics texture, a pack path without its extension whose frames are stacked
    /// vertically (JSON `texture`).
    pub texture: Option<String>,
    /// The size of the pattern, 0.1–5 (JSON `scale`).
    #[schema(
        read_with = read::float_in(SCALE),
        write_with = write::float_in(SCALE)
    )]
    pub scale: Option<f32>,
    /// The contrast of the pattern, 1–6 (JSON `power`).
    #[schema(
        read_with = read::float_in(POWER),
        write_with = write::float_in(POWER)
    )]
    pub power: Option<f32>,
    /// Members the game does not know, kept for write-back.
    pub extra: UnknownMembers,
}

/// The game's own caustics texture, used when [`Caustics::texture`] is left out or cannot be
/// loaded.
pub const DEFAULT_CAUSTICS_TEXTURE: &str = "renderer/caustics";

super::defaults! {
    Caustics {
        enabled: bool = true;
        frame_length: f32 = 0.09;
        texture: String = DEFAULT_CAUSTICS_TEXTURE.to_owned();
        scale: f32 = 0.5;
        power: f32 = 1.0;
    }
}

super::defaults! {
    WaterSettings {
        particle_concentrations: ParticleConcentrations = ParticleConcentrations::default();
        caustics: Caustics = Caustics::default();
        waves: Waves = Waves::default();
        biome_water_color_contribution: f32 = 0.0;
    }
}

/// `waves` at format 1.21.40, written by hand because it declares one member fewer than the
/// struct it shares with 1.21.80: `direction_increment` is an unknown member there, written
/// back as one, and a value holding it has no form.
pub(crate) fn write_waves_1_21_40(
    value: &history::Waves,
    w: &mut Writer,
) -> Result<(), EncodeError> {
    w.begin_object()?;
    if value.direction_increment.is_some() {
        w.key("direction_increment")?;
        return Err(w.refuse(Unrepresentable::Unsupported));
    }
    let float = |w: &mut Writer, key: &str, range: Range, v: Option<f32>| match v {
        Some(v) => {
            w.key(key)?;
            write::float_in(range)(&v, w)
        }
        None => Ok(()),
    };
    w.member_opt("enabled", &value.enabled)?;
    float(w, "frequency", FREQUENCY, value.frequency)?;
    if let Some(octaves) = value.octaves {
        w.key("octaves")?;
        write::whole_in(OCTAVES)(&octaves, w)?;
    }
    float(w, "depth", DEPTH, value.depth)?;
    float(w, "sampleWidth", SAMPLE_WIDTH, value.sample_width)?;
    float(w, "speed", SPEED, value.speed)?;
    float(w, "pull", PULL, value.pull)?;
    float(w, "mix", MIX, value.mix)?;
    float(w, "frequency_scaling", SCALING, value.frequency_scaling)?;
    float(w, "speed_scaling", SCALING, value.speed_scaling)?;
    float(w, "shape", SHAPE, value.shape)?;
    for (key, extra) in value.extra.iter() {
        w.key(key)?;
        if WAVES_1_21_40.contains(&key) {
            return Err(w.refuse(Unrepresentable::Unsupported));
        }
        w.write(extra)?;
    }
    w.end_object()
}

/// The members `waves` declares at format 1.21.40.
const WAVES_1_21_40: &[&str] = &[
    "enabled",
    "frequency",
    "octaves",
    "depth",
    "sampleWidth",
    "speed",
    "pull",
    "mix",
    "frequency_scaling",
    "speed_scaling",
    "shape",
];

mod codec {
    //! Reading and writing `minecraft:water_settings` at its five format versions, and the
    //! steps between them.

    use super::{WaterSettings, Waves};
    use crate::history::water::{self as history, v1_21_40, v1_21_80, v1_21_120, v1_26_0};
    use crate::read;
    use crate::value::Description;
    use crate::write::{self, Written};
    use crate::{V1_21_80, V1_21_120, V1_26_0};
    use bedrock_addon_core::diagnostic::codes as core_codes;
    use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Phase};
    use bedrock_addon_core::id::kind;
    use bedrock_addon_core::versioning::{ParseCx, Upgrade, UpgradeCx, VersionStruct};
    use bedrock_addon_json::{EncodeError, JsonSlice, ToJson, Value};

    const KEY: &str = "minecraft:water_settings";

    // The members each struct reads as unknown, which another format version declares or has
    // dropped.
    const LATER_THAN_1_21_40: &[read::Hint] = &[
        read::later("caustics", V1_21_80),
        read::later("waves/direction_increment", V1_21_80),
        read::later("biome_water_color_contribution", V1_26_0),
    ];
    const LATER_THAN_1_21_80: &[read::Hint] =
        &[read::later("biome_water_color_contribution", V1_26_0)];
    const LATER_THAN_1_21_120: &[read::Hint] = &[
        read::later("biome_water_color_contribution", V1_26_0),
        read::gone("waves/sampleWidth", V1_21_120),
    ];
    const NEWEST: &[read::Hint] = &[read::gone("waves/sampleWidth", V1_21_120)];

    /// The waves of 1.21.120 and later: `sample_width` is not a member there.
    fn newer(waves: history::Waves) -> Waves {
        Waves {
            enabled: waves.enabled,
            frequency: waves.frequency,
            octaves: waves.octaves,
            depth: waves.depth,
            speed: waves.speed,
            pull: waves.pull,
            mix: waves.mix,
            frequency_scaling: waves.frequency_scaling,
            speed_scaling: waves.speed_scaling,
            direction_increment: waves.direction_increment,
            shape: waves.shape,
            extra: waves.extra,
        }
    }

    /// The payload of a version that holds a description: required at 1.26.20.
    fn write_settings<T: ToJson>(
        value: &T,
        description: Option<&Description<kind::WaterSettings>>,
        required: bool,
    ) -> Written {
        if required && description.is_none() {
            return Err(EncodeError::unsupported(
                write::payload(KEY).child("description"),
            ));
        }
        write::json(value, KEY)
    }

    impl VersionStruct for v1_21_40::WaterSettings {
        fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
            read::payload_hinted(payload, cx, d, LATER_THAN_1_21_40)
        }

        fn write(&self) -> Result<Value, EncodeError> {
            write_settings(self, self.description.as_ref(), false)
        }
    }

    impl VersionStruct for v1_21_80::WaterSettings {
        fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
            read::payload_hinted(payload, cx, d, LATER_THAN_1_21_80)
        }

        fn write(&self) -> Result<Value, EncodeError> {
            write_settings(self, self.description.as_ref(), false)
        }
    }

    impl VersionStruct for v1_21_120::WaterSettings {
        fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
            read::payload_hinted(payload, cx, d, LATER_THAN_1_21_120)
        }

        fn write(&self) -> Result<Value, EncodeError> {
            write_settings(self, self.description.as_ref(), false)
        }
    }

    impl VersionStruct for v1_26_0::WaterSettings {
        fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
            read::payload_hinted(payload, cx, d, NEWEST)
        }

        fn write(&self) -> Result<Value, EncodeError> {
            write_settings(&self.0, self.0.description.as_ref(), false)
        }
    }

    impl VersionStruct for WaterSettings {
        fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
            read::payload_requiring(payload, cx, d, NEWEST, "description")
        }

        fn write(&self) -> Result<Value, EncodeError> {
            write_settings(self, self.description.as_ref(), true)
        }
    }

    /// 1.21.40 → 1.21.80: every member is copied; `caustics` and
    /// `waves.direction_increment` stay absent (the game's own values apply). An unknown
    /// member of the old document that 1.21.80 declares is superseded.
    impl Upgrade for v1_21_40::WaterSettings {
        type Next = v1_21_80::WaterSettings;

        fn upgrade(self, _: &mut UpgradeCx<'_>) -> v1_21_80::WaterSettings {
            let mut extra = self.extra;
            extra.remove("caustics");
            let waves = self.waves.map(|mut waves| {
                waves.extra.remove("direction_increment");
                waves
            });
            v1_21_80::WaterSettings {
                description: self.description,
                particle_concentrations: self.particle_concentrations,
                caustics: None,
                waves,
                extra,
            }
        }
    }

    /// 1.21.80 → 1.21.120: every member is copied but `waves.sampleWidth`, which the copy
    /// ignores: dropped, with a `DroppedField` info (the game is silent, so the finding is the
    /// crate's own).
    impl Upgrade for v1_21_80::WaterSettings {
        type Next = v1_21_120::WaterSettings;

        fn upgrade(self, cx: &mut UpgradeCx<'_>) -> v1_21_120::WaterSettings {
            let waves = self.waves.map(|waves| {
                if waves.sample_width.is_some() {
                    let mut at = write::payload(KEY);
                    at.push("waves");
                    at.push("sampleWidth");
                    cx.diagnostics.push(
                        Diagnostic::of(&core_codes::DROPPED_FIELD)
                            .at(at)
                            .phase(Phase::Upgrade),
                    );
                }
                newer(waves)
            });
            v1_21_120::WaterSettings {
                description: self.description,
                particle_concentrations: self.particle_concentrations,
                caustics: self.caustics,
                waves,
                extra: self.extra,
            }
        }
    }

    /// 1.21.120 → 1.26.0: every member is copied; `biome_water_color_contribution` stays
    /// absent. An unknown member of that name in the old document is superseded.
    impl Upgrade for v1_21_120::WaterSettings {
        type Next = v1_26_0::WaterSettings;

        fn upgrade(self, _: &mut UpgradeCx<'_>) -> v1_26_0::WaterSettings {
            let mut extra = self.extra;
            extra.remove("biome_water_color_contribution");
            v1_26_0::WaterSettings(WaterSettings {
                description: self.description,
                particle_concentrations: self.particle_concentrations,
                caustics: self.caustics,
                waves: self.waves,
                biome_water_color_contribution: None,
                extra,
            })
        }
    }

    /// 1.26.0 → 1.26.20: every member is copied; only the required flags differ, and a
    /// document without `description` stays without one.
    impl Upgrade for v1_26_0::WaterSettings {
        type Next = WaterSettings;

        fn upgrade(self, _: &mut UpgradeCx<'_>) -> WaterSettings {
            self.0
        }
    }
}

impl WaterSettings {
    /// Water settings named `identifier` that set nothing.
    #[must_use]
    pub fn new(identifier: WaterSettingsId) -> Self {
        Self {
            description: Some(Description::new(identifier)),
            ..Self::default()
        }
    }
}
