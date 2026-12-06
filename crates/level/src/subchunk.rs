use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::io::{Cursor, Read, Write};
use std::iter::FusedIterator;
use std::ops::Index;

use byteorder::{ReadBytesExt, WriteBytesExt};
use facet::Facet;
use nbtx::LittleEndian;
use nohash_hasher::BuildNoHashHasher;
use rustc_hash::FxHasher;

use crate::bits::{BitArray, BitArrayIter, IndicesType};
use crate::error::{Error, Result};
use crate::greedy::GreedyArray;
use crate::types::BlockPosition;
use crate::{Greedy, Lazy, UnpackingMethod};

/// Version of the subchunk.
///
/// Carries no explicit discriminants of its own -- [`Self::raw`] gives the on-disk byte --
/// because [`NonPaletted`](Self::NonPaletted) holds one, and a variant that carries data
/// forecloses `as u8` for every other variant in the same enum, not just itself.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum SubChunkVersion {
    /// The pre-palette layout: a raw `u8` block id per position plus a nibble of metadata,
    /// with no palette and no bit-packed index array at all. Every version byte other than
    /// 1, 8 and 9 uses this layout (0 and 2 through 7 are the ones this format is known to
    /// have used -- no fixture in the corpus carries any of them), and the byte itself
    /// carries no further meaning beyond distinguishing one on-disk stamp from another --
    /// decode is identical for all of them. Held here (rather than collapsed to a single
    /// unit variant) so a decoded subchunk's exact version byte survives a
    /// read-modify-write.
    NonPaletted(u8),
    /// Legacy sub chunks are from before the Aquatic update.
    /// These sub chunks only contain a single layer.
    Legacy,
    /// Limited sub chunks are from before the Caves and Cliffs update.
    Limited,
    /// Limitless are post Caves and Cliffs. The only difference between `Limitless` and `Limited` is the fact that limitless
    /// contains a sub chunk index.
    Limitless,
}

impl SubChunkVersion {
    /// The on-disk version byte for this variant.
    #[inline]
    pub const fn raw(self) -> u8 {
        match self {
            Self::NonPaletted(v) => v,
            Self::Legacy => 1,
            Self::Limited => 8,
            Self::Limitless => 9,
        }
    }
}

impl TryFrom<u8> for SubChunkVersion {
    type Error = Error;

    fn try_from(v: u8) -> Result<Self> {
        Ok(match v {
            0 | 2..=7 => Self::NonPaletted(v),
            1 => Self::Legacy,
            8 => Self::Limited,
            9 => Self::Limitless,
            _ => return Err(Error::Invalid("sub chunk version")),
        })
    }
}

/// Definition of block in the sub chunk block palette.
#[derive(Debug, Clone, PartialEq, Facet)]
#[cfg_attr(
    not(feature = "deny-unknown-fields"),
    facet(nbtx::allow_unknown_fields)
)]
pub struct BlockDef {
    /// Name of the block.
    pub name: String,
    /// Version of the block: one byte each of major, minor, patch and revision,
    /// most significant first, packed into the `Int` tag Bedrock stores.
    ///
    /// Held as the word rather than the four bytes because there is no hook for
    /// converting a single field on the way in and out, and this type is nested
    /// inside other decoded structs (`ItemStack::block`,
    /// `FlowerPot::plant_block`), so a conversion written here would not be
    /// reached at those sites. [`Self::version_parts`] and [`Self::pack_version`]
    /// give the split form.
    #[facet(default)]
    pub version: Option<i32>,
    /// Block-specific properties.
    ///
    /// Order-preserving (an [`indexmap::IndexMap`], not a [`HashMap`]): a
    /// real `states` compound routinely carries more than one key (up to six
    /// in the fixture corpus), and the game writes them in a fixed order
    /// per block, not alphabetically or by insertion into some other
    /// structure. `nbtx`'s struct/map codec both reads and writes a map
    /// field in the same order -- entries are appended to the map as they
    /// are read off the wire, and written back out in the map's iteration
    /// order -- so this alone reproduces `states`' on-disk key order with no
    /// extra bookkeeping. [`HashMap`]'s iteration order is unspecified and
    /// would scramble it.
    #[facet(default)]
    pub states: indexmap::IndexMap<String, nbtx::Value>,
}

impl BlockDef {
    /// The packed [`version`](Self::version) split into
    /// `[major, minor, patch, revision]`.
    #[inline]
    pub fn version_parts(&self) -> Option<[u8; 4]> {
        self.version.map(i32::to_be_bytes)
    }

    /// Packs `[major, minor, patch, revision]` into the word stored in
    /// [`version`](Self::version).
    #[inline]
    pub const fn pack_version(parts: [u8; 4]) -> i32 {
        i32::from_be_bytes(parts)
    }
}

/// A pre-flattening palette entry: `name` plus an opaque `val` short, and no `states`
/// compound at all. Its own private decode target -- distinct from [`BlockDef`] rather
/// than a variant of it, because [`BlockDef`]'s field set is a public type other code in
/// this crate (`ItemStack::block`, `FlowerPot::plant_block`) already relies on, and this
/// format has nothing in common with it beyond `name`.
///
/// Confirmed against every one of `v1_12`'s 6,246 real legacy entries (the corpus's one
/// pre-flattening fixture): the compound is always exactly these two fields, `name` before
/// `val`, uniformly -- no entry carries `version` or `states`, none reverse the field
/// order, and `val` is always in `[0, 15]` (a nibble range, consistent with a pre-
/// flattening block's data value). So unlike [`BlockDef`]'s `version`/`states` ordering,
/// there is nothing here for [`FieldOrder`] to track: a fixed struct field order already
/// matches every real record.
#[derive(Debug, Clone, Facet)]
#[cfg_attr(
    not(feature = "deny-unknown-fields"),
    facet(nbtx::allow_unknown_fields)
)]
struct LegacyBlockDef {
    name: String,
    val: i16,
}

/// One entry in a subchunk layer's palette: the modern, flattened form (`name` plus
/// optional `version` and `states`), the pre-flattening `{name, val}` form a legacy
/// world's NBT palette stores instead, or the pre-palette `(id, data)` pair a non-paletted
/// subchunk's raw arrays carry with no NBT at all.
///
/// A `Vec<PaletteEntry>` rather than folding the other forms' fields into [`BlockDef`] as
/// extra optional fields: `BlockDef` is a public type other decoded structs embed directly
/// (`ItemStack::block`, `FlowerPot::plant_block`), and those never carry a legacy `val` or
/// a numeric id -- they are always modern flattened states. Adding fields there would widen
/// every one of those call sites for cases that cannot occur in them. Keeping the three
/// forms as variants of one palette-entry type instead means a layer's palette is one
/// first-class list covering every era, with no second or third parallel palette bolted on
/// beside it -- [`Numeric`](Self::Numeric) extends that same split rather than reopening
/// the question `Legacy` already settled: on-disk shape differs by era, and a palette entry
/// models whichever shape it was actually read as.
///
/// `val` and `(id, data)` are carried opaquely -- not interpreted as a block/data-value
/// pair or resolved against any table. Deciding what either one actually means is the
/// upgrade provider's job (content upgrade, whose numeric lookup is keyed on exactly the `(id,
/// data)` pair [`Numeric`](Self::Numeric) preserves), not this type's.
#[derive(Debug, Clone, PartialEq)]
pub enum PaletteEntry {
    /// The modern, flattened form.
    Modern(BlockDef),
    /// The pre-flattening form: a block name plus its opaque data value.
    Legacy {
        /// Name of the block.
        name: String,
        /// The on-disk data value. Opaque -- see this type's doc comment.
        val: i16,
    },
    /// The pre-palette form a non-paletted subchunk's raw id+nibble arrays carry: a numeric
    /// block id with no name at all, plus its opaque metadata nibble. Never has a name --
    /// unlike [`Legacy`](Self::Legacy), which still names the block by string, this era
    /// predates string block identifiers being written to a subchunk at all.
    Numeric {
        /// The on-disk block id.
        id: u8,
        /// The on-disk metadata nibble (0..=15). Opaque -- see this type's doc comment.
        data: u8,
    },
}

impl PaletteEntry {
    /// This entry's block name, or `None` for a [`Numeric`](Self::Numeric) entry, which has
    /// none -- see this type's doc comment.
    pub fn name(&self) -> Option<&str> {
        match self {
            Self::Modern(block) => Some(&block.name),
            Self::Legacy { name, .. } => Some(name),
            Self::Numeric { .. } => None,
        }
    }

    /// Borrows the modern form, or `None` if this is a legacy or numeric entry.
    pub fn as_block(&self) -> Option<&BlockDef> {
        match self {
            Self::Modern(block) => Some(block),
            Self::Legacy { .. } | Self::Numeric { .. } => None,
        }
    }

    /// The legacy data value, or `None` if this is not a [`Legacy`](Self::Legacy) entry.
    ///
    /// See this type's doc comment: opaque, not interpreted here.
    pub fn legacy_val(&self) -> Option<i16> {
        match self {
            Self::Legacy { val, .. } => Some(*val),
            Self::Modern(_) | Self::Numeric { .. } => None,
        }
    }

    /// The `(id, data)` pair, or `None` if this is not a [`Numeric`](Self::Numeric) entry.
    ///
    /// See this type's doc comment: opaque, not interpreted here.
    pub fn numeric(&self) -> Option<(u8, u8)> {
        match self {
            Self::Numeric { id, data } => Some((*id, *data)),
            Self::Modern(_) | Self::Legacy { .. } => None,
        }
    }
}

impl Hash for BlockDef {
    /// Hashes this block.
    ///
    /// `states` is order-preserving (see its doc comment) precisely so a decoded entry
    /// re-encodes with the key order it was read in, but two maps holding the same entries
    /// in different orders must still be the same block for every purpose *other than*
    /// re-encoding -- palette deduplication (`Layer::set`) has to recognize them as one
    /// entry regardless of which order either was built in. Hashing in iteration order
    /// would make this value's hash depend on that order, breaking the rule that equal
    /// values hash equally. Each entry is hashed on its own with a fresh hasher and the
    /// resulting values combined with a commutative fold (wrapping add), so the result
    /// depends only on the entry set, never on the order iteration happens to visit it in,
    /// without collecting the map into an intermediate `Vec` to sort first.
    ///
    /// Each entry's hash is mixed before the add. `FxHasher` is close to linear in what it
    /// is fed, so unmixed sums cancel out: `north: 1, west: 0` and `north: 0, west: 1`
    /// summed to the same value, and real glass pane, wall and stairs palettes hold such
    /// pairs.
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write(self.name.as_bytes());

