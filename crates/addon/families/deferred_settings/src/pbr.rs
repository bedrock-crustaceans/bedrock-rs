//! `minecraft:pbr_fallback_settings`: the material values of textures without a texture set.

use super::read;
use super::value::{Rgb8, Rgba8};
use bedrock_addon_core::read::{Expected, Node, Read};
use bedrock_addon_core::schema::{FromJson, Json, Schema};
use bedrock_addon_json::UnknownMembers;
use bedrock_addon_json::{EncodeError, Unrepresentable, Writer};

/// The four-value member of a kind.
const MERS: &str = "global_metalness_emissive_roughness_subsurface";
/// The three-value member of a kind.
const MER: &str = "global_metalness_emissive_roughness";

/// The fallback material values of the deferred renderer (`minecraft:pbr_fallback_settings`,
/// the one file `pbr/global.json`), at its only format version (1.21.40).
///
/// JSON: `{"format_version": "1.21.40", "minecraft:pbr_fallback_settings": {"blocks"?: {…},
/// "actors"?: {…}, "particles"?: {…}, "items"?: {…}}}`; each kind is a [`PbrFallback`]. A kind
/// the document leaves out is not written back. The highest-priority pack whose file loads
/// decides, whole.
#[derive(Clone, Debug, Default, PartialEq, Schema)]
#[doc(alias = "minecraft:pbr_fallback_settings")]
#[doc(alias = "pbr")]
pub struct PbrFallbackSettings {
    /// The values of blocks (JSON `blocks`; see [`PbrFallbackSettings::blocks`]).
    pub blocks: Option<PbrFallback>,
    /// The values of entities (JSON `actors`; see [`PbrFallbackSettings::actors`]).
    pub actors: Option<PbrFallback>,
    /// The values of particles (JSON `particles`; see [`PbrFallbackSettings::particles`]).
    pub particles: Option<PbrFallback>,
    /// The values of items (JSON `items`; see [`PbrFallbackSettings::items`]).
    pub items: Option<PbrFallback>,
    /// Members the game does not know, kept for write-back.
    pub extra: UnknownMembers,
}

/// The fallback values of one kind of object.
///
/// JSON: `{"global_metalness_emissive_roughness_subsurface"?: [m, e, r, s]}`, or the older
/// form `{"global_metalness_emissive_roughness": [m, e, r]}`. Each value is `0`–`255`; the
/// four-value form may be written `"#SSMMEERR"` (subsurface first), the three-value form
/// `"#MMEERR"`. An object with both members is read by the four-value one.
#[derive(Clone, Debug, Default, PartialEq, Json)]
#[schema(write_with = write_kind)]
pub struct PbrFallback {
    /// The values as written; `None` when the object names neither member (see
    /// [`PbrFallback::mers`]).
    pub value: Option<PbrValue>,
    /// Members the game does not know, kept for write-back.
    pub extra: UnknownMembers,
}

/// The two forms of a kind's fallback values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Json)]
#[repr(u8)]
pub enum PbrValue {
    /// `global_metalness_emissive_roughness_subsurface`.
    Mers(Mers),
    /// `global_metalness_emissive_roughness`: the game reads it with subsurface 0.
    Mer(Mer),
}

/// Metalness, emissive, roughness and subsurface, each 0–255.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Json)]
pub struct Mers {
    /// How metallic the surface is.
    pub metalness: u8,
    /// How much light the surface gives off.
    pub emissive: u8,
    /// How rough the surface is.
    pub roughness: u8,
    /// How much light scatters below the surface.
    pub subsurface: u8,
}

impl Mers {
    /// `[0, 0, 255, 0]`: the game's values for every kind without a file.
    pub const DEFAULT: Self = Self {
        metalness: 0,
        emissive: 0,
        roughness: 255,
        subsurface: 0,
    };
}

/// Metalness, emissive and roughness, each 0–255.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Json)]
pub struct Mer {
    /// How metallic the surface is.
    pub metalness: u8,
    /// How much light the surface gives off.
    pub emissive: u8,
    /// How rough the surface is.
    pub roughness: u8,
}

/// One kind's object. The four-value member is read when present; else the three-value
/// member; an object with neither is the four-value form with the game's values, since a
/// three-value form without its member cannot be told from it. A value that fails ends the read
/// of the object: the game's reader tells nothing of its unknown members then.
impl FromJson for PbrFallback {
    const EXPECTED: Option<Expected> = Some(Expected::Object);

