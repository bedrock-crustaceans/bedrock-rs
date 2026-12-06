//! Structures: `structures/**/*.mcstructure` of a behaviour pack, little-endian NBT. [`Structure`]
//! is format 2; format 1 is read as [`history::v1::Structure`] and upgraded, see [`history`].

#![cfg_attr(docsrs, feature(doc_cfg))]

pub mod codes;
mod compress;
pub mod history;
mod read;
mod text;
mod validate;
mod write;

use std::collections::BTreeMap;

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::load::{Accept, CollectionLoader, LoadContext, StackCx, Walk, WalkFile};
use bedrock_addon_core::pack_identity::{PackPath, PackRef, PackSide};
use indexmap::IndexMap;

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Phase, builders};
use bedrock_addon_core::document::{
    Content, Document, Files, FilesBuilder, FilesRule, Rejected, unversioned,
};
use bedrock_addon_core::id::StructureId;
use bedrock_addon_core::versioning::Versioned;
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::{EncodeError, WriteStyle};

/// A structure template (`.mcstructure`) in format 2: a box of block indices into named
/// palettes, plus the entities saved with it.
///
/// Every rule of the format fails the whole file; the game then tries the next pack of the stack.
#[derive(Clone, Debug, PartialEq)]
#[doc(alias = "mcstructure")]
pub struct Structure {
    /// NBT `neighbor_aware_block_upgrade_version`, 0 or 1. Absent reads as 0: walls are
    /// re-connected to their neighbours when placed; 1 places them as stored.
    pub neighbor_aware_block_upgrade_version: Option<i32>,
    /// The size of the box in blocks, x, y, z (NBT `size`, none negative).
    pub size: [i32; 3],
    /// Where the box's minimum corner was in the world it was saved from.
    pub structure_world_origin: [i32; 3],
    /// NBT `structure`.
    pub structure: Contents,
    /// Root tags the format does not define, kept for write-back.
    pub extra: nbtx::Compound,
    /// How the file was laid out, so an unchanged structure is written back byte for byte; not
    /// part of equality. Public only so struct-update syntax works outside the crate.
    #[doc(hidden)]
    pub layout: Layout,
}

/// The blocks, palettes and entities of a [`Structure`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Contents {
    pub block_indices: BlockIndices,
    /// The entities, as raw actor NBT; not validated.
    pub entities: Vec<nbtx::Compound>,
    /// The palettes by name; [`Structure::DEFAULT_PALETTE`] is the one placed.
    pub palette: IndexMap<String, Palette>,
    /// Tags the format does not define, kept for write-back.
    pub extra: nbtx::Compound,
}

/// The palette indices of a [`Structure`]'s box: one layer, and a second where the structure has
/// one.
///
/// Positions run z fastest, then y, then x ([`Structure::index`]); a negative index leaves the
/// world's block in place, an index past the palette places air. Both layers have the box's
/// volume as length, or are empty.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlockIndices {
    pub primary: Vec<i32>,
    /// The extra block in the same position (water in a waterlogged block). `None` when the file
    /// has none; the game drops a second layer of all -1 on load.
    pub secondary: Option<Vec<i32>>,
}

impl BlockIndices {
    pub(crate) fn from_layers(primary: Vec<i32>, secondary: Option<Vec<i32>>) -> Self {
        Self {
            primary,
            secondary: secondary.filter(|layer| layer.iter().any(|index| *index != -1)),
        }
    }
}

/// One palette of a [`Structure`]: the blocks its indices name and per-position data.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Palette {
    /// The blocks, as raw block NBT `{name, states, version}`; the game resolves an entry only when
    /// the structure is placed.
    pub block_palette: Vec<nbtx::Compound>,
    /// Block entities and scheduled ticks by position index.
    pub block_position_data: BTreeMap<i32, BlockPositionData>,
    /// Tags the format does not define, kept for write-back.
    pub extra: nbtx::Compound,
}

/// What one position of a [`Palette`] carries besides its block.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlockPositionData {
    /// The block entity, as raw NBT.
    pub block_entity_data: Option<nbtx::Compound>,
    /// Scheduled block ticks.
    pub tick_queue_data: Option<Vec<TickQueueEntry>>,
    /// Tags the format does not define, kept for write-back.
    pub extra: nbtx::Compound,
}