        let combined = self.states.iter().fold(0u64, |acc, (k, v)| {
            let mut entry_hasher = FxHasher::default();
            k.hash(&mut entry_hasher);
            v.hash(&mut entry_hasher);
            acc.wrapping_add(mix(entry_hasher.finish()))
        });
        state.write_u64(combined);
    }
}

/// The 64-bit finalizer of `MurmurHash3`: every input bit affects every output bit.
const fn mix(mut h: u64) -> u64 {
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    h ^ (h >> 33)
}

impl Hash for PaletteEntry {
    /// Delegates to [`BlockDef`]'s `Hash` for the modern form. For the legacy form, hashes
    /// `name` together with `val`: `val` is a legacy entry's content identity, the legacy
    /// analogue of `states` (`minecraft:wool` at different `val`s is a different colour, the
    /// same way two `states` compounds with different entries are different blocks) -- unlike
    /// `BlockDef`'s own `Hash`, which excludes `version` because `version` is a provenance
    /// stamp, not part of what block a `BlockDef` names. For the numeric form, hashes `id`
    /// together with `data` -- the same reasoning as `Legacy`, one level further back: `id`
    /// alone is not the block's whole content identity, `data` is part of it too.
    fn hash<H: Hasher>(&self, state: &mut H) {
        match self {
            Self::Modern(block) => block.hash(state),
            Self::Legacy { name, val } => {
                state.write(name.as_bytes());
                state.write_i16(*val);
            }
            Self::Numeric { id, data } => {
                state.write_u8(*id);
                state.write_u8(*data);
            }
        }
    }
}

/// The order a palette entry's `version` and `states` keys were written in
/// the on-disk NBT compound, as a top-level sibling of `name`.
///
/// `#[derive(Facet)]`-driven struct decode/encode both use the struct's fixed
/// field declaration order (`name, version, states`), because `nbtx` has no
/// mechanism to remember or replay the order a struct's keys arrived in --
/// unlike a map field (see [`BlockDef::states`]), a struct's shape fixes its
/// field order at compile time. The game does not follow one order
/// consistently: a corpus scan of every `0x2f` record across all fourteen
/// imported fixtures plus the 1.26 seed world (585,804 modern
/// name/version/states entries) found eleven of the fourteen fixtures write
/// every record `name, states, version`; `v1_18_30`, `v1_19_30` and
/// `v1_20_81` write both orders, freely mixed between different palette
/// records within the same world. So no single struct field order matches
/// every record, and reordering `BlockDef`'s fields would only have fixed
/// the eleven uniform fixtures. `name` leads in every real record observed,
/// and among the 43,733 real records carrying more than one modern entry,
/// every entry in a given record agreed on the order of the other two --
/// order is a per-record property, never mixed within one record's own
/// palette. Recording this one bit per entry is what makes a byte-identical
/// re-encode possible.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum FieldOrder {
    /// `name, states, version` -- the order the majority of real records use
    /// (480,372 of 585,804 modern entries surveyed), and what a freshly
    /// built entry not read from disk is written as.
    #[default]
    StatesThenVersion,
    /// `name, version, states` -- `BlockDef`'s own struct field order.
    VersionThenStates,
}

impl FieldOrder {
    /// Reads the order of a decoded entry's `version` and `states` keys from
    /// its dynamic form, before it is converted into a [`BlockDef`] (which
    /// does not retain it on its own).
    fn of(value: &nbtx::Value) -> Self {
        let nbtx::Value::Compound(compound) = value else {
            return Self::default();
        };
        // `name` leads every real record's compound (corpus-checked, see this type's doc
        // comment); this only tracks `version`/`states`' relative order on that assumption,
        // so a violation here would silently mispredict the order rather than error --
        // surfaced in a debug build rather than left invisible.
        debug_assert!(
            matches!(compound.get_index_of(b"name".as_slice()), None | Some(0)),
            "a palette entry's `name` key is not first in the compound"
        );
        let version_pos = compound.get_index_of(b"version".as_slice());
        let states_pos = compound.get_index_of(b"states".as_slice());
        match (version_pos, states_pos) {
            (Some(v), Some(s)) if v < s => Self::VersionThenStates,
            _ => Self::default(),
        }
    }
}

/// Whether a decoded palette entry compound is the pre-flattening `{name, val}` form
/// rather than the modern `name`/`version`/`states` one.
///
/// `val` present and `states` absent is what distinguishes the two: every real legacy
/// entry carries `val` and never `states` (and vice versa for modern entries -- see
/// [`LegacyBlockDef`]'s doc comment), so checking both rather than just one guards against
/// a hypothetical record that carries `val` alongside a full modern shape, which would
/// otherwise be misrouted into the legacy decode path and lose `states`/`version`.
fn is_legacy_entry(value: &nbtx::Value) -> bool {
    let nbtx::Value::Compound(compound) = value else {
        return false;
    };
    compound.contains_key(b"val".as_slice()) && !compound.contains_key(b"states".as_slice())
}

/// Decodes one palette entry, keeping the order a modern entry's `version`/`states` keys
/// were written in (see [`FieldOrder`]). A legacy `{name, val}` entry has no such order to
/// keep (see [`LegacyBlockDef`]'s doc comment), so the returned [`FieldOrder`] is
/// meaningless for it -- [`write_palette_entry`] never consults it in that case.
///
/// Goes through [`nbtx::Value`] rather than decoding straight into
/// [`BlockDef`]: a `Value::Compound` is order-preserving (an `IndexMap`
/// under the hood), so the key order survives long enough to inspect, and
/// [`nbtx::from_value`] then does the same name-matching, default-filling,
/// unknown-field handling the direct byte decode would have -- reused rather
/// than duplicated.
fn read_palette_entry<R: Read>(reader: &mut R) -> Result<(PaletteEntry, FieldOrder)> {
    // No fallback or `lenient_width` here: every modern palette entry across the whole
    // real test world (every layer of every subchunk) has `version` written as an `Int`,
    // so there is nothing to reconcile, and this runs once per entry.
    let value: nbtx::Value = nbtx::from_le_bytes(reader)?;
    if is_legacy_entry(&value) {
        let legacy: LegacyBlockDef = nbtx::from_value(value)?;
        return Ok((
            PaletteEntry::Legacy {
                name: legacy.name,
                val: legacy.val,
            },
            FieldOrder::default(),
        ));
    }
    let order = FieldOrder::of(&value);
    let entry = nbtx::from_value(value)?;
    Ok((PaletteEntry::Modern(entry), order))
}

/// Encodes one palette entry in the given field order (a modern entry's `version`/`states`
/// order -- ignored for a legacy entry, which has a fixed two-field shape).
///
/// For the modern form, [`nbtx::to_value`] converts `entry` to a `Value::Compound` in
/// `BlockDef`'s struct order (`name, version, states` -- `version` omitted if `None`).
/// That is already [`FieldOrder::VersionThenStates`]; for the other order,
/// moving `version` to the end of the compound (a no-op if it was already
/// absent) leaves `states` before it, matching what [`FieldOrder::of`]
/// detects on the way back in.
fn write_palette_entry<W: Write>(
    writer: &mut W,
    entry: &PaletteEntry,
    order: FieldOrder,
) -> Result<()> {
    match entry {
        PaletteEntry::Modern(block) => {
            let value = nbtx::to_value(block)?;
            let nbtx::Value::Compound(mut compound) = value else {
                unreachable!("a struct always converts to a compound")
            };
            if order == FieldOrder::StatesThenVersion
                && let Some(version) = compound.shift_remove(b"version".as_slice())
            {
                compound.insert("version".into(), version);
            }
            nbtx::to_le_bytes_in(writer, &nbtx::Value::Compound(compound))?;
        }
        PaletteEntry::Legacy { name, val } => {
            // Built directly as a `Value::Compound` rather than through `LegacyBlockDef` and
            // `nbtx::to_value` (as the modern arm above does): `LegacyBlockDef::name` is an
            // owned `String`, so populating one from this `&str` borrow to hand it to
            // `to_value` would clone `name` once into the temporary struct and then again
            // when the Facet serializer turns that into a `Value::String`. Writing the
            // compound by hand still copies `name`'s bytes exactly once, into the `Value`
            // tree, the same single allocation the modern arm's `to_value(block)` pays
            // internally for its own `String` fields.
            let value = nbtx::Value::Compound(nbtx::Compound::from_iter([
                ("name".into(), nbtx::Value::String(name.as_str().into())),
                ("val".into(), nbtx::Value::Short(*val)),
            ]));
            nbtx::to_le_bytes_in(writer, &value)?;
        }
        PaletteEntry::Numeric { .. } => unreachable!(
            "a numeric palette entry never reaches the NBT-based palette writer -- the only \
             way to obtain one is decoding a non-paletted subchunk, and that always writes \
             back through the raw column encoder instead"
        ),
    }
    Ok(())
}

/// Iterates over all palette entries in a layer, one per block position. Each yielded entry
/// resolves to the palette, so it may be a legacy `{name, val}` entry ([`PaletteEntry::Legacy`])
/// or a numeric `(id, data)` entry ([`PaletteEntry::Numeric`]) rather than a resolved modern
/// block -- see [`PaletteEntry`].
pub struct LayerIter<'l> {
    /// An iterator over the indices
    array_iter: BitArrayIter<'l>,
    /// The palette.
    palette: &'l [PaletteEntry],
}

impl<'l> Iterator for LayerIter<'l> {
    type Item = &'l PaletteEntry;

    fn next(&mut self) -> Option<&'l PaletteEntry> {
        let index = self.array_iter.next()?;
        Some(&self.palette[index as usize])
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.len();
        (len, Some(len))
    }
}

impl FusedIterator for LayerIter<'_> {}

impl ExactSizeIterator for LayerIter<'_> {
    fn len(&self) -> usize {
        self.array_iter.len()
    }
}

impl<'l> From<&'l Layer> for LayerIter<'l> {
    fn from(layer: &'l Layer) -> LayerIter<'l> {
        let array_iter = layer.array.iter();

        LayerIter {
            palette: &layer.palette,
            array_iter,
        }
    }
}

