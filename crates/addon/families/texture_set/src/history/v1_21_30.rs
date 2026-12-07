//! The texture set of format 1.21.30: the last schema the client reads with `JsonUtil`. It holds
//! the layers of the newest document, which reads the same members from 1.26.60 on (with
//! `color` required).

use super::super::TextureSet as Latest;
use super::super::read::{Schema, V1_21_30};
use super::super::types::{LayerValue, Rgb, Rgba, TextureName};
use super::super::write::{self, parse_layers};
use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::schema::Json;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{
    ParseCx, Upgrade, UpgradeCx, VersionStruct, Versioned, write_payload,
};
use bedrock_addon_json::{EncodeError, JsonSlice, Value};

/// A texture set as format 1.21.30 writes it: the four layers of 1.16.100 and
/// `metalness_emissive_roughness_subsurface`. Any other member fails the client's schema.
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
    /// JSON `metalness_emissive_roughness_subsurface`.
    #[schema(write_with = write::rgba)]
    pub metalness_emissive_roughness_subsurface: Option<LayerValue<Rgba>>,
}

// The newest struct derives its Molang walk; this one holds none.
bedrock_addon_core::impl_no_molang!(TextureSet);

impl From<Latest> for TextureSet {
    fn from(set: Latest) -> Self {
        Self {
            color: set.color,
            normal: set.normal,
            heightmap: set.heightmap,
            metalness_emissive_roughness: set.metalness_emissive_roughness,
            metalness_emissive_roughness_subsurface: set.metalness_emissive_roughness_subsurface,
        }
    }
}

impl Versioned for TextureSet {
    const VERSION: FormatVersion = V1_21_30;
}

impl VersionStruct for TextureSet {
    fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
        parse_layers(payload, Schema::V1_21_30, &cx.at, d).map(Self::from)
    }

    fn write(&self) -> Result<Value, EncodeError> {
        write_payload(self)
    }
}

/// The step `v1_21_30 → v1_26_60`: the layers move unchanged. The newest document requires
/// `color`, and every 1.21.30 set that loaded has one.
impl Upgrade for TextureSet {
    type Next = Latest;

    fn upgrade(self, _: &mut UpgradeCx<'_>) -> Latest {
        Latest {
            color: self.color,
            normal: self.normal,
            heightmap: self.heightmap,
            metalness_emissive_roughness: self.metalness_emissive_roughness,
            metalness_emissive_roughness_subsurface: self.metalness_emissive_roughness_subsurface,
        }
    }
}
