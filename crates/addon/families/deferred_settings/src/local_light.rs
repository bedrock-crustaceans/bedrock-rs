//! `minecraft:local_light_settings`: the light each block gives off in the deferred renderer.

use indexmap::IndexMap;

use super::read;
use super::value::Rgb8;
use bedrock_addon_core::diagnostic::Code;
use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::id::BlockId;
use bedrock_addon_core::read::{Expected, Node, Read};
use bedrock_addon_core::schema::{FromJson, Schema, read_entries};
use bedrock_addon_json::UnknownMembers;
use std::collections::HashSet;

/// The local lights of the deferred renderer (`minecraft:local_light_settings`, the one file
/// `local_lighting/local_lighting.json` of each pack), at its only format version (1.21.120).
///
/// JSON: `{"format_version": "1.21.120", "minecraft:local_light_settings": {"<block>":
/// {"light_type"?: "static_light" | "point_light", "light_color"?: colour}, …}}`. Every pack's
/// file counts: per block the highest-priority pack's entry wins. A block without an entry
/// keeps the game's own light.
#[derive(Clone, Debug, Default, PartialEq)]
#[doc(alias = "minecraft:local_light_settings")]
#[doc(alias = "local_lighting")]
pub struct LocalLightSettings {
    /// The light of each block, by block identifier, in document order.
    pub lights: IndexMap<BlockId, LocalLight>,
}

/// The light one block gives off.
#[derive(Clone, Debug, Default, PartialEq, Schema)]
pub struct LocalLight {
    /// Whether the light is a point light (JSON `light_type`; see
    /// [`LocalLight::light_type`]).
    pub light_type: Option<LightType>,
    /// The light's colour (JSON `light_color`); left out, the block keeps the game's standard
    /// light colour.
    pub light_color: Option<Rgb8>,
    /// Members the game does not know, kept for write-back.
    pub extra: UnknownMembers,
}

/// The kind of a block's local light.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Schema)]
#[schema(string_only, rename_all = "snake_case")]
#[repr(u8)]
#[non_exhaustive]
pub enum LightType {
    /// `"static_light"`: lights its surroundings without a moving highlight; the default.
    #[default]
    StaticLight,
    /// `"point_light"`: a point light with specular highlights and shadows.
    PointLight,
}

/// The entries of the file, each by the block it names. Every entry is read, so every failing
/// one is reported; one failure rejects the file. Of two keys that name one block (`torch`,
/// `minecraft:torch`) the later entry stands, with a `DuplicateIdentifier` information. The
/// game keeps both strings and resolves each to the same block without a word, so the finding
/// is the crate's own.
impl FromJson for LocalLightSettings {
    const EXPECTED: Option<Expected> = Some(Expected::Object);

    fn from_json(node: &Node<'_>, read: &mut Read<'_>) -> Option<Self> {
        let mut seen = HashSet::new();
        let lights = read_entries::<BlockId, LocalLight>(node, read, |entry, read| {
            let light = LocalLight::from_json(entry, read)?;
            let block = BlockId::parse(entry.path().last_key().unwrap_or_default());
            if !seen.insert(block) {
                read.push(read::info(
                    entry,
                    Code::from(&core_codes::DUPLICATE_IDENTIFIER),
                ));
            }
            Some(light)
        })?;
        Some(Self { lights })
    }
}

bedrock_addon_core::impl_no_molang!(LocalLightSettings);

super::defaults! {
    LocalLight {
        light_type: LightType = LightType::StaticLight;
    }
}

mod codec {
    //! Reading and writing `minecraft:local_light_settings`.

    use super::LocalLightSettings;
    use crate::read;
    use crate::write;
    use bedrock_addon_core::diagnostic::Diagnostics;
    use bedrock_addon_core::versioning::{ParseCx, VersionStruct};
    use bedrock_addon_json::{EncodeError, JsonSlice, Value};

    impl VersionStruct for LocalLightSettings {
        fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
            read::payload(payload, cx, d)
        }

        fn write(&self) -> Result<Value, EncodeError> {
            write::json(&self.lights, "minecraft:local_light_settings")
        }
    }
}