/// A layer in a sub chunk.
///
/// Unlike [`LazyLayer`] this layer immediately unpacks the entire chunk allowing for much faster iteration at
/// a much higher memory cost.
///
/// Sub chunks can have multiple layers.
/// The first layer contains plain old block data,
/// while the second layer (if it exists) generally contains water logging data.
///
/// The layer is prefixed with a byte indicating the size in bits of the block indices.
/// This is followed by `4096 / (32 / bits)` 32-bit integers containing the actual indices.
/// In case the size is 3, 5 or 6, there is one more integer appended to the end to fit all data.
///
/// Immediately following the indices, the palette starts.
/// This is prefixed with a 32-bit little endian integer specifying the size of the palette.
/// The rest of the palette then consists of `n` concatenated NBT compounds.
///
/// A bit size of 0 is a distinct, more compact layout: every index is implicitly 0, there is
/// no index array and no palette-length word, and exactly one NBT compound -- the sole
/// palette entry -- follows the header byte directly.
#[doc(alias = "storage record")]
#[derive(Debug, Clone)]
pub struct Layer {
    /// List of indices into the palette.
    ///
    /// Coordinates can be converted to an offset into the array using [`to_offset`].
    array: BitArray,
    /// List of all different block types in this sub chunk layer -- every era a real
    /// palette can hold, see [`PaletteEntry`].
    palette: Vec<PaletteEntry>,
    /// Used to check which blocks are already in the palette. Block definitions are hashed manually and compared with their hash in this set.
    /// This is because `PaletteEntry` does not implement `Eq` and we also prevent cloning the entire block definition on each insertion.
    ///
    /// This is a fast-path cache, not a source of truth: it can hold at most one palette
    /// index per 64-bit hash, so two distinct entries that collide cannot both live in it.
    /// [`Self::set`], [`Self::palette_index`] and [`Self::contains`] handle that by
    /// verifying equality on every hash hit and falling back to a linear scan of `palette`
    /// on mismatch -- see `set`'s doc comment. Real worlds do hold colliding entries: before
    /// [`BlockDef`]'s hash mixed each state, glass panes connected on different sides
    /// summed to the same value.
    hashes: HashMap<u64, u16, BuildNoHashHasher<u64>>,
    /// The field order each *modern* `palette` entry re-encodes with, kept in lock step
    /// with `palette` by index -- both are only ever pushed to, together, in `set` and
    /// `from_disk`, never independently. See [`FieldOrder`]. Meaningless (and never read)
    /// at an index whose `palette` entry is [`PaletteEntry::Legacy`] or
    /// [`PaletteEntry::Numeric`] -- neither has a `version`/`states` compound to order,
    /// nothing for this to track.
    entry_order: Vec<FieldOrder>,
}

impl PartialEq for Layer {
    /// Compares `array` and `palette` only. `hashes` is a cache fully determined by
    /// `palette` (same hash function, so it never disagrees with a `palette` comparison
    /// on its own), and `entry_order` is on-disk serialization metadata, not part of a
    /// block's identity -- two layers holding the same blocks are equal regardless of
    /// which order either happened to read or write them in.
    fn eq(&self, other: &Self) -> bool {
        self.array == other.array && self.palette == other.palette
    }
}

impl Layer {
    const HASH_SEED: usize = 0;

    /// Whether this layer uses the lazy unpacking strategy.
    #[inline]
    pub fn is_lazy(&self) -> bool {
        self.array.is_lazy()
    }

    /// Retrieves the palette entry at `position`. The entry may be a legacy `{name, val}`
    /// entry ([`PaletteEntry::Legacy`]) or a numeric `(id, data)` entry
    /// ([`PaletteEntry::Numeric`]) rather than a resolved modern block, if this layer was
    /// decoded from a pre-flattening or pre-palette world -- see [`PaletteEntry`].
    pub fn get<K: Into<BlockPosition>>(&self, position: K) -> Option<&PaletteEntry> {
        let pos = position.into();
        let offset = to_offset(pos);
        let index = self.array.get(offset)?;
        Some(&self.palette[index as usize])
    }