/// One scheduled tick of a block position.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TickQueueEntry {
    /// Ticks until the block ticks; absent, or not an Int, reads as 0 ([`TickQueueEntry::tick_delay`]).
    pub tick_delay: Option<i32>,
    /// Tags the format does not define, kept for write-back.
    pub extra: nbtx::Compound,
}

/// How a structure file stores its `structure` tag (the Int `compression`).
///
/// It is part of the file's [`Layout`], not of the value, so it never decides equality. A structure
/// read from a compressed file is written compressed again; [`Structure::with_compression`] sets it
/// for one built in code. The game writes `structure export` compressed and a world's structures
/// plain.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Compression {
    /// `compression` 0, or the tag absent: `structure` is a compound.
    #[default]
    Plain,
    /// `compression` 1: `structure` is a `ByteArray` of a zlib stream (RFC 1950, header
    /// included) of the compound as a little-endian NBT root tag.
    Zlib,
}

impl Compression {
    pub(crate) const fn tag(self) -> i32 {
        match self {
            Self::Plain => 0,
            Self::Zlib => 1,
        }
    }
}

/// The on-disk layout of a loaded [`Structure`], kept so that write-back reproduces the file.
#[doc(hidden)]
#[derive(Clone, Default)]
pub struct Layout {
    /// The file's tree, root name included, when it differs from what the writer produces.
    pub(crate) source: Option<std::sync::Arc<nbtx::Named<nbtx::Value>>>,
    /// Bytes after the root tag, which vanilla does not read.
    pub(crate) trailing: Box<[u8]>,
    /// `None` when the file has no `compression` tag, which the game reads as 0.
    pub(crate) compression: Option<Compression>,
    /// Keeps the exact bytes the game compressed: another zlib does not reproduce them.
    pub(crate) deflated: Option<Deflated>,
}

#[derive(Clone)]
pub(crate) struct Deflated {
    /// The name of the root tag inside the stream.
    pub(crate) name: Box<[u8]>,
    pub(crate) data: Box<[u8]>,
}

impl PartialEq for Layout {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl std::fmt::Debug for Layout {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Layout")
            .field("kept", &self.source.is_some())
            .finish_non_exhaustive()
    }
}

impl Structure {
    /// Reads one structure file as written, not upgraded ([`history::parse_as_written`]).
    ///
    /// # Errors
    ///
    /// Returns [`Rejected`] when the file is not a structure the game loads.
    pub fn parse_as_written(
        path: &PackPath,
        bytes: &[u8],
        cx: &LoadContext,
    ) -> Result<Document<history::StructureHistory>, Rejected> {
        history::parse_as_written(PackRef::app_data(), PackSide::Behavior, path, bytes, cx)
    }

    /// The newest format, which this struct is; format 1 is [`history::v1::Structure`].
    pub const FORMAT_VERSION: i32 = <Self as Versioned>::VERSION.major as i32;
    /// The most bytes a zlib-compressed `structure` may inflate to (128 MiB); a file that inflates
    /// past this is refused. The game has no limit, so this is a guess kept high on purpose: a box
    /// of 64 x 384 x 64 blocks inflates to about 13 MB.
    ///
    /// It bounds the inflate buffer, not the tree parsed from it, which tiny tags can make many
    /// times larger: a caller reading untrusted files bounds the load's memory itself.
    pub const MAX_INFLATED_BYTES: usize = 128 << 20;
    pub const DEFAULT_PALETTE: &'static str = "default";
    /// The namespace of a structure file directly under `structures/`.
    pub const DEFAULT_NAMESPACE: &'static str = "mystructure";

    /// What the file was read as; [`Compression::Plain`] for a structure built in code.
    pub fn compression(&self) -> Compression {
        self.layout.compression.unwrap_or_default()
    }

    /// The structure with `compression` set, which [`Structure::to_bytes`] then writes.
    #[must_use]
    pub fn with_compression(mut self, compression: Compression) -> Self {
        self.layout.compression = (compression != Compression::Plain).then_some(compression);
        if compression == Compression::Plain {
            self.layout.deflated = None;
        }
        self
    }

    /// 0 when absent.
    pub fn neighbor_aware_block_upgrade_version(&self) -> i32 {
        self.neighbor_aware_block_upgrade_version.unwrap_or(0)
    }
}

impl TickQueueEntry {
    /// 0 when absent.
    pub fn tick_delay(&self) -> i32 {
        self.tick_delay.unwrap_or(0)
    }
}