    fn from_json(node: &Node<'_>, read: &mut Read<'_>) -> Option<Self> {
        if read.stopped() {
            return None;
        }
        let members = read.object(node)?;
        let written = |key: &str| members.get(key).filter(|member| !member.value().is_null());
        let (value, known): (_, &[&str]) = if let Some(four) = written(MERS) {
            // `[m, e, r, s]` is `[r, g, b, a]`; the hex form has subsurface (alpha) first.
            let Rgba8 {
                red,
                green,
                blue,
                alpha,
            } = Rgba8::from_json(&four, read)?;
            let mers = Mers {
                metalness: red,
                emissive: green,
                roughness: blue,
                subsurface: alpha,
            };
            (Some(PbrValue::Mers(mers)), &[MERS])
        } else {
            let three = match written(MER) {
                Some(three) => Some(Rgb8::from_json(&three, read)?),
                None => None,
            };
            let mer = three.map(|Rgb8 { red, green, blue }| {
                PbrValue::Mer(Mer {
                    metalness: red,
                    emissive: green,
                    roughness: blue,
                })
            });
            (mer, &[MERS, MER])
        };
        let extra = read::unknown(read, &members, known);
        Some(Self { value, extra })
    }
}

bedrock_addon_core::impl_schema_leaf!(PbrFallback);
bedrock_addon_core::impl_no_molang!(PbrFallback);

impl PbrFallback {
    /// The values the game uses: the four written, the three written with subsurface 0, or
    /// [`Mers::DEFAULT`] when the object names neither.
    #[must_use]
    pub fn mers(&self) -> Mers {
        match self.value {
            Some(PbrValue::Mers(mers)) => mers,
            Some(PbrValue::Mer(mer)) => Mers {
                metalness: mer.metalness,
                emissive: mer.emissive,
                roughness: mer.roughness,
                subsurface: 0,
            },
            None => Mers::DEFAULT,
        }
    }
}

impl PbrFallbackSettings {
    /// The values the game uses for blocks.
    #[must_use]
    pub fn blocks(&self) -> Mers {
        self.blocks
            .as_ref()
            .map_or(Mers::DEFAULT, PbrFallback::mers)
    }

    /// The values the game uses for entities.
    #[must_use]
    pub fn actors(&self) -> Mers {
        self.actors
            .as_ref()
            .map_or(Mers::DEFAULT, PbrFallback::mers)
    }

    /// The values the game uses for particles.
    #[must_use]
    pub fn particles(&self) -> Mers {
        self.particles
            .as_ref()
            .map_or(Mers::DEFAULT, PbrFallback::mers)
    }

    /// The values the game uses for items.
    #[must_use]
    pub fn items(&self) -> Mers {
        self.items.as_ref().map_or(Mers::DEFAULT, PbrFallback::mers)
    }
}

/// One kind's object, in the form it was read in, then its unknown members. One named like the
/// three-value member is one only beside the four-value member, which the reader takes first;
/// one named like the four-value member is refused whatever the form.
fn write_kind(kind: &PbrFallback, w: &mut Writer) -> Result<(), EncodeError> {
    w.begin_object()?;
    let known: &[&str] = match kind.value {
        Some(PbrValue::Mers(mers)) => {
            let Mers {
                metalness,
                emissive,
                roughness,
                subsurface,
            } = mers;
            w.member(
                MERS,
                &Rgba8::new(metalness, emissive, roughness, subsurface),
            )?;
            &[MERS]
        }
        Some(PbrValue::Mer(mer)) => {
            w.member(MER, &Rgb8::new(mer.metalness, mer.emissive, mer.roughness))?;
            &[MERS, MER]
        }
        None => &[MERS, MER],
    };
    for (key, value) in kind.extra.iter() {
        w.key(key)?;
        if known.contains(&key) {
            return Err(w.refuse(Unrepresentable::Unsupported));
        }
        w.write(value)?;
    }
    w.end_object()
}

mod codec {
    //! Reading and writing `minecraft:pbr_fallback_settings`.

    use super::PbrFallbackSettings;
    use crate::read;
    use crate::write;
    use bedrock_addon_core::diagnostic::Diagnostics;
    use bedrock_addon_core::versioning::{ParseCx, VersionStruct};
    use bedrock_addon_json::{EncodeError, JsonSlice, Value};

    impl VersionStruct for PbrFallbackSettings {
        fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
            read::payload(payload, cx, d)
        }

        fn write(&self) -> Result<Value, EncodeError> {
            write::json(self, "minecraft:pbr_fallback_settings")
        }
    }
}