    /// Sets the block at `position` to `block`.
    ///
    /// Always inserts (or reuses) a modern palette entry -- there is no public way to
    /// construct a [`PaletteEntry::Legacy`], since that form only ever arrives by decoding
    /// an old world (see [`PaletteEntry`]'s doc comment).
    ///
    /// Deduplication is hash-first, equality-verified: `hashes` maps a 64-bit digest to one
    /// palette index, which cannot represent two distinct entries sharing a hash. A hash hit
    /// is therefore checked against the actual entry before being trusted; on a mismatch this
    /// falls back to a linear scan of `palette` for a true match, and only pushes a new entry
    /// if that scan also comes up empty. A freshly pushed entry from the fallback path is
    /// deliberately *not* written into `hashes` -- the hash is already claimed by the other
    /// entry, and overwriting it would make a later lookup for that other entry resolve to
    /// this one instead. `hashes` stays a fast path only; this method's correctness never
    /// depends on it holding every entry, only on it never claiming the wrong one.
    ///
    /// The verify-on-hit comparison is not a new complexity class on the common
    /// (no-collision) path: `PartialEq` on `BlockDef` walks the same `name`/`version`/
    /// `states` fields the hash was just computed over, so confirming a hit costs about as
    /// much as the hash itself did -- proportional to one block's size, not the palette's.
    /// Only a genuine collision (or a distinct block that happens to share the digest) pays
    /// for the linear scan below.
    pub fn set<K: Into<BlockPosition>>(&mut self, position: K, block: BlockDef) {
        let hash = Self::hash_def(&block);

        #[expect(
            clippy::cast_possible_truncation,
            reason = "palette indices are stored as u16, so a layer's palette never exceeds u16 range"
        )]
        let palette_index = if let Some(&candidate) = self.hashes.get(&hash) {
            if self.palette[candidate as usize].as_block() == Some(&block) {
                candidate
            } else if let Some(found) = self
                .palette
                .iter()
                .position(|entry| entry.as_block() == Some(&block))
            {
                // A different, earlier entry (pushed before the collision, or itself a
                // prior fallback push) is the true match.
                found as u16
            } else {
                // Genuinely new, but its hash collides with `candidate`'s. Push it without
                // touching `hashes` -- see this method's doc comment.
                self.palette.push(PaletteEntry::Modern(block));
                self.entry_order.push(FieldOrder::default());
                self.palette.len() as u16 - 1
            }
        } else {
            // Block does not exist in palette, push it. A newly built entry was not read
            // off disk, so it gets the default (and dominant) field order.
            self.palette.push(PaletteEntry::Modern(block));
            self.entry_order.push(FieldOrder::default());
            let index = self.palette.len() as u16 - 1;
            self.hashes.insert(hash, index);
            index
        };

        let index = to_offset(position.into());
        self.array.set(index, palette_index);
    }

    /// Computes the hash of a modern block, for looking it up against this layer's
    /// palette (which may also hold legacy entries -- [`Self::hash_entry`] covers both).
    pub(crate) fn hash_def(block: &BlockDef) -> u64 {
        let mut state = FxHasher::with_seed(Self::HASH_SEED);
        block.hash(&mut state);
        state.finish()
    }

    /// Computes the hash of a palette entry, modern or legacy, the way [`Self::from_disk`]
    /// populates `hashes` for both -- see [`PaletteEntry`]'s `Hash` impl for what each form
    /// hashes over.
    fn hash_entry(entry: &PaletteEntry) -> u64 {
        let mut state = FxHasher::with_seed(Self::HASH_SEED);
        entry.hash(&mut state);
        state.finish()
    }

    /// Determines the index in the palette of the (modern) block.
    ///
    /// Checks a `hashes` hit like [`Self::set`] does, and searches the palette when the
    /// entry it points at is a different block: collisions are rare, not impossible.
    pub fn palette_index(&self, block: &BlockDef) -> Option<u16> {
        let hash = Self::hash_def(block);
        let candidate = *self.hashes.get(&hash)?;
        if self.palette[candidate as usize].as_block() == Some(block) {
            return Some(candidate);
        }
        #[expect(
            clippy::cast_possible_truncation,
            reason = "palette indices are stored as u16, so a layer's palette never exceeds u16 range"
        )]
        self.palette
            .iter()
            .position(|entry| entry.as_block() == Some(block))
            .map(|found| found as u16)
    }

    /// Whether the palette contains the given (modern) block.
    pub fn contains(&self, block: &BlockDef) -> bool {
        self.palette_index(block).is_some()
    }

    /// Builds a layer from its palette and one palette index per block, indexed by
    /// [`to_offset`] (`x << 8 | z << 4 | y`). Every modern entry is written as `name,
    /// states, version`, the order most worlds use; a layer taken apart with
    /// [`into_parts`](Self::into_parts) and built again keeps its blocks, not necessarily
    /// its bytes.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Invalid`] if the palette is empty, holds more than 4096 entries or a
    /// [`PaletteEntry::Numeric`] entry (which only a non-paletted subchunk stores), or an
    /// index points past its end.
    pub fn from_parts(palette: Vec<PaletteEntry>, indices: Box<[u16; 4096]>) -> Result<Self> {
        if palette.is_empty() || palette.len() > 4096 {
            return Err(Error::Invalid("layer palette size"));
        }
        if palette
            .iter()
            .any(|entry| matches!(entry, PaletteEntry::Numeric { .. }))
        {
            return Err(Error::Invalid("numeric entry in a paletted layer"));
        }
        if indices.iter().any(|&i| usize::from(i) >= palette.len()) {
            return Err(Error::Invalid("layer index past the end of its palette"));
        }
        let mut hashes =
            HashMap::with_capacity_and_hasher(palette.len(), BuildNoHashHasher::default());
        for (entry, index) in palette.iter().zip(0u16..) {
            hashes.entry(Self::hash_entry(entry)).or_insert(index);
        }
        Ok(Self {
            array: BitArray::Greedy(GreedyArray::from(indices)),
            entry_order: vec![FieldOrder::default(); palette.len()],
            hashes,
            palette,
        })
    }

    /// Takes this layer apart into its palette and indices.
    pub fn into_parts(self) -> (Vec<PaletteEntry>, BitArray) {
        (self.palette, self.array)
    }

    /// Returns the palette used for this chunk
    #[inline]
    pub fn palette(&self) -> &[PaletteEntry] {
        &self.palette
    }

    /// A placeholder momentarily written into a palette slot while its real content is
    /// taken by value in [`Self::update_palette_entry`] -- the cheapest [`PaletteEntry`]
    /// variant this type has (two `u8`s, no heap allocation at all), never actually
    /// observed by any caller, since every taker overwrites the slot again before
    /// returning control.
    const TAKEN_PLACEHOLDER: PaletteEntry = PaletteEntry::Numeric { id: 0, data: 0 };

    /// Takes the palette entry at `index` by value -- no clone, regardless of which of
    /// the three [`PaletteEntry`] forms it is -- hands it to `f`, and writes the result
    /// back into the same slot, leaving the bit-packed index array untouched: every
    /// position that pointed at `index` still does, only what that slot *means* can
    /// change. This is the mutation the level layer's content-upgrade pass
    /// (`Chunk::upgrade_content`) needs: bringing a `Legacy`/`Numeric` entry to its
    /// modern form, or advancing a `Modern` entry to a newer schema version, changes what
    /// a slot means without changing which positions share it, unlike [`Self::set`],
    /// which always resolves (or creates) a slot for one *position*.
    ///
    /// `f` returns `(Result<BlockDef, PaletteEntry>, R)`. `Err(original)` means
    /// "unchanged": `f` hands back the exact value it was given (no clone needed to do
    /// so -- it already owns it), the slot is restored to that value verbatim, and the
    /// `hashes` dedup cache is left completely untouched, since nothing about the slot's
    /// content moved. This is what makes a provider that declines most of a palette
    /// (`NoEntry`) cost no allocation: nothing here ever clones a `Legacy`/`Modern`
    /// entry's `String` or a `Modern` entry's `states` map merely to ask a provider about
    /// it. `Ok(block)` replaces the slot with `PaletteEntry::Modern(block)` -- the only
    /// shape any caller of this method ever *writes* a palette entry as, mirroring
    /// [`Self::set`]'s own "always modern" contract -- and repairs `hashes` the same way
    /// [`Self::set`]'s fallback path does: a mapping that pointed at `index` under the
    /// old content's hash is dropped, and the new content's hash is claimed for `index`
    /// unless a different index already claims it, rather than stealing another entry's
    /// claim. Also resets `index`'s recorded on-disk field order to the default in that
    /// case: a replaced entry's content no longer matches what was actually read off
    /// disk, so there is nothing for the old order to be faithful to.
    ///
    /// Replacing a slot with content equal to another slot's is accepted, not merged: the
    /// two indices end up as genuine duplicate palette entries, one of them unreachable
    /// through `hashes` (which keeps pointing at whichever index claimed that hash
    /// first). This is safe -- the bit-packed indices are never touched here, so nothing
    /// desyncs -- merely redundant, and correcting it would mean rewriting every index
    /// that pointed at the entry being merged away, which is out of scope for a method
    /// whose whole contract is that indices never move.
    ///
    /// # Panics
    ///
    /// Panics if `index` is out of bounds for this layer's palette.
    ///
    /// If `f` itself unwinds, the slot is left holding the placeholder it was taken
    /// against (`Numeric { id: 0, data: 0 }`), since the write-back only runs once `f`
    /// returns. A caller that catches that unwind and keeps using the layer would see a
    /// synthetic entry there, indistinguishable from a real one -- so do not catch it;
    /// the layer is not meaningful after a panic inside `f`.
    pub fn update_palette_entry<R>(
        &mut self,
        index: u16,
        f: impl FnOnce(PaletteEntry) -> (std::result::Result<BlockDef, PaletteEntry>, R),
    ) -> R {
        let old_hash = Self::hash_entry(&self.palette[index as usize]);
        let taken = std::mem::replace(&mut self.palette[index as usize], Self::TAKEN_PLACEHOLDER);

        let (outcome, result) = f(taken);

        match outcome {
            Ok(block) => {
                if self.hashes.get(&old_hash) == Some(&index) {
                    self.hashes.remove(&old_hash);
                }
                let new_hash = Self::hash_def(&block);
                self.hashes.entry(new_hash).or_insert(index);

                self.palette[index as usize] = PaletteEntry::Modern(block);
                if let Some(order) = self.entry_order.get_mut(index as usize) {
                    *order = FieldOrder::default();
                }
            }
            Err(original) => {
                self.palette[index as usize] = original;
            }
        }

        result
    }

    /// Returns the indices
    #[inline]
    pub fn indices(&self) -> &BitArray {
        &self.array
    }

    /// Deserializes a single layer from the given buffer.
    fn from_disk<M: UnpackingMethod, R>(reader: &mut Cursor<R>) -> Result<Self>
    where
        Cursor<R>: Read,
    {
        let array = match BitArray::from_disk::<M, _>(reader)? {
            IndicesType::Empty => BitArray::Empty,
            IndicesType::Inherit => {
                return Err(Error::Invalid(
                    "block layer bit-array header is 0x7f (inherit), which block/liquid layers do not support",
                ));
            }
            IndicesType::Data(array) => array,
        };

        // A zero bits-per-index layer (`BitArray::Empty`) has no palette-length word: the
        // single palette entry it implies follows the header directly.
        let (palette, entry_order): (Vec<PaletteEntry>, Vec<FieldOrder>) =
            if let BitArray::Empty = array {
                let (entry, order) = read_palette_entry(reader)?;
                (vec![entry], vec![order])
            } else {
                let len = reader.read_u32::<LittleEndian>()? as usize;
                // The length comes from the input; reserve no more than a layer can use.
                let mut palette = Vec::with_capacity(len.min(MAX_PALETTE_RESERVE));
                let mut entry_order = Vec::with_capacity(len.min(MAX_PALETTE_RESERVE));

                for _ in 0..len {
                    let (entry, order) = read_palette_entry(reader)?;
                    palette.push(entry);
                    entry_order.push(order);
                }

                (palette, entry_order)
            };

        let mut hashes =
            HashMap::with_capacity_and_hasher(palette.len(), BuildNoHashHasher::default());
        #[expect(
            clippy::cast_possible_truncation,
            reason = "palette indices are stored as u16, so a layer's palette never exceeds u16 range"
        )]
        hashes.extend(palette.iter().enumerate().map(|(i, entry)| {
            let hash = Self::hash_entry(entry);
            (hash, i as u16)
        }));

        Ok(Self {
            array,
            palette,
            hashes,
            entry_order,
        })
    }

    /// Serializes a single layer into the given buffer.
    fn to_disk<W>(&self, writer: &mut Cursor<W>) -> Result<()>
    where
        Cursor<W>: Write,
    {
        let plen = self.palette.len();

        self.array.to_disk(writer, plen)?;

        // A zero bits-per-index layer writes its single palette entry directly after the
        // header, with no palette-length word -- see `BitArray::Empty`.
        if let BitArray::Empty = self.array {
            write_palette_entry(writer, &self.palette[0], self.entry_order[0])?;
            return Ok(());
        }

        #[expect(
            clippy::cast_possible_truncation,
            reason = "palette indices are stored as u16, so a layer's palette never exceeds u16 range"
        )]
        let plen = plen as u32;
        writer.write_u32::<LittleEndian>(plen)?;
        for (entry, &order) in self.palette.iter().zip(&self.entry_order) {
            write_palette_entry(writer, entry, order)?;
        }

        Ok(())
    }

    /// Creates an iterator over the palette entries in this layer, one per block position,
    /// resolved through the palette -- see [`LayerIter`] for what a yielded entry can be.
    ///
    /// This iterates over every indices
    pub fn iter(&self) -> LayerIter<'_> {
        LayerIter::from(self)
    }

    /// Whether this subchunk layer is empty.
    pub fn is_empty(&self) -> bool {
        self.palette.is_empty()
    }
}

impl<'a> IntoIterator for &'a Layer {
    type Item = &'a PaletteEntry;
    type IntoIter = LayerIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        LayerIter::from(self)
    }
}

impl<I> Index<I> for Layer
where
    I: Into<BlockPosition>,
{
    type Output = PaletteEntry;

    /// Indexes into this layer's resolved palette entries -- the entry returned may be a
    /// legacy `{name, val}` entry ([`PaletteEntry::Legacy`]) or a numeric `(id, data)` entry
    /// ([`PaletteEntry::Numeric`]) rather than a resolved modern block, if this layer was
    /// decoded from a pre-flattening or pre-palette world -- see [`PaletteEntry`].
    ///
    /// # Panics
    ///
    /// This function panics if the given position is out of range.
    /// In other words, it requires that `x <= 16`, `y <= 16` and `z <= 16`.
    fn index(&self, position: I) -> &PaletteEntry {
        let position = position.into();
        let offset = to_offset(position);
        let index = self.array.get(offset).expect("layer index out of bounds");

        &self.palette[index as usize]
    }
}

/// The most palette entries a layer or biome reader reserves room for up front: a 16x16x16
/// storage cannot use more distinct values. A longer palette still reads, it just grows as it
/// goes.
pub(crate) const MAX_PALETTE_RESERVE: usize = 16 * 16 * 16;

/// Converts coordinates to offsets into the block palette indices.
///
/// These coordinates should be in the range [0, 16) for each component.
#[inline]
pub const fn to_offset(position: BlockPosition) -> usize {
    16 * 16 * position.0 as usize + 16 * position.2 as usize + position.1 as usize
}

/// Converts an offset back to coordinates.
///
/// This offset should be in the range [0, 4096).
#[inline]
pub const fn from_offset(offset: usize) -> BlockPosition {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "each coordinate is masked to its low nibble"
    )]
    let (x, y, z) = (
        (offset >> 8) as u8 & 0xf,
        offset as u8 & 0xf,
        (offset >> 4) as u8 & 0xf,
    );

    BlockPosition(x, y, z)
}

/// Builds one non-paletted [`Layer`] incrementally: dedups `(id, data)` pairs into a
/// palette the same way [`Layer::set`] dedups `BlockDef`s, but keyed on the raw pair rather
/// than a hashed [`BlockDef`].
struct NonPalettedLayerBuilder {
    array: GreedyArray,
    palette: Vec<PaletteEntry>,
    entry_order: Vec<FieldOrder>,
    hashes: HashMap<u64, u16, BuildNoHashHasher<u64>>,
}

impl NonPalettedLayerBuilder {
    fn new() -> Self {
        Self {
            array: GreedyArray::from(Box::new([0u16; 4096])),
            palette: Vec::new(),
            entry_order: Vec::new(),
            hashes: HashMap::with_hasher(BuildNoHashHasher::default()),
        }
    }

    /// Records `(id, data)` at `offset` (a [`to_offset`] index), reusing an existing
    /// palette entry for the pair if one has already been seen in this layer.
    fn set(&mut self, offset: usize, id: u8, data: u8) {
        let entry = PaletteEntry::Numeric { id, data };
        let hash = Layer::hash_entry(&entry);
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a 4096-block layer holds at most 4096 distinct id/data pairs"
        )]
        let index = *self.hashes.entry(hash).or_insert_with(|| {
            self.palette.push(entry);
            self.entry_order.push(FieldOrder::default());
            self.palette.len() as u16 - 1
        });
        self.array.set(offset, index);
    }

    fn finish(self) -> Layer {
        Layer {
            array: BitArray::Greedy(self.array),
            palette: self.palette,
            hashes: self.hashes,
            entry_order: self.entry_order,
        }
    }
}