#[cfg(test)]
mod tests;

impl bedrock_addon_core::__private::Sealed for Structure {}

impl Content for Structure {
    const NAME: &'static str = "structure";
    const SIDES: &'static [PackSide] = &[PackSide::Behavior];

    fn parse(path: &PackPath, bytes: &[u8], cx: &LoadContext) -> Result<Document<Self>, Rejected> {
        parse_file(PackRef::app_data(), PackSide::Behavior, path, bytes, cx)
    }

    /// Writes the file's little-endian NBT, not JSON.
    fn write_json(&self, out: &mut Vec<u8>, _: WriteStyle) -> Result<(), EncodeError> {
        out.extend(self.to_bytes()?);
        Ok(())
    }

    /// Always unsupported: a structure is binary NBT; use [`write_json`](Content::write_json).
    fn to_json(&self) -> Result<String, EncodeError> {
        Err(EncodeError::unsupported(JsonPath::new()))
    }
}

pub(crate) fn parse_file(
    pack: PackRef,
    side: PackSide,
    path: &PackPath,
    bytes: &[u8],
    cx: &LoadContext,
) -> Result<Document<Structure>, Rejected> {
    history::upgrade(history::parse_as_written(pack, side, path, bytes, cx)?, cx)
}

const FOLDER: &str = "structures";
const EXTENSION: &str = ".mcstructure";

impl Structure {
    /// The identifier the game lists the file at `path` under, or `None` for a path that is not
    /// `structures/…/<name>.mcstructure`. A file directly under `structures/` is
    /// `mystructure:<name>`; deeper, the first folder is the namespace:
    /// `structures/stuff/towers/diamond.mcstructure` is `stuff:towers/diamond`.
    pub fn id_of(path: &PackPath) -> Option<StructureId> {
        let rest = path
            .as_str()
            .strip_prefix(FOLDER)?
            .strip_prefix('/')?
            .strip_suffix(EXTENSION)?;
        let id = match rest.split_once('/') {
            None => format!("{}:{rest}", Structure::DEFAULT_NAMESPACE),
            Some((namespace, name)) => format!("{namespace}:{name}"),
        };
        Some(StructureId::parse(id))
    }

    /// The file the game reads first for `id`: `structures/<namespace>/<name>.mcstructure`;
    /// `None` without a namespace, or for a name no pack path can hold.
    pub fn path_of(id: &StructureId) -> Option<PackPath> {
        let namespace = namespace(id)?;
        PackPath::new(&format!("{FOLDER}/{namespace}/{}{EXTENSION}", id.path())).ok()
    }

    /// The structure the game gets for `id`: the stack is walked from the top, and each pack
    /// offers [`path_of`](Self::path_of)'s file or, for a `mystructure` identifier and only when
    /// the pack lacks that file, `structures/<name>.mcstructure`. The first copy that loads wins;
    /// a copy that fails passes the turn to the next pack.
    ///
    /// `Ok(None)` when no pack has a copy that loads; the game then reads the world's own saved
    /// structures, which are not pack content.
    ///
    /// # Errors
    ///
    /// Returns a [`Diagnostic`] when the identifier has no namespace.
    #[allow(
        clippy::result_large_err,
        reason = "the crate's finding type; one per failed lookup"
    )]
    pub fn find<'a>(
        structures: &'a Files<Structure>,
        id: &StructureId,
    ) -> Result<Option<&'a Document<Structure>>, Diagnostic> {
        let Some(namespace) = namespace(id) else {
            return Err(Diagnostic::of(text::not_namespaced(id.as_str())).phase(Phase::Link));
        };
        let Some(primary) = Structure::path_of(id) else {
            return Ok(None);
        };
        let first = structures.get(&primary);
        // The root path is tried only for the default namespace.
        if namespace != Structure::DEFAULT_NAMESPACE {
            return Ok(first);
        }
        let Ok(secondary) = PackPath::new(&format!("{FOLDER}/{}{EXTENSION}", id.path())) else {
            return Ok(first);
        };
        // A pack whose primary copy failed has passed its turn, and the root copies of the packs
        // below it stand in at the primary path (`stand_ins`), so `first` has them.
        let failed_primary = |pack: &PackRef| {
            structures
                .rejected()
                .iter()
                .any(|r| r.origin.pack == *pack && keyed(&r.origin.path, &primary))
        };
        let second = structures
            .layers(&secondary)
            .find(|d| !failed_primary(&d.origin().pack));
        Ok(match (first, second) {
            (Some(a), Some(b)) => Some(if rank(b) < rank(a) { b } else { a }),
            (a, b) => a.or(b),
        })
    }

    /// The template a jigsaw pool element's `location` names: the top copy that loads of
    /// `structures/<location without its namespace>.mcstructure`. No `mystructure` rule applies.
    pub fn find_template<'a>(
        structures: &'a Files<Structure>,
        location: &StructureId,
    ) -> Option<&'a Document<Structure>> {
        let path = PackPath::new(&format!("{FOLDER}/{}{EXTENSION}", location.path())).ok()?;
        structures.get(&path)
    }
}

