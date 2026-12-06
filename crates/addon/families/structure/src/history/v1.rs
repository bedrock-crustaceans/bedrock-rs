//! The structure as written in format 1, and its step to format 2.
//!
//! Format 1 holds `block_indices` as a List of exactly two Lists of Int; every other member is
//! the same as in [`crate::Structure`]. The game now writes format 2.

use indexmap::IndexMap;
use nbtx::{Compound, Value, ValueList};

use crate::read::{self, Step, fail, ints};
use crate::write::{self, Tree};
use crate::{BlockIndices, Layout, Palette, text};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{Upgrade, UpgradeCx, Versioned};
use bedrock_addon_json::{EncodeError, JsonPath};

/// A structure as written in format 1: [`crate::Structure`] with two lists of Int in place of
/// [`BlockIndices`].
#[derive(Clone, Debug, PartialEq)]
pub struct Structure {
    pub neighbor_aware_block_upgrade_version: Option<i32>,
    pub size: [i32; 3],
    pub structure_world_origin: [i32; 3],
    pub structure: Contents,
    pub extra: Compound,
    #[doc(hidden)]
    pub layout: Layout,
}

/// The blocks, palettes and entities of a format 1 [`Structure`] (NBT `structure`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Contents {
    /// The two layers of palette indices (NBT `block_indices`, a list of exactly two lists of
    /// Ints of equal length): layer 0 is the block, layer 1 the extra block in the same position.
    pub block_indices: [Vec<i32>; 2],
    pub entities: Vec<Compound>,
    pub palette: IndexMap<String, Palette>,
    pub extra: Compound,
}

impl Versioned for Structure {
    const VERSION: FormatVersion = FormatVersion::new(1, 0, 0);
}

/// Layer 1 becomes the secondary layer unless it is all -1 (or empty), which the game drops.
impl Upgrade for Structure {
    type Next = crate::Structure;

    fn upgrade(self, _: &mut UpgradeCx<'_>) -> Self::Next {
        let [primary, secondary] = self.structure.block_indices;
        crate::Structure {
            neighbor_aware_block_upgrade_version: self.neighbor_aware_block_upgrade_version,
            size: self.size,
            structure_world_origin: self.structure_world_origin,
            structure: crate::Contents {
                block_indices: BlockIndices::from_layers(primary, Some(secondary)),
                entities: self.structure.entities,
                palette: self.structure.palette,
                extra: self.structure.extra,
            },
            extra: self.extra,
            layout: self.layout,
        }
    }
}

pub(crate) fn read(root: &Compound, cx: &LoadContext) -> Step<(Structure, Option<read::Packed>)> {
    let parts = read::parts(root, cx, block_indices)?;
    let structure = Structure {
        neighbor_aware_block_upgrade_version: parts.neighbor_aware_block_upgrade_version,
        size: parts.size,
        structure_world_origin: parts.structure_world_origin,
        structure: Contents {
            block_indices: parts.block_indices,
            entities: parts.entities,
            palette: parts.palette,
            extra: parts.body_extra,
        },
        extra: parts.extra,
        layout: Layout {
            compression: parts.compression,
            ..Layout::default()
        },
    };
    Ok((structure, parts.packed))
}

fn block_indices(body: &Compound, size: [i32; 3]) -> Step<[Vec<i32>; 2]> {
    const FIELD: &str = "block_indices";
    let invalid = |text| fail(text, &JsonPath::new().with(&["structure", FIELD]));
    let layers = read::layer_list(body)?;
    if layers.len() != 2 {
        return Err(invalid(text::two_arrays(FIELD, 1, layers.len())));
    }
    // A list holds one tag type, so vanilla's "second array" text cannot be reached.
    let ValueList::List(layers) = layers else {
        return Err(invalid(text::first_array(FIELD)));
    };
    let [first, second] = [ints(&layers[0]), ints(&layers[1])];
    if first.len() != second.len() {
        return Err(invalid(text::same_size(FIELD)));
    }
    read::check_volume(first.len(), size)?;
    Ok([first, second])
}

impl Structure {
    pub const FORMAT_VERSION: i32 = <Self as Versioned>::VERSION.major as i32;

    pub(crate) fn tree(&self) -> Value {
        let [first, second] = &self.structure.block_indices;
        let layers = vec![write::list_of_ints(first), write::list_of_ints(second)];
        write::root_tree(Tree {
            format_version: Self::FORMAT_VERSION,
            neighbor_aware_block_upgrade_version: self.neighbor_aware_block_upgrade_version,
            size: self.size,
            structure_world_origin: self.structure_world_origin,
            block_indices: Value::List(ValueList::List(layers)),
            entities: &self.structure.entities,
            palette: &self.structure.palette,
            body_extra: &self.structure.extra,
            extra: &self.extra,
            compression: self.layout.compression,
        })
    }

    /// The structure's file at format 1: little-endian NBT.
    ///
    /// # Errors
    ///
    /// Returns an [`EncodeError`] when a string or tag name is longer than 32 767 bytes or
    /// containers nest deeper than 512.
    pub fn to_bytes(&self) -> Result<Vec<u8>, EncodeError> {
        write::finish(self.tree(), &self.layout)
    }
}