/// Decodes a 16x16xheight raw id+nibble column (`height` a positive multiple of 16) into
/// one non-paletted [`Layer`] per 16-block vertical slice, bottom slice first.
///
/// This is the layout shared by every non-paletted subchunk version byte (0 and 2 through
/// 7, `height == 16`) and by the established portion of `0x30` `LegacyTerrain` (`height ==
/// 128`, giving the eight vertical slices a whole pre-subchunk column is split into):
/// `16*16*height` raw block ids, X-major then Z then Y (Y fastest), followed by
/// `16*16*height/2` metadata nibbles in the same order, even index in the low nibble and
/// odd in the high nibble. A single decoder is correct for both heights because the
/// on-disk column order and [`to_offset`]'s own X/Z/Y convention for a slice agree on every
/// axis except how far Y counts before wrapping into the next slice -- routing each
/// position by `y / 16` into a slice and reusing `to_offset` for its local Y is the whole
/// difference between the two callers.
pub(crate) fn decode_nonpaletted_column<R: Read>(
    reader: &mut R,
    height: usize,
) -> Result<Vec<Layer>> {
    let block_count = 16 * 16 * height;
    let mut ids = vec![0u8; block_count];
    reader.read_exact(&mut ids)?;
    let mut nibbles = vec![0u8; block_count / 2];
    reader.read_exact(&mut nibbles)?;

    let mut builders: Vec<NonPalettedLayerBuilder> = (0..height / 16)
        .map(|_| NonPalettedLayerBuilder::new())
        .collect();

    for (raw_index, &id) in ids.iter().enumerate() {
        let data = if raw_index % 2 == 0 {
            nibbles[raw_index / 2] & 0x0f
        } else {
            nibbles[raw_index / 2] >> 4
        };

        // The column is X-major, then Z, then Y fastest: `raw_index` unravels the same way
        // in reverse, Y first (fastest-varying), then Z, then X.
        let y = raw_index % height;
        let xz = raw_index / height;
        #[expect(
            clippy::cast_possible_truncation,
            reason = "`xz` is below 256, so every coordinate is below 16"
        )]
        let (x, local_y, z) = ((xz / 16) as u8, (y % 16) as u8, (xz % 16) as u8);

        let cy = y / 16;
        let local_offset = to_offset(BlockPosition(x, local_y, z));
        builders[cy].set(local_offset, id, data);
    }

    Ok(builders
        .into_iter()
        .map(NonPalettedLayerBuilder::finish)
        .collect())
}

/// Encodes `layers` (one per 16-block vertical slice, bottom first) back to the raw
/// id+nibble column [`decode_nonpaletted_column`] reads, at `layers.len() * 16` total
/// height.
///
/// Every entry in every layer must be [`PaletteEntry::Numeric`] -- this is the inverse of
/// [`decode_nonpaletted_column`], which never produces anything else, so a non-numeric
/// entry here means a layer built some other way was passed in by mistake.
pub(crate) fn encode_nonpaletted_column<W: Write>(writer: &mut W, layers: &[Layer]) -> Result<()> {
    let height = layers.len() * 16;
    let block_count = 16 * 16 * height;
    let mut ids = vec![0u8; block_count];
    let mut nibbles = vec![0u8; block_count / 2];

    for (raw_index, id_out) in ids.iter_mut().enumerate() {
        let y = raw_index % height;
        let xz = raw_index / height;
        #[expect(
            clippy::cast_possible_truncation,
            reason = "`xz` is below 256, so every coordinate is below 16"
        )]
        let (x, local_y, z) = ((xz / 16) as u8, (y % 16) as u8, (xz % 16) as u8);

        let cy = y / 16;
        let position = BlockPosition(x, local_y, z);
        let entry = layers[cy]
            .get(position)
            .ok_or(Error::Invalid("non-paletted column layer position"))?;
        let (id, data) = entry.numeric().ok_or(Error::Invalid(
            "non-paletted column palette entry is not numeric",
        ))?;

        *id_out = id;
        if raw_index % 2 == 0 {
            nibbles[raw_index / 2] |= data & 0x0f;
        } else {
            nibbles[raw_index / 2] |= (data & 0x0f) << 4;
        }
    }

    writer.write_all(&ids)?;
    writer.write_all(&nibbles)?;
    Ok(())
}

/// A Minecraft sub chunk.
#[derive(Debug, Clone, PartialEq)]
pub struct SubChunk {
    /// Version of the sub chunk.
    ///
    /// See [`SubChunkVersion`] for more info.
    version: SubChunkVersion,
    /// Index of the sub chunk.
    ///
    /// This specifies the vertical position of the sub chunk.
    /// It is only used if `version` is set to [`Limitless`](SubChunkVersion::Limitless)
    /// and set to 0 otherwise.
    index: i8,
    /// Layers the sub chunk consists of.
    ///
    /// See [`SubLayer`] for more info.
    layers: Vec<Layer>,
}

impl SubChunk {
    /// Builds a subchunk from its layers. `index` is stored only by
    /// [`Limitless`](SubChunkVersion::Limitless) subchunks.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Invalid`] for a [`NonPaletted`](SubChunkVersion::NonPaletted)
    /// version, whose column is not built from layers, for a
    /// [`Legacy`](SubChunkVersion::Legacy) one without exactly one layer, and for more
    /// layers than the one-byte layer count holds.
    pub fn new(version: SubChunkVersion, index: i8, layers: Vec<Layer>) -> Result<Self> {
        match version {
            SubChunkVersion::NonPaletted(_) => {
                return Err(Error::Invalid("non-paletted subchunk built from layers"));
            }
            SubChunkVersion::Legacy if layers.len() != 1 => {
                return Err(Error::Invalid("legacy subchunk layer count"));
            }
            _ if layers.len() > usize::from(u8::MAX) => {
                return Err(Error::Invalid("subchunk layer count"));
            }
            _ => {}
        }
        let index = if version == SubChunkVersion::Limitless {
            index
        } else {
            0
        };
        Ok(Self {
            version,
            index,
            layers,
        })
    }

    /// The layers of this subchunk: blocks first, then (usually) the waterlogging layer.
    #[inline]
    pub fn layers(&self) -> &[Layer] {
        &self.layers
    }

    /// Takes the layers out of this subchunk.
    #[inline]
    pub fn into_layers(self) -> Vec<Layer> {
        self.layers
    }

    /// Version of this subchunk.
    /// See [`SubChunkVersion`] for more information.
    #[inline]
    pub fn version(&self) -> SubChunkVersion {
        self.version
    }

    /// Vertical index of this subchunk
    #[inline]
    pub fn index(&self) -> i8 {
        self.index
    }

    /// Gets the `n`-th layer of this chunk. Usually chunks will only have one layer or two layers.
    ///
    /// Returns `None` if the layer does not exist.
    #[inline]
    pub fn get_layer(&self, index: usize) -> Option<&Layer> {
        self.layers.get(index)
    }

    /// Gets the `n`-th layer of this chunk mutably. Usually chunks only have one layer or two layers.
    ///
    /// Returns `None` if the layer does not exist.
    #[inline]
    pub fn get_layer_mut(&mut self, index: usize) -> Option<&mut Layer> {
        self.layers.get_mut(index)
    }

    /// Deserialize a full sub chunk from the given buffer.
    ///
    /// The generic `M` is the unpacking method to use. See [`from_disk_lazy`] and [`from_disk_greedy`]
    /// for more information. `M` is honored only for the paletted layouts -- a
    /// [`SubChunkVersion::NonPaletted`] record has no packed index array for it to govern at
    /// all, so both unpacking methods decode it identically; see the branch below.
    ///
    /// # Errors
    ///
    /// Returns an error if the version byte is not a known [`SubChunkVersion`], if a layer
    /// header names an invalid bit size or is the inherit marker, if a palette entry is not
    /// valid NBT or does not decode to a block, or if `reader` ends before the whole record
    /// has been read.
    ///
    /// # Panics
    ///
    /// Does not panic: the `expect` on the non-paletted branch holds because decoding one
    /// 16-block-tall column always yields exactly one layer.
    ///
    /// [`from_disk_lazy`]: Self::from_disk_lazy
    /// [`from_disk_greedy`]: Self::from_disk_greedy
    pub fn from_disk<M: UnpackingMethod, R>(reader: &mut Cursor<R>) -> Result<Self>
    where
        Cursor<R>: Read,
    {
        let version = SubChunkVersion::try_from(reader.read_u8()?)?;

        // The non-paletted layout has nothing else in common with the paletted ones below
        // it -- no layer-count byte, no per-layer header, no NBT palette -- so it is handled
        // entirely separately rather than folded into the loop over `Layer::from_disk`.
        //
        // `M` is deliberately not threaded through here: lazy unpacking exists to defer
        // expanding a packed index array until a block is actually looked up, and this
        // format has no packed array to defer -- decoding it requires reading every id and
        // nibble up front regardless, to know how many distinct entries the palette needs.
        // `decode_nonpaletted_column` always builds the eagerly-unpacked (`Greedy`) form.
        if let SubChunkVersion::NonPaletted(_) = version {
            let mut layers = decode_nonpaletted_column(reader, 16)?;
            let layer = layers
                .pop()
                .expect("decode_nonpaletted_column(_, 16) always returns exactly one layer");
            return Ok(Self {
                version,
                index: 0,
                layers: vec![layer],
            });
        }

        let layer_count = match version {
            SubChunkVersion::Legacy => 1,
            _ => reader.read_u8()?,
        };

        let index = if version == SubChunkVersion::Limitless {
            reader.read_i8()?
        } else {
            0
        };

        // let mut layers = SmallVec::with_capacity(layer_count as usize);
        let mut layers = Vec::with_capacity(layer_count as usize);
        for _ in 0..layer_count {
            let layer = Layer::from_disk::<M, _>(reader)?;
            layers.push(layer);
        }

        Ok(Self {
            version,
            index,
            layers,
        })
    }