fn namespace(id: &StructureId) -> Option<&str> {
    id.namespace().filter(|namespace| !namespace.is_empty())
}

/// 0 is the top pack.
fn rank(document: &Document<Structure>) -> usize {
    document.origin().pack.index().unwrap_or(usize::MAX)
}

/// Whether `origin`, a subpack folder included, is `key`.
pub(crate) fn keyed(origin: &PackPath, key: &PackPath) -> bool {
    let (origin, key) = (origin.as_str(), key.as_str());
    origin == key
        || (origin.starts_with("subpacks/")
            && origin
                .strip_suffix(key)
                .is_some_and(|folder| folder.ends_with('/')))
}

#[allow(clippy::large_enum_variant, reason = "one per walked file, moved once")]
#[derive(Clone, Debug)]
#[doc(hidden)]
pub enum Parsed {
    File(PackPath, Result<Document<Structure>, Rejected>),
    Ignored(Diagnostic),
}

#[allow(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "vanilla compares the extension byte for byte"
)]
fn is_structure_or_template(path: &PackPath) -> bool {
    let path = path.as_str();
    path.ends_with(EXTENSION) || path.ends_with(".nbt")
}

const WALK: Walk = Walk::json_tree_in(&[FOLDER])
    .accept(Accept::Fn(is_structure_or_template))
    .top_down()
    .in_pack(read_in_pack);

/// A base-game pack's `.nbt` templates are the game's own jigsaw data: left out, so their bytes
/// are never asked for.
fn read_in_pack(path: &PackPath, cx: &LoadContext) -> bool {
    path.as_str().ends_with(EXTENSION) || !cx.is_base_game_pack
}

/// A `.nbt` file is a Java template, which the game reads from base-game packs only; anywhere
/// else it is an `IgnoredFile` info.
fn parse_walk_file(file: &WalkFile, cx: &LoadContext) -> Parsed {
    if !file.path.as_str().ends_with(EXTENSION) {
        return Parsed::Ignored(
            Diagnostic::of(&core_codes::IGNORED_FILE).in_file(&unversioned::origin_of(file)),
        );
    }
    Parsed::File(
        file.key.clone(),
        parse_file(file.pack.clone(), file.side, &file.path, &file.bytes, cx),
    )
}

/// The top copy that loads wins; a failed copy's own findings name its pack.
fn combine(parsed: Vec<Parsed>, stack: &StackCx<'_>) -> Files<Structure> {
    let mut builder =
        FilesBuilder::new(FilesRule::TopWinsFallback { fallback: None }, stack.options);
    let stand_ins = stand_ins(&parsed);
    for file in parsed {
        match file {
            Parsed::File(key, copy) => builder.push(key, copy),
            Parsed::Ignored(finding) => builder.push_diagnostic(finding),
        }
    }
    for (key, document) in stand_ins {
        builder.push(key, Ok(document));
    }
    builder.finish()
}

