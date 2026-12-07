//! The older item formats, one struct per format version, and the chain between them.
//!
//! `v1_10_0` is the legacy item format (and every document that is not component based);
//! `v1_16_100` … `v1_26_0` are the component formats, each an instance of
//! [`ItemDocument`](crate::history::ItemDocument); `v1_26_30` is the first modern format
//! (its sound members bind level sound events); the newest format, 1.26.70, is
//! [`crate::Item`]. [`ItemHistory`] is the struct a file's
//! `format_version` selected, from `Item::parse_as_written`.

mod component;
mod document;
mod gates;
mod steps;

pub use component::{
    Armor, Chargeable, Component, Components, CustomComponentEntry, CustomComponentList,
    CustomComponents, LegacyDestroySpeed, LegacyDigger, LegacyDurability, LegacyFoodComponent,
    LegacyIcon, LegacyRepairable, LegacyStorageItem, OnUse, OnUseOn, RenderOffsets, UseDuration,
    Weapon,
};
pub use document::{Description, ItemDocument, pack, unpack};

pub(crate) use document::{
    SideCarPlace, binding, into_component_map, parse_parts, write_parts, written_components,
};
#[cfg(test)]
pub(crate) use gates::{GateRow, gate_with, release_threshold};
pub(crate) use gates::{HISTORY_ROWS, gate};