    /// Lazily unpacks the subchunk. This means the the internal indices array is only unpacked when you actually access those blocks.
    ///
    /// This makes deserialising slightly faster but iteration a lot slower. This method is unable to make use of SIMD while [`from_disk_greedy`]
    /// uses a SIMD-accelerated deserializer. Additionally using this method means that editing the subchunk might cause the bit array to be repacked
    /// to accomodate the larger palette size.
    ///
    /// None of that applies to a [`SubChunkVersion::NonPaletted`] record: it has no packed
    /// index array to defer unpacking of, so this and [`from_disk_greedy`] decode it
    /// identically, with the same eager cost either way.
    ///
    /// # Errors
    ///
    /// Returns an error under the same conditions as [`from_disk`](Self::from_disk).
    #[inline]
    pub fn from_disk_lazy<R>(reader: &mut Cursor<R>) -> Result<Self>
    where
        Cursor<R>: Read,
    {
        Self::from_disk::<Lazy, _>(reader)
    }

    /// Greedily unpacks the subchunk. This means that the entire index array is unpacked immediately. This allows the deserialisation process to be
    /// accelerated with SIMD which makes it about 2.5x faster. Additionally this means the chunk does not have to be re-encoded whenever the bit size changes.
    /// It however uses more memory.
    ///
    /// # Errors
    ///
    /// Returns an error under the same conditions as [`from_disk`](Self::from_disk).
    #[inline]
    pub fn from_disk_greedy<R>(reader: &mut Cursor<R>) -> Result<Self>
    where
        Cursor<R>: Read,
    {
        Self::from_disk::<Greedy, _>(reader)
    }