/// The root copies that stand in at a `mystructure` primary path.
///
/// Only where a pack's primary copy failed while the pack has a root copy that loaded: that root
/// copy hides the lower packs' root copies from [`Structure::find`], so every pack without a
/// primary copy offers its root copy under the primary path as well. A stand-in carries no
/// findings; its file reports them once.
fn stand_ins(parsed: &[Parsed]) -> Vec<(PackPath, Document<Structure>)> {
    type Copy = Result<Document<Structure>, Rejected>;
    let pack_of = |copy: &Copy| match copy {
        Ok(document) => document.origin().pack.clone(),
        Err(rejected) => rejected.origin.pack.clone(),
    };
    let mut by_key: IndexMap<&PackPath, Vec<&Copy>> = IndexMap::new();
    for file in parsed {
        if let Parsed::File(key, copy) = file {
            by_key.entry(key).or_default().push(copy);
        }
    }
    let mut out = Vec::new();
    for (primary, copies) in &by_key {
        let Some(roots) = root_of(primary).and_then(|root| by_key.get(&root)) else {
            continue;
        };
        let loaded_root = |pack: &PackRef| {
            roots
                .iter()
                .any(|root| matches!(root, Ok(document) if document.origin().pack == *pack))
        };
        let hidden = copies
            .iter()
            .any(|copy| matches!(copy, Err(rejected) if loaded_root(&rejected.origin.pack)));
        if !hidden {
            continue;
        }
        for document in roots.iter().filter_map(|root| root.as_ref().ok()) {
            let pack = &document.origin().pack;
            let has_primary = copies.iter().any(|copy| pack_of(copy) == *pack);
            if !has_primary {
                out.push((
                    (*primary).clone(),
                    Document::new(
                        document.value().clone(),
                        document.origin().clone(),
                        document.version().clone(),
                        Diagnostics::default(),
                    ),
                ));
            }
        }
    }
    out
}

fn root_of(primary: &PackPath) -> Option<PackPath> {
    let name = primary
        .as_str()
        .strip_prefix(FOLDER)?
        .strip_prefix('/')?
        .strip_prefix(Structure::DEFAULT_NAMESPACE)?
        .strip_prefix('/')?;
    PackPath::new(&format!("{FOLDER}/{name}")).ok()
}

/// The walk reports the `.nbt` templates it does not read and the combine adds the `mystructure`
/// stand-ins, which `load::files` has no shape for.
#[doc(hidden)]
pub const LOADER: CollectionLoader<Files<Structure>, Parsed> = CollectionLoader {
    walk: WALK,
    parse: parse_walk_file,
    combine,
    needs: &[],
    then: None,
};

impl Structure {
    /// The most positions [`Structure::new`] fills: 64 × 384 × 64, the largest box the game saves
    /// in the overworld.
    pub const NEW_FILL_LIMIT: usize = 64 * 384 * 64;

    /// A structure of `size` blocks that keeps every world block where it is placed: one -1 per
    /// position, no second layer, palettes or entities, origin `[0, 0, 0]`.
    ///
    /// The layer is left empty, which the game accepts for any size, when the box has no position
    /// or more than [`Structure::NEW_FILL_LIMIT`] of them; fill `block_indices` yourself for a
    /// larger box. Never panics, whatever the size.
    pub fn new(size: [i32; 3]) -> Structure {
        let volume = size
            .iter()
            .try_fold(1_usize, |volume, side| {
                volume.checked_mul(usize::try_from(*side).unwrap_or(0))
            })
            .filter(|volume| *volume <= Structure::NEW_FILL_LIMIT)
            .unwrap_or(0);
        Structure {
            neighbor_aware_block_upgrade_version: None,
            size,
            structure_world_origin: [0, 0, 0],
            structure: Contents {
                block_indices: BlockIndices {
                    primary: vec![-1; volume],
                    secondary: None,
                },
                ..Contents::default()
            },
            extra: nbtx::Compound::new(),
            layout: Layout::default(),
        }
    }

    /// The findings that loading this structure's file from a pack with `cx` would give.
    pub fn validate(&self, cx: &LoadContext) -> Diagnostics {
        match self.to_bytes() {
            Ok(bytes) => history::load(&bytes, cx).1,
            Err(error) => {
                let mut findings = Diagnostics::default();
                findings.push(
                    Diagnostic::of(builders::syntax(error.to_string())).phase(Phase::Validate),
                );
                findings
            }
        }
    }

    /// The index in each [`block_indices`](crate::BlockIndices) layer of the position `[x, y, z]`
    /// relative to the box's minimum corner. `None` outside the box.
    pub fn index(&self, position: [i32; 3]) -> Option<usize> {
        let [x, y, z] = position.map(usize::try_from);
        let [sx, sy, sz] = self.size.map(usize::try_from);
        let ([x, y, z], [sx, sy, sz]) =
            ([x.ok()?, y.ok()?, z.ok()?], [sx.ok()?, sy.ok()?, sz.ok()?]);
        if x >= sx || y >= sy || z >= sz {
            return None;
        }
        x.checked_mul(sy)?
            .checked_add(y)?
            .checked_mul(sz)?
            .checked_add(z)
    }
}
