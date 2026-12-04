//! The texture set of format 1.16.100: the first schema, without
//! `metalness_emissive_roughness_subsurface`.

use super::super::TextureSet as Latest;
use super::super::read::{Schema, V1_16_100};
use super::super::types::{LayerValue, Rgb, Rgba, TextureName};
use super::super::write::{self, parse_layers};
use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::schema::Json;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{
    ParseCx, Upgrade, UpgradeCx, VersionStruct, Versioned, write_payload,
};
use bedrock_addon_json::{EncodeError, JsonSlice, Value};

/// A texture set as format 1.16.100 writes it: `color`, `normal`, `heightmap` and
/// `metalness_emissive_roughness`. Any other member fails the client's schema.
#[derive(Clone, Debug, Default, PartialEq, Json)]
pub struct TextureSet {
    /// JSON `color`.
    #[schema(write_with = write::rgba)]
    pub color: Option<LayerValue<Rgba>>,
    /// JSON `normal`.
    pub normal: Option<TextureName>,
    /// JSON `heightmap`.
    pub heightmap: Option<TextureName>,
    /// JSON `metalness_emissive_roughness`.
    #[schema(write_with = write::rgb)]
    pub metalness_emissive_roughness: Option<LayerValue<Rgb>>,
}

// The newest struct derives its Molang walk; this one holds none.
bedrock_addon_core::impl_no_molang!(TextureSet);

impl Versioned for TextureSet {
    const VERSION: FormatVersion = V1_16_100;
}

impl VersionStruct for TextureSet {
    fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
        let set = parse_layers(payload, Schema::V1_16_100, &cx.at, d)?;
        Some(Self {
            color: set.color,
            normal: set.normal,
            heightmap: set.heightmap,
            metalness_emissive_roughness: set.metalness_emissive_roughness,
        })
    }

    fn write(&self) -> Result<Value, EncodeError> {
        write_payload(self)
    }
}

impl TextureSet {
    /// The same layers as the newest document holds them.
    fn widen(self) -> Latest {
        Latest {
            color: self.color,
            normal: self.normal,
            heightmap: self.heightmap,
            metalness_emissive_roughness: self.metalness_emissive_roughness,
            metalness_emissive_roughness_subsurface: None,
        }
    }
}

/// The step `v1_16_100 → v1_21_30`: the four layers move unchanged and
/// `metalness_emissive_roughness_subsurface` is absent.
impl Upgrade for TextureSet {
    type Next = Latest;

    fn upgrade(self, _: &mut UpgradeCx<'_>) -> Latest {
        self.widen()
    }
}
