//! The structure as written in format 1, and its step to format 2.
//!
//! Format 1 holds `block_indices` as a List of exactly two Lists of Int; every other member is
//! the same as in [`crate::Structure`]. Vanilla's own structures are format 1 up to 1.26.45;
//! the game itself now writes format 2.

use indexmap::IndexMap;
use nbtx::{Compound, Value, ValueList};

use crate::read::{self, Step, fail, ints};
use crate::write::{self, Tree};
use crate::{BlockIndices, Layout, Palette, text};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{Upgrade, UpgradeCx, Versioned};
use bedrock_addon_json::{EncodeError, JsonPath};

/// A structure as written in format 1: [`crate::Structure`] with the two lists of Int
/// of format 1 in place of [`BlockIndices`].
#[derive(Clone, Debug, PartialEq)]
pub struct Structure {
    /// NBT `neighbor_aware_block_upgrade_version`, as in the newest format.
    pub neighbor_aware_block_upgrade_version: Option<i32>,
    /// The size of the box in blocks, x, y, z (NBT `size`).
    pub size: [i32; 3],
    /// NBT `structure_world_origin`.
    pub structure_world_origin: [i32; 3],
    /// The blocks, palettes and entities (NBT `structure`).
    pub structure: Contents,
    /// Root tags the format does not define, kept for write-back.
    pub extra: Compound,
    /// How the file was laid out, so an unchanged structure is written back byte for byte.
    #[doc(hidden)]
    pub layout: Layout,
}

/// The blocks, palettes and entities of a format 1 [`Structure`] (NBT `structure`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Contents {
    /// The two layers of palette indices (NBT `block_indices`, a list of exactly two lists of
    /// Ints of equal length): layer 0 is the block, layer 1 the extra block in the same position.
    pub block_indices: [Vec<i32>; 2],
    /// The entities, as in the newest format.
    pub entities: Vec<Compound>,
    /// The palettes by name, as in the newest format.
    pub palette: IndexMap<String, Palette>,
    /// Tags the format does not define, kept for write-back.
    pub extra: Compound,
}

impl Versioned for Structure {
    /// The one source of format 1: [`Structure::FORMAT_VERSION`] is its major.
    const VERSION: FormatVersion = FormatVersion::new(1, 0, 0);
}

/// Every member is carried over. Layer 0 becomes the primary layer; layer 1 becomes the
/// secondary layer unless it is all -1 (or empty), which the game's own load drops. The file's
/// layout is kept, so tag order survives the write at format 2.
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

/// The format 1 steps over `root`, after `format_version`.
pub(crate) fn read(root: &Compound, cx: &LoadContext) -> Step<Structure> {
    let parts = read::parts(root, cx, block_indices)?;
    Ok(Structure {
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
        layout: Layout::default(),
    })
}

/// The format 1 block indices: a List of exactly two Lists of equal length, each element read
/// as an Int, holding one index per position of `size`.
fn block_indices(body: &Compound, size: [i32; 3]) -> Step<[Vec<i32>; 2]> {
    const FIELD: &str = "block_indices";
    let invalid = |text| fail(text, &JsonPath::new().with(&["structure", FIELD]));
    let layers = read::layer_list(body)?;
    if layers.len() != 2 {
        return Err(invalid(text::two_arrays(FIELD, 1, layers.len())));
    }
    // A list holds one tag type, so the two layers are Lists or neither is: vanilla's "second
    // array" text cannot be reached from a file.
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
    /// The `format_version` of format 1.
    pub const FORMAT_VERSION: i32 = <Self as Versioned>::VERSION.major as i32;

    /// The tree vanilla's format 1 writer produced.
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
        })
    }

    /// The structure's file at format 1: little-endian NBT. A loaded structure that was not
    /// changed is written back byte for byte.
    ///
    /// # Errors
    ///
    /// Returns an [`EncodeError`] when a string or tag name is longer than 32 767 bytes or
    /// containers nest deeper than 512.
    pub fn to_bytes(&self) -> Result<Vec<u8>, EncodeError> {
        write::finish(self.tree(), &self.layout)
    }
}