use bedrock_addon_core::document::{Document, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::version::FormatVersionInput;
use bedrock_addon_core::versioning::{self, Family, Loaded};
use bedrock_addon_json::JsonPath;

use crate::Item;

pub mod v1_10_0;
pub mod v1_26_30;
pub mod v1_26_50;

/// 1.16.100 (and 1.17.0–1.19.82): the dynamic map of every registered component, with the
/// pre-1.18 `food`, `durability` and `repairable` shapes.
pub mod v1_16_100 {
    /// The item document of this format version.
    pub type Item = super::ItemDocument<{ super::pack(1, 16, 100) }>;
}

/// 1.19.83: `food`, `durability` and `repairable` in their post-1.18 shape.
pub mod v1_19_83 {
    /// The item document of this format version.
    pub type Item = super::ItemDocument<{ super::pack(1, 19, 83) }>;
}

/// 1.20.0: the typed `description` with `category`.
pub mod v1_20_0 {
    /// The item document of this format version.
    pub type Item = super::ItemDocument<{ super::pack(1, 20, 0) }>;
}

/// 1.20.20: `description.menu_category`, `glint`; `armor` removed.
pub mod v1_20_20 {
    /// The item document of this format version.
    pub type Item = super::ItemDocument<{ super::pack(1, 20, 20) }>;
}

/// 1.20.30: the fixed component set; `food` without `on_consume`.
pub mod v1_20_30 {
    /// The item document of this format version.
    pub type Item = super::ItemDocument<{ super::pack(1, 20, 30) }>;
}

/// 1.20.40: `on_use`, `on_use_on`, `weapon`, `render_offsets` removed.
pub mod v1_20_40 {
    /// The item document of this format version.
    pub type Item = super::ItemDocument<{ super::pack(1, 20, 40) }>;
}

/// 1.20.50: `use_modifiers` and `tags`; `chargeable` and `use_duration` removed.
pub mod v1_20_50 {
    /// The item document of this format version.
    pub type Item = super::ItemDocument<{ super::pack(1, 20, 50) }>;
}

/// 1.20.60: `icon.textures`; unknown members are reported from here on.
pub mod v1_20_60 {
    /// The item document of this format version.
    pub type Item = super::ItemDocument<{ super::pack(1, 20, 60) }>;
}

/// 1.20.80: `custom_components` as a list of names.
pub mod v1_20_80 {
    /// The item document of this format version.
    pub type Item = super::ItemDocument<{ super::pack(1, 20, 80) }>;
}

/// 1.21.10: `damage_absorption`, `durability_sensor`.
pub mod v1_21_10 {
    /// The item document of this format version.
    pub type Item = super::ItemDocument<{ super::pack(1, 21, 10) }>;
}

/// 1.21.30: `bundle_interaction`, `dyeable`, `rarity`, `storage_item`.
pub mod v1_21_30 {
    /// The item document of this format version.
    pub type Item = super::ItemDocument<{ super::pack(1, 21, 30) }>;
}

/// 1.21.40: `block_placer.replace_block_item`.
pub mod v1_21_40 {
    /// The item document of this format version.
    pub type Item = super::ItemDocument<{ super::pack(1, 21, 40) }>;
}

/// 1.21.50: `compostable`.
pub mod v1_21_50 {
    /// The item document of this format version.
    pub type Item = super::ItemDocument<{ super::pack(1, 21, 50) }>;
}

/// 1.21.60: namespaced `menu_category.group`, `custom_components` entries, the storage
/// weight components.
pub mod v1_21_60 {
    /// The item document of this format version.
    pub type Item = super::ItemDocument<{ super::pack(1, 21, 60) }>;
}

/// 1.21.80: `icon` rebound.
pub mod v1_21_80 {
    /// The item document of this format version.
    pub type Item = super::ItemDocument<{ super::pack(1, 21, 80) }>;
}

/// 1.21.90: `kinetic_weapon`, `piercing_weapon`, `fire_resistant`, `swing_duration`,
/// `swing_sounds`, `wearable.hides_player_location`; keyed custom components.
pub mod v1_21_90 {
    /// The item document of this format version.
    pub type Item = super::ItemDocument<{ super::pack(1, 21, 90) }>;
}

/// 1.21.110: `menu_category.category` retyped (default `none`).
pub mod v1_21_110 {
    /// The item document of this format version.
    pub type Item = super::ItemDocument<{ super::pack(1, 21, 110) }>;
}

/// 1.26.0: `damage` 0–32767, `block_placer.aligned_placement`.
pub mod v1_26_0 {
    /// The item document of this format version.
    pub type Item = super::ItemDocument<{ super::pack(1, 26, 0) }>;
}

/// The item family of the version-chain machinery (hidden: only the loaders name it).
#[doc(hidden)]
pub struct ItemFamily;

bedrock_addon_core::version_chain! {
    family = ItemFamily;
    /// The struct an item file's `format_version` selected (the legacy item format for a
    /// document that is not component based).
    #[derive(Clone, Debug, PartialEq)]
    pub enum ItemHistory {
        /// The legacy item format.
        V1_10_0(v1_10_0::Item),
        /// The 1.16.100 format.
        V1_16_100(v1_16_100::Item),
        /// The 1.19.83 format.
        V1_19_83(v1_19_83::Item),
        /// The 1.20.0 format.
        V1_20_0(v1_20_0::Item),
        /// The 1.20.20 format.
        V1_20_20(v1_20_20::Item),
        /// The 1.20.30 format.
        V1_20_30(v1_20_30::Item),
        /// The 1.20.40 format.
        V1_20_40(v1_20_40::Item),
        /// The 1.20.50 format.
        V1_20_50(v1_20_50::Item),
        /// The 1.20.60 format.
        V1_20_60(v1_20_60::Item),
        /// The 1.20.80 format.
        V1_20_80(v1_20_80::Item),
        /// The 1.21.10 format.
        V1_21_10(v1_21_10::Item),
        /// The 1.21.30 format.
        V1_21_30(v1_21_30::Item),
        /// The 1.21.40 format.
        V1_21_40(v1_21_40::Item),
        /// The 1.21.50 format.
        V1_21_50(v1_21_50::Item),
        /// The 1.21.60 format.
        V1_21_60(v1_21_60::Item),
        /// The 1.21.80 format.
        V1_21_80(v1_21_80::Item),
        /// The 1.21.90 format.
        V1_21_90(v1_21_90::Item),
        /// The 1.21.110 format.
        V1_21_110(v1_21_110::Item),
        /// The 1.26.0 format.
        V1_26_0(v1_26_0::Item),
        /// The 1.26.30 format.
        V1_26_30(v1_26_30::Item),
        /// The 1.26.50 format.
        V1_26_50(v1_26_50::Item),
        /// The newest format, 1.26.70.
        V1_26_70(crate::Item),
    }
    beta = /// A beta document.
    Beta(crate::Beta);
}

impl ItemHistory {
    /// Runs the remaining upgrade steps on a document
    /// [`Item::parse_as_written`](bedrock_addon_core::document::JsonDocument::parse_as_written)
    /// gave: the chain's checks `Item::parse` runs, without its resource-pack rule (an item at
    /// 1.16.100 or later refused in a resource pack), which `parse_as_written` does not apply
    /// either. A beta document is rejected here; it has no stable form.
    ///
    /// # Errors
    ///
    /// Returns [`Rejected`] when the document is a beta one, or a remaining upgrade step leaves an
    /// error finding.
    pub fn upgrade(
        document: Document<ItemHistory>,
        cx: &LoadContext,
    ) -> Result<Document<Item>, Rejected> {
        let (any, origin, version, diagnostics) = document.into_parsed_parts();
        let identity = versioning::Identity {
            identifier: Some(any.identifier().to_owned()),
            runtime_identifier: None,
        };
        let written = FormatVersionInput {
            version: version.written.or(Some(version.effective)),
            beta_literal: version.beta,
            prerelease: false,
        };
        let at = JsonPath::new().child(ItemFamily::PAYLOAD_KEY);
        let parsed = versioning::Parsed::<ItemFamily>::from_value(
            Some(any),
            version,
            written,
            at,
            diagnostics,
        )
        .with_identity(identity);
        let outcome = versioning::finish::<ItemFamily>(parsed, cx);
        let diagnostics = outcome.diagnostics.located(&origin);
        match outcome.value {
            Some(Loaded::Stable(item)) => {
                Ok(Document::new(item, origin, outcome.version, diagnostics))
            }
            _ => Err(Rejected::new(origin, diagnostics)),
        }
    }

    /// The identifier the document names.
    pub fn identifier(&self) -> &str {
        match self {
            ItemHistory::V1_10_0(v) => &v.description.identifier,
            ItemHistory::V1_16_100(v) => &v.description.identifier,
            ItemHistory::V1_19_83(v) => &v.description.identifier,
            ItemHistory::V1_20_0(v) => &v.description.identifier,
            ItemHistory::V1_20_20(v) => &v.description.identifier,
            ItemHistory::V1_20_30(v) => &v.description.identifier,
            ItemHistory::V1_20_40(v) => &v.description.identifier,
            ItemHistory::V1_20_50(v) => &v.description.identifier,
            ItemHistory::V1_20_60(v) => &v.description.identifier,
            ItemHistory::V1_20_80(v) => &v.description.identifier,
            ItemHistory::V1_21_10(v) => &v.description.identifier,
            ItemHistory::V1_21_30(v) => &v.description.identifier,
            ItemHistory::V1_21_40(v) => &v.description.identifier,
            ItemHistory::V1_21_50(v) => &v.description.identifier,
            ItemHistory::V1_21_60(v) => &v.description.identifier,
            ItemHistory::V1_21_80(v) => &v.description.identifier,
            ItemHistory::V1_21_90(v) => &v.description.identifier,
            ItemHistory::V1_21_110(v) => &v.description.identifier,
            ItemHistory::V1_26_0(v) => &v.description.identifier,
            ItemHistory::V1_26_30(v) => v.description.identifier.as_str(),
            ItemHistory::V1_26_50(v) => v.description.identifier.as_str(),
            ItemHistory::V1_26_70(v) => v.description.identifier.as_str(),
            ItemHistory::Beta(v) => v.description.identifier.as_str(),
        }
    }
}
