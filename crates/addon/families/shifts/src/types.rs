//! The shifts types.

use bedrock_addon_core::schema::Schema;

/// A behaviour pack's `shifts.json` (`minecraft:shifts`): the named, ordered lists of steps the
/// server keeps for the client's texture shifts.
///
/// JSON: `{"format_version": "1.26.20", "minecraft:shifts": {"collections": [{"collection":
/// "ns:name", "steps": ["…"]}]}}`. Every member is required and an unknown member fails the
/// whole file.
#[doc(alias = "minecraft:shifts")]
#[doc(alias = "shifts.json")]
#[derive(Clone, Debug, Default, PartialEq, Schema)]
pub struct ShiftsFile {
    /// The collections, in file order (JSON `collections`). An empty array is a file that
    /// registers nothing.
    pub collections: Vec<ShiftCollection>,
}

/// One collection (`bp.shifts()`): a namespaced name and the ordered names of its steps. A step
/// is only a name: the game checks no minimum count, no uniqueness and no pattern, and no
/// pack file binds a step to a texture in 1.26.70.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct ShiftCollection {
    /// The collection's name (JSON `collection`): `namespace:name`, a namespace other than
    /// `minecraft` unless the pack is the base game's.
    pub collection: String,
    /// The steps, in order (JSON `steps`).
    pub steps: Vec<String>,
}

impl ShiftCollection {
    /// The collection name as an identifier, compared byte for byte.
    pub fn id(&self) -> bedrock_addon_core::id::ShiftCollectionName {
        bedrock_addon_core::id::ShiftCollectionName::parse(self.collection.as_str())
    }
}