    /// Serialises the sub chunk into the given writer.
    ///
    /// # Errors
    ///
    /// Returns an error if writing to `writer` fails, or, for a
    /// [`SubChunkVersion::NonPaletted`] subchunk, if a block's palette entry is not
    /// [`PaletteEntry::Numeric`].
    pub fn to_disk<M: UnpackingMethod, W>(&self, writer: &mut Cursor<W>) -> Result<()>
    where
        Cursor<W>: Write,
    {
        writer.write_u8(self.version.raw())?;

        // The non-paletted layout writes the raw id+nibble column directly, with none of
        // the paletted layouts' layer-count byte, per-layer header, or NBT palette -- see
        // the matching branch in `from_disk`.
        if let SubChunkVersion::NonPaletted(_) = self.version {
            return encode_nonpaletted_column(writer, &self.layers);
        }

        // A legacy subchunk always has exactly one layer and carries no layer-count byte
        // -- `from_disk` never reads one for this version either.
        if self.version != SubChunkVersion::Legacy {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "layers only come from `from_disk`, which reads their count from one byte"
            )]
            let layer_count = self.layers.len() as u8;
            writer.write_u8(layer_count)?;
        }

        if self.version == SubChunkVersion::Limitless {
            writer.write_i8(self.index)?;
        }

        for layer in &self.layers {
            layer.to_disk(writer)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    mod palette {
        use super::super::*;
        use crate::Greedy;

        /// A palette length of `u32::MAX` with no entries after it is an error at the end of the
        /// input. The reader used to reserve room for every claimed entry first, hundreds of GB,
        /// and the process aborted instead.
        #[test]
        fn palette_length_beyond_the_input_is_an_error_not_an_allocation() {
            let mut bytes = vec![SubChunkVersion::Legacy.raw(), 1 << 1];
            bytes.extend(std::iter::repeat_n(0u8, 128 * 4));
            bytes.extend(u32::MAX.to_le_bytes());

            let result = SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(bytes.as_slice()));
            assert!(
                matches!(result, Err(Error::NbtError(_))),
                "read as {result:?}"
            );
        }

        /// Builds a one-layer legacy subchunk whose 4096 indices are all zero and
        /// whose palette is the single entry `palette_entry`.
        fn subchunk_with_palette(palette_entry: &nbtx::Value) -> Vec<u8> {
            let mut out = vec![SubChunkVersion::Legacy.raw()];
            // One bit per index, so 4096 indices pack into 128 words, all zero.
            out.push(1 << 1);
            out.extend(std::iter::repeat_n(0u8, 128 * 4));
            out.extend_from_slice(&1u32.to_le_bytes());
            out.extend(nbtx::to_le_bytes(palette_entry).unwrap());
            out
        }

        fn entry_with_version(version: nbtx::Value) -> nbtx::Value {
            nbtx::Value::Compound(nbtx::Compound::from_iter([
                ("name".into(), nbtx::Value::String("minecraft:stone".into())),
                ("version".into(), version),
                (
                    "states".into(),
                    nbtx::Value::Compound(nbtx::Compound::new()),
                ),
            ]))
        }

        /// The tag the game actually writes, read on the fast path.
        #[test]
        fn palette_entry_with_an_int_version_reads_it() {
            let bytes = subchunk_with_palette(&entry_with_version(nbtx::Value::Int(17_959_425)));
            let chunk =
                SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(bytes.as_slice())).unwrap();
            let entry = &chunk.get_layer(0).unwrap().palette()[0];
            assert_eq!(entry.as_block().unwrap().version, Some(17_959_425));
        }

        /// A narrower tag than `version`'s declared `Int` width is rejected: no
        /// real palette entry has ever been observed writing it any other way, so
        /// there is no `lenient_width` accepting one.
        #[test]
        fn palette_entry_with_narrow_version_tag_still_fails() {
            let bytes = subchunk_with_palette(&entry_with_version(nbtx::Value::Short(1)));
            assert!(matches!(
                SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(bytes.as_slice())),
                Err(Error::NbtError(_))
            ));
        }

        /// A genuinely broken entry still fails, rather than the retry hiding it.
        #[test]
        fn palette_entry_with_wrong_name_type_still_fails() {
            let entry = nbtx::Value::Compound(nbtx::Compound::from_iter([(
                "name".into(),
                nbtx::Value::Int(3),
            )]));
            let bytes = subchunk_with_palette(&entry);
            assert!(matches!(
                SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(bytes.as_slice())),
                Err(Error::NbtError(_))
            ));
        }

        /// A palette entry compound with `name`, `version` and `states` in the given order --
        /// unlike [`entry_with_version`], which always writes `BlockDef`'s own struct order.
        fn entry_with_order(
            order: FieldOrder,
            version: nbtx::Value,
            states: nbtx::Compound,
        ) -> nbtx::Value {
            let mut c = nbtx::Compound::new();
            c.insert("name".into(), nbtx::Value::String("minecraft:stone".into()));
            match order {
                FieldOrder::StatesThenVersion => {
                    c.insert("states".into(), nbtx::Value::Compound(states));
                    c.insert("version".into(), version);
                }
                FieldOrder::VersionThenStates => {
                    c.insert("version".into(), version);
                    c.insert("states".into(), nbtx::Value::Compound(states));
                }
            }
            nbtx::Value::Compound(c)
        }

        /// Both real on-disk orders of the top-level `version`/`states` keys round-trip
        /// byte-identically -- not just the order that happens to match `BlockDef`'s own
        /// struct field order.
        #[test]
        fn palette_entry_round_trips_byte_identical_regardless_of_field_order() {
            for order in [FieldOrder::StatesThenVersion, FieldOrder::VersionThenStates] {
                let entry =
                    entry_with_order(order, nbtx::Value::Int(17_959_425), nbtx::Compound::new());
                let bytes = subchunk_with_palette(&entry);

                let chunk =
                    SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(bytes.as_slice())).unwrap();
                let mut out = Cursor::new(Vec::new());
                chunk.to_disk::<Greedy, _>(&mut out).unwrap();

                assert_eq!(
                    out.into_inner(),
                    bytes,
                    "{order:?} did not round-trip byte-identically"
                );
            }
        }

        /// A `states` compound with more than one key keeps the exact key order it was read
        /// in, in both directions -- `states` being order-preserving (see its doc comment) is
        /// what makes this possible, not anything specific to the top-level field order.
        #[test]
        fn states_inner_key_order_round_trips_byte_identical() {
            for keys in [
                ["persistent_bit", "update_bit"],
                ["update_bit", "persistent_bit"],
            ] {
                let mut states = nbtx::Compound::new();
                for k in keys {
                    states.insert(k.into(), nbtx::Value::Byte(1));
                }
                let entry =
                    entry_with_order(FieldOrder::StatesThenVersion, nbtx::Value::Int(1), states);
                let bytes = subchunk_with_palette(&entry);

                let chunk =
                    SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(bytes.as_slice())).unwrap();
                let mut out = Cursor::new(Vec::new());
                chunk.to_disk::<Greedy, _>(&mut out).unwrap();

                assert_eq!(
                    out.into_inner(),
                    bytes,
                    "{keys:?} states order did not round-trip byte-identically"
                );
            }
        }

        /// An entry never read from disk -- built directly through [`Layer::set`] -- writes
        /// in the dominant real-world order, not `BlockDef`'s own struct order.
        #[test]
        fn freshly_set_entry_gets_the_default_field_order() {
            let mut layer = Layer {
                array: BitArray::Empty,
                palette: Vec::new(),
                hashes: HashMap::with_hasher(BuildNoHashHasher::default()),
                entry_order: Vec::new(),
            };
            layer.set(
                (0u8, 0u8, 0u8),
                BlockDef {
                    name: "minecraft:test".into(),
                    version: Some(1),
                    states: indexmap::IndexMap::new(),
                },
            );
            assert_eq!(layer.entry_order, vec![FieldOrder::StatesThenVersion]);
        }

        /// Exercises `Layer::set`'s verify-on-hit fallback. Forcing a genuine 64-bit `FxHasher`
        /// collision between two live `BlockDef`s is impractical, so the collision is fabricated
        /// instead: `hashes` is seeded to map `dirt`'s *real* hash to the index that actually
        /// holds `stone` -- exactly the state a true collision would leave behind (the first
        /// entry claims the bucket, and the map has no room for a second index under the same
        /// key). `set` must not trust that hit at face value.
        ///
        /// Returns the layer, `stone` (its only palette entry), `dirt`, and `dirt`'s hash.
        fn layer_with_a_forged_hash_collision() -> (Layer, BlockDef, BlockDef, u64) {
            let stone = BlockDef {
                name: "minecraft:stone".into(),
                version: Some(1),
                states: indexmap::IndexMap::new(),
            };
            let dirt = BlockDef {
                name: "minecraft:dirt".into(),
                version: Some(1),
                states: indexmap::IndexMap::new(),
            };

            let mut layer = Layer {
                array: BitArray::Greedy(GreedyArray::from(Box::new([0u16; 4096]))),
                palette: vec![PaletteEntry::Modern(stone.clone())],
                hashes: HashMap::with_hasher(BuildNoHashHasher::default()),
                entry_order: vec![FieldOrder::default()],
            };
            let dirt_hash = Layer::hash_def(&dirt);
            layer.hashes.insert(dirt_hash, 0); // Points at `stone`'s slot -- the forced collision.
            (layer, stone, dirt, dirt_hash)
        }

        /// A distinct palette slot is pushed for `dirt` rather than the hash hit silently
        /// resolving to `stone` -- the two entries never merge.
        #[test]
        fn set_pushes_a_distinct_palette_entry_on_a_hash_collision() {
            let (mut layer, stone, dirt, _) = layer_with_a_forged_hash_collision();

            layer.set((0u8, 0u8, 0u8), dirt.clone());

            assert_eq!(layer.palette().len(), 2);
            assert_eq!(layer.get((0u8, 0u8, 0u8)).unwrap().as_block(), Some(&dirt));
            assert_eq!(layer.palette()[0].as_block(), Some(&stone));
        }

        /// The fallback push deliberately does not touch `hashes`: the bucket is already claimed
        /// by `stone`'s index, and overwriting it would corrupt lookups for `stone`.
        #[test]
        fn set_leaves_the_claimed_hash_bucket_alone_on_a_hash_collision() {
            let (mut layer, _, dirt, dirt_hash) = layer_with_a_forged_hash_collision();

            layer.set((0u8, 0u8, 0u8), dirt);

            assert_eq!(layer.hashes.get(&dirt_hash), Some(&0));
        }

        /// Setting `dirt` again finds the fallback entry via the linear scan rather than pushing
        /// a second duplicate.
        #[test]
        fn set_finds_the_fallback_entry_again_by_linear_scan() {
            let (mut layer, _, dirt, _) = layer_with_a_forged_hash_collision();
            layer.set((0u8, 0u8, 0u8), dirt.clone());

            layer.set((1u8, 0u8, 0u8), dirt.clone());
            assert_eq!(layer.palette().len(), 2);
            assert_eq!(layer.get((1u8, 0u8, 0u8)).unwrap().as_block(), Some(&dirt));
        }

        /// Builds a one-layer legacy subchunk with a zero bits-per-index header: no index
        /// words, no palette-length word, just the single entry directly after the header.
        fn subchunk_with_zero_bit_layer(palette_entry: &nbtx::Value) -> Vec<u8> {
            let mut out = vec![SubChunkVersion::Legacy.raw()];
            out.push(0); // header byte: 0 bits per index, `>> 1` gives 0x00 (Empty).
            out.extend(nbtx::to_le_bytes(palette_entry).unwrap());
            out
        }

        /// Confirmed against 23 real zero-bit block/liquid layers across the fixture worlds
        /// (see the integration tests): the header byte is followed directly by one NBT compound,
        /// with no palette-length word and no index words at all.
        #[test]
        fn zero_bit_header_decodes_a_single_entry_palette_and_every_index_is_zero() {
            let entry = entry_with_version(nbtx::Value::Int(17_959_425));
            let bytes = subchunk_with_zero_bit_layer(&entry);
            let chunk =
                SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(bytes.as_slice())).unwrap();
            let layer = chunk.get_layer(0).unwrap();

            assert_eq!(layer.palette().len(), 1);
            assert_eq!(
                layer.palette()[0].as_block().unwrap().version,
                Some(17_959_425)
            );
            for offset in [0usize, 1, 2048, 4095] {
                assert_eq!(layer.array.get(offset), Some(0));
            }
        }

        /// Decoding a zero-bit layer and writing it back out reproduces the original bytes
        /// exactly -- no index words or palette-length word get synthesized on the way out.
        #[test]
        fn zero_bit_header_round_trips_byte_identical() {
            let entry = entry_with_version(nbtx::Value::Int(17_959_425));
            let bytes = subchunk_with_zero_bit_layer(&entry);
            let chunk =
                SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(bytes.as_slice())).unwrap();

            let mut out = Cursor::new(Vec::new());
            chunk.to_disk::<Greedy, _>(&mut out).unwrap();
            assert_eq!(out.into_inner(), bytes);
        }

        /// A block/liquid layer never carries the biome-only inherit sentinel (header `0x7f`
        /// after `>> 1`) -- confirmed by scanning every subchunk layer of all 14 fixture worlds
        /// in the integration tests (zero occurrences). Rejecting it is still checked here, and
        /// the message names the header value that triggered it (the message text is the point
        /// of the second half of this test).
        #[test]
        fn inherit_header_is_rejected_and_names_the_header_value() {
            let mut out = vec![SubChunkVersion::Legacy.raw()];
            out.push(0x7f << 1); // header byte: `>> 1` gives the 0x7f inherit sentinel.
            let err =
                SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(out.as_slice())).unwrap_err();
            assert!(
                matches!(err, Error::Invalid(message) if message.contains("0x7f")),
                "error should be Invalid and name the header value: {err}"
            );
        }

        /// A legacy (version 1) subchunk carries no layer-count byte on disk -- `from_disk`
        /// never reads one for this version, so `to_disk` must not write one either, or the
        /// record grows an extra byte on every round trip.
        #[test]
        fn legacy_subchunk_round_trip_writes_no_layer_count_byte() {
            let entry = entry_with_version(nbtx::Value::Int(17_959_425));
            let bytes = subchunk_with_palette(&entry);
            let chunk =
                SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(bytes.as_slice())).unwrap();

            let mut out = Cursor::new(Vec::new());
            chunk.to_disk::<Greedy, _>(&mut out).unwrap();
            let out = out.into_inner();

            // Byte 1 is the packed-array header in a legacy record (no layer-count byte
            // between it and the version byte); if a layer-count byte had been written, byte 1
            // would be `1` (one layer) instead.
            assert_eq!(out.len(), bytes.len());
            assert_eq!(
                out[1],
                1 << 1,
                "byte 1 should be the header, not a layer count"
            );
            assert_eq!(out, bytes);
        }

        /// Two `BlockDef`s whose `states` maps hold the same entries, inserted in opposite
        /// order, must be equal and hash equal -- the `Hash` impl must not depend on
        /// `states`' insertion order, even though that order is preserved for re-encoding.
        #[test]
        fn identical_states_hash_equal_regardless_of_insertion_order() {
            use std::collections::hash_map::DefaultHasher;

            let keys = ["a", "b", "c", "d", "e", "f", "g"];

            let mut forward = indexmap::IndexMap::new();
            for (k, i) in keys.iter().zip(0..) {
                forward.insert(k.to_string(), nbtx::Value::Int(i));
            }
            let mut backward = indexmap::IndexMap::new();
            for (i, k) in keys.iter().enumerate().rev() {
                #[expect(clippy::cast_possible_truncation, reason = "there are seven keys")]
                #[expect(clippy::cast_possible_wrap, reason = "there are seven keys")]
                let i = i as i32;
                backward.insert(k.to_string(), nbtx::Value::Int(i));
            }

            let a = BlockDef {
                name: "minecraft:test".into(),
                version: Some(1),
                states: forward,
            };
            let b = BlockDef {
                name: "minecraft:test".into(),
                version: Some(1),
                states: backward,
            };

            assert_eq!(a, b);

            let mut ha = DefaultHasher::new();
            a.hash(&mut ha);
            let mut hb = DefaultHasher::new();
            b.hash(&mut hb);
            assert_eq!(ha.finish(), hb.finish());
        }

        /// A pre-flattening `{name, val}` compound, in the order every real record uses (see
        /// [`LegacyBlockDef`]'s doc comment).
        fn legacy_entry(name: &str, val: i16) -> nbtx::Value {
            nbtx::Value::Compound(nbtx::Compound::from_iter([
                ("name".into(), nbtx::Value::String(name.into())),
                ("val".into(), nbtx::Value::Short(val)),
            ]))
        }

        /// The shape confirmed against real `v1_12` records (see the integration tests): a legacy
        /// entry decodes into `PaletteEntry::Legacy` with its name and opaque `val` intact, no
        /// `states`/`version` synthesized for it.
        #[test]
        fn legacy_palette_entry_decodes_name_and_val() {
            let bytes = subchunk_with_palette(&legacy_entry("minecraft:wool", 4));
            let chunk =
                SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(bytes.as_slice())).unwrap();
            let entry = &chunk.get_layer(0).unwrap().palette()[0];

            assert_eq!(entry.name(), Some("minecraft:wool"));
            assert_eq!(entry.legacy_val(), Some(4));
            assert!(entry.as_block().is_none());
        }

        /// A legacy entry decodes and re-encodes to the exact original bytes -- no `states` or
        /// `version` key gets added, and the field order stays `name, val`.
        #[test]
        fn legacy_palette_entry_round_trips_byte_identical() {
            let bytes = subchunk_with_palette(&legacy_entry("minecraft:wood", 3));
            let chunk =
                SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(bytes.as_slice())).unwrap();

            let mut out = Cursor::new(Vec::new());
            chunk.to_disk::<Greedy, _>(&mut out).unwrap();
            assert_eq!(out.into_inner(), bytes);
        }

        /// A legacy entry through the zero-bits-per-index layout (header `0x00`) -- the same
        /// compact layer layout `zero_bit_header_round_trips_byte_identical` confirms for a
        /// modern entry, but with a legacy palette entry following the header.
        #[test]
        fn legacy_palette_entry_round_trips_through_a_zero_bit_layer() {
            let bytes = subchunk_with_zero_bit_layer(&legacy_entry("minecraft:sapling", 0));
            let chunk =
                SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(bytes.as_slice())).unwrap();
            let entry = &chunk.get_layer(0).unwrap().palette()[0];
            assert_eq!(entry.legacy_val(), Some(0));

            let mut out = Cursor::new(Vec::new());
            chunk.to_disk::<Greedy, _>(&mut out).unwrap();
            assert_eq!(out.into_inner(), bytes);
        }

        /// `val`'s type is checked like every other field -- a narrower or wider tag than the
        /// `Short` every real record uses is rejected outright rather than coerced.
        #[test]
        fn legacy_palette_entry_with_wrong_val_type_still_fails() {
            let entry = nbtx::Value::Compound(nbtx::Compound::from_iter([
                ("name".into(), nbtx::Value::String("minecraft:wool".into())),
                ("val".into(), nbtx::Value::Int(4)),
            ]));
            let bytes = subchunk_with_palette(&entry);
            assert!(matches!(
                SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(bytes.as_slice())),
                Err(Error::NbtError(_))
            ));
        }

        /// Builds a one-layer legacy subchunk whose palette holds two entries (indices packed
        /// at 1 bit each) and whose 4096 indices are all zero, i.e. every block resolves to
        /// `entries[0]`. Used to build a palette mixing a modern and a legacy entry -- the
        /// crate's decode/encode path must handle that even though no fixture in the corpus
        /// happens to contain one (checked: `v1_12`'s 6,246 legacy entries never sit beside a
        /// modern one in the same record).
        fn subchunk_with_two_entry_palette(entries: [&nbtx::Value; 2]) -> Vec<u8> {
            let mut out = vec![SubChunkVersion::Legacy.raw()];
            out.push(1 << 1); // 1 bit per index.
            out.extend(std::iter::repeat_n(0u8, 128 * 4));
            out.extend_from_slice(&2u32.to_le_bytes());
            for entry in entries {
                out.extend(nbtx::to_le_bytes(entry).unwrap());
            }
            out
        }

        /// A palette holding one modern and one legacy entry, in the same layer, decodes both
        /// correctly and re-encodes byte-identically -- the two forms are first-class members
        /// of one palette, not mutually exclusive per layer.
        #[test]
        fn mixed_modern_and_legacy_palette_round_trips_byte_identical() {
            let modern = entry_with_version(nbtx::Value::Int(17_959_425));
            let legacy = legacy_entry("minecraft:wool", 4);
            let bytes = subchunk_with_two_entry_palette([&modern, &legacy]);

            let chunk =
                SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(bytes.as_slice())).unwrap();
            let palette = chunk.get_layer(0).unwrap().palette();
            assert_eq!(palette.len(), 2);
            assert!(palette[0].as_block().is_some());
            assert_eq!(palette[1].name(), Some("minecraft:wool"));
            assert_eq!(palette[1].legacy_val(), Some(4));

            let mut out = Cursor::new(Vec::new());
            chunk.to_disk::<Greedy, _>(&mut out).unwrap();
            assert_eq!(out.into_inner(), bytes);
        }

        /// Two legacy entries with the same name but different `val` are distinct palette
        /// entries -- `val` is part of a legacy entry's identity (pre-flattening,
        /// `minecraft:wool` at different `val`s is a different colour), so the palette must not
        /// collapse them the way it would if only `name` were hashed.
        #[test]
        fn legacy_entries_with_different_val_are_distinct_palette_entries() {
            let bytes = subchunk_with_two_entry_palette([
                &legacy_entry("minecraft:wool", 0),
                &legacy_entry("minecraft:wool", 4),
            ]);
            let chunk =
                SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(bytes.as_slice())).unwrap();
            let palette = chunk.get_layer(0).unwrap().palette();

            assert_eq!(palette.len(), 2);
            assert_eq!(palette[0].legacy_val(), Some(0));
            assert_eq!(palette[1].legacy_val(), Some(4));
        }

        /// A glass pane connected to one side, as a palette entry in the game's field order.
        fn glass_pane(north: i8, west: i8) -> nbtx::Value {
            let states = nbtx::Compound::from_iter([
                ("minecraft:connection_east".into(), nbtx::Value::Byte(0)),
                (
                    "minecraft:connection_north".into(),
                    nbtx::Value::Byte(north),
                ),
                ("minecraft:connection_south".into(), nbtx::Value::Byte(0)),
                ("minecraft:connection_west".into(), nbtx::Value::Byte(west)),
            ]);
            nbtx::Value::Compound(nbtx::Compound::from_iter([
                (
                    "name".into(),
                    nbtx::Value::String("minecraft:glass_pane".into()),
                ),
                ("states".into(), nbtx::Value::Compound(states)),
                ("version".into(), nbtx::Value::Int(18_168_865)),
            ]))
        }

        /// A real 1.26 world holds exactly this pair in one layer: the pane connected north and
        /// the pane connected west.
        fn glass_pane_pair_subchunk() -> SubChunk {
            let bytes = subchunk_with_two_entry_palette([&glass_pane(1, 0), &glass_pane(0, 1)]);
            SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(bytes.as_slice())).unwrap()
        }

        /// Two different blocks in one palette are each found at their own index.
        #[test]
        fn different_blocks_in_one_palette_are_found_at_their_own_index() {
            let mut chunk = glass_pane_pair_subchunk();
            let layer = chunk.get_layer_mut(0).unwrap();
            let north = layer.palette()[0].as_block().unwrap().clone();
            let west = layer.palette()[1].as_block().unwrap().clone();
            assert_ne!(north, west);

            assert_eq!(layer.palette_index(&north), Some(0));
            assert_eq!(layer.palette_index(&west), Some(1));
        }

        /// `set` writes the block it was given, reusing the palette entry that already holds it.
        #[test]
        fn set_with_a_block_already_in_the_palette_adds_no_entry() {
            let mut chunk = glass_pane_pair_subchunk();
            let layer = chunk.get_layer_mut(0).unwrap();
            let west = layer.palette()[1].as_block().unwrap().clone();

            layer.set((0, 0, 0), west.clone());
            assert_eq!(
                layer.get((0, 0, 0)).and_then(PaletteEntry::as_block),
                Some(&west)
            );
            assert_eq!(
                layer.palette().len(),
                2,
                "set added an entry already in the palette"
            );
        }
    }

    mod nonpaletted {
        use super::super::*;

        /// Builds a raw non-paletted subchunk record: the version byte, then 4096 ids and 2048
        /// nibble bytes, each set from `id_at`/`data_at` (called with the on-disk raw index,
        /// `0..4096`) so a test can place a known value at a hand-computed offset.
        fn nonpaletted_bytes(
            version: u8,
            id_at: impl Fn(usize) -> u8,
            data_at: impl Fn(usize) -> u8,
        ) -> Vec<u8> {
            let mut out = vec![version];
            for i in 0..4096 {
                out.push(id_at(i));
            }
            for pair in 0..2048 {
                let low = data_at(pair * 2) & 0x0f;
                let high = data_at(pair * 2 + 1) & 0x0f;
                out.push(low | (high << 4));
            }
            out
        }

        /// Every non-paletted version byte round-trips through `SubChunk::from_disk`/`to_disk`
        /// byte-identically, with a palette built from every id/data pair actually present.
        #[test]
        fn every_nonpaletted_version_byte_round_trips_byte_identical() {
            for version in [0u8, 2, 3, 4, 5, 6, 7] {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "both values are reduced below 256 first"
                )]
                let bytes = nonpaletted_bytes(version, |i| (i % 251) as u8, |i| (i % 13) as u8);

                let chunk =
                    SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(bytes.as_slice())).unwrap();
                assert_eq!(chunk.version(), SubChunkVersion::NonPaletted(version));
                assert_eq!(chunk.version().raw(), version);

                let mut out = Cursor::new(Vec::new());
                chunk.to_disk::<Greedy, _>(&mut out).unwrap();
                assert_eq!(
                    out.into_inner(),
                    bytes,
                    "version {version} did not round-trip"
                );
            }
        }

        /// Hand-computed order pin: a block at `(x, y, z) = (1, 2, 3)` sits at raw on-disk index
        /// `x*256 + z*16 + y` -- X-major, then Z, then Y fastest -- which is `1*256 + 3*16 + 2 =
        /// 306`, matching `to_offset`. The id placed at that raw index must resolve back at
        /// exactly that block position and nowhere else.
        #[test]
        fn order_convention_places_a_known_id_at_the_hand_computed_offset() {
            let (x, y, z) = (1usize, 2usize, 3usize);
            let target = x * 256 + z * 16 + y;
            assert_eq!(target, to_offset(BlockPosition(1, 2, 3)));

            let bytes = nonpaletted_bytes(0, |i| if i == target { 0xab } else { 0x00 }, |_| 0);

            let chunk =
                SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(bytes.as_slice())).unwrap();
            let layer = chunk.get_layer(0).unwrap();

            assert_eq!(
                layer.get((1u8, 2u8, 3u8)).unwrap().numeric(),
                Some((0xab, 0))
            );
            // A neighbouring position (Y off by one) must not see the same id.
            assert_eq!(layer.get((1u8, 1u8, 3u8)).unwrap().numeric(), Some((0, 0)));
            assert_eq!(layer.get((1u8, 3u8, 3u8)).unwrap().numeric(), Some((0, 0)));
        }

        /// Nibble-packing pin: raw index 10 (even) is the low nibble of nibble byte 5, raw index
        /// 11 (odd) is its high nibble. Setting them to different values and decoding must not
        /// cross-contaminate the two positions.
        #[test]
        fn even_raw_index_is_the_low_nibble_and_odd_the_high() {
            let bytes = nonpaletted_bytes(
                0,
                |_| 1,
                |i| {
                    if i == 10 {
                        3
                    } else if i == 11 {
                        9
                    } else {
                        0
                    }
                },
            );

            let chunk =
                SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(bytes.as_slice())).unwrap();
            let layer = chunk.get_layer(0).unwrap();

            let pos_10 = from_offset(10);
            let pos_11 = from_offset(11);
            assert_eq!(layer.get(pos_10).unwrap().numeric(), Some((1, 3)));
            assert_eq!(layer.get(pos_11).unwrap().numeric(), Some((1, 9)));

            // The packed byte itself carries the low nibble in the low bits.
            assert_eq!(bytes[1 + 4096 + 5], 0x93);
        }

        /// A record too short to hold the full 4096 ids and 2048 nibbles errors rather than
        /// silently decoding a partial or zero-filled layer: one a byte short, and one with
        /// nothing but the version byte, so no id/nibble data to read at all.
        #[test]
        fn a_nonpaletted_record_too_short_errors() {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "ids wrap on purpose; data is reduced below 16 first"
            )]
            let mut one_byte_short = nonpaletted_bytes(0, |i| i as u8, |i| (i % 16) as u8);
            one_byte_short.truncate(one_byte_short.len() - 1);
            let version_only = vec![2u8];

            for bytes in [one_byte_short, version_only] {
                assert!(
                    matches!(
                        SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(bytes.as_slice())),
                        Err(Error::IoError(_))
                    ),
                    "a record of {} bytes was not refused",
                    bytes.len()
                );
            }
        }

        /// Two positions sharing the same `(id, data)` pair collapse to one palette entry, and
        /// the round trip still reproduces both original bytes exactly -- palette deduplication
        /// does not lose which position had which value.
        #[test]
        fn duplicate_id_data_pairs_share_a_palette_entry_and_still_round_trip() {
            let bytes = nonpaletted_bytes(0, |_| 7, |_| 5);
            let chunk =
                SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(bytes.as_slice())).unwrap();
            let layer = chunk.get_layer(0).unwrap();
            assert_eq!(layer.palette().len(), 1);

            let mut out = Cursor::new(Vec::new());
            chunk.to_disk::<Greedy, _>(&mut out).unwrap();
            assert_eq!(out.into_inner(), bytes);
        }
    }
}
