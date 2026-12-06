//! Reading a structure file: little-endian NBT, then the game's load steps in its order, each
//! failure ending the load with vanilla's text.

use std::collections::BTreeMap;

use bedrock_addon_core::load::LoadContext;
use indexmap::IndexMap;
use nbtx::{Compound, Named, Value, ValueList};
use std::sync::Arc;

use super::{
    BlockIndices, BlockPositionData, Contents, Layout, Palette, Structure, TickQueueEntry, codes,
    text, write,
};
use bedrock_addon_core::diagnostic::{Code, Diagnostic, DiagnosticDetail};
use bedrock_addon_json::JsonPath;

/// A step's result: the value, or the finding that ends the load (boxed: one per file).
pub(crate) type Step<T> = Result<T, Box<Diagnostic>>;

/// The root tag of little-endian NBT bytes and how many bytes it took; bytes after it are not
/// read.
pub(crate) fn decode(bytes: &[u8]) -> Step<(Named<Value>, usize)> {
    let mut reader = bytes;
    match nbtx::from_le_bytes::<Named<Value>>(&mut reader) {
        Ok(root) => Ok((root, bytes.len() - reader.len())),
        Err(error) => Err(malformed(error.to_string())),
    }
}

/// Bytes that are not an NBT compound. The game reads them as an empty root, which fails the
/// `format_version` step; the crate says the input is malformed, with that text.
#[expect(
    clippy::unnecessary_box_returns,
    reason = "the read's error is a boxed finding"
)]
pub(crate) fn malformed(message: String) -> Box<Diagnostic> {
    Box::new(
        Diagnostic::of(codes::NOT_NBT.with(["format_version"]))
            .detail(DiagnosticDetail::Syntax(message))
            .at(JsonPath::new()),
    )
}

/// What the writer needs to reproduce the file: its tree when the typed value's own tree
/// (`own`) encodes differently, and the bytes after the root, which took the first `consumed`
/// bytes of `bytes`.
pub(crate) fn layout(own: &Value, file: Named<Value>, bytes: &[u8], consumed: usize) -> Layout {
    let (root, trailing) = bytes.split_at(consumed);
    let own = write::encode(&Named::new("", own.clone()));
    let source = (own.ok().as_deref() != Some(root)).then(|| Arc::new(file));
    Layout {
        source,
        trailing: trailing.into(),
    }
}

/// Everything of a structure file but the shape of its `block_indices`, which the format
/// decides: the steps of `StructureTemplateData::load` both formats share.
pub(crate) struct Parts<I> {
    pub neighbor_aware_block_upgrade_version: Option<i32>,
    pub size: [i32; 3],
    pub structure_world_origin: [i32; 3],
    pub block_indices: I,
    pub entities: Vec<Compound>,
    pub palette: IndexMap<String, Palette>,
    /// The tags of `structure` the format does not define.
    pub body_extra: Compound,
    /// The root tags the format does not define.
    pub extra: Compound,
}

/// The load steps after `format_version`, in the game's order. `indices` reads the
/// `block_indices` of `structure` in the shape of the file's format and checks them against
/// the `size`.
pub(crate) fn parts<I>(
    root: &Compound,
    cx: &LoadContext,
    indices: impl FnOnce(&Compound, [i32; 3]) -> Step<I>,
) -> Step<Parts<I>> {
    let neighbor_aware_block_upgrade_version = neighbor_aware_version(root, cx)?;
    let size = size(root)?;
    let structure_world_origin = triple(root, "structure_world_origin")?;
    // A missing `structure` tag returns no code: the load just ends.
    let Some(body) = compound(root, "structure") else {
        return Err(fail(
            text::required("structure"),
            &JsonPath::new().with(&["structure"]),
        ));
    };
    Ok(Parts {
        neighbor_aware_block_upgrade_version,
        size,
        structure_world_origin,
        block_indices: indices(body, size)?,
        palette: palettes(body)?,
        entities: entities(body)?,
        body_extra: extra(body, &["block_indices", "entities", "palette"]),
        extra: extra(
            root,
            &[
                "format_version",
                "neighbor_aware_block_upgrade_version",
                "size",
                "structure_world_origin",
                "structure",
            ],
        ),
    })
}

/// The newest format's steps over `root`.
pub(crate) fn structure(root: &Compound, cx: &LoadContext) -> Step<Structure> {
    let parts = parts(root, cx, block_indices)?;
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

/// The format version is read as an Int, so absent, 0 and any tag other than Int are the
/// required-field error; 1 up to the current format version is read the same way, above it is
/// larger and below 0 smaller (`StructureTemplateData::load` compares with 3 and with 0).
pub(crate) fn format_version(root: &Compound) -> Step<i32> {
    const FIELD: &str = "format_version";
    let version = int(root, FIELD);
    let current = Structure::FORMAT_VERSION;
    let text = match version {
        0 => {
            return Err(fail(text::required(FIELD), &JsonPath::new().with(&[FIELD])));
        }
        v if v > current => text::larger_version(FIELD, current, v),
        v if v < 0 => text::smaller_version(FIELD, current, v),
        v => return Ok(v),
    };
    Err(fail(text, &JsonPath::new().with(&[FIELD])))
}

/// The neighbor-aware block upgrade version: optional; an Int in
/// `0..=latest` (an unsigned compare, so negatives fail too).
fn neighbor_aware_version(root: &Compound, cx: &LoadContext) -> Step<Option<i32>> {
    const FIELD: &str = "neighbor_aware_block_upgrade_version";
    let text = match root.get(key(FIELD)) {
        None => return Ok(None),
        Some(Value::Int(v)) => {
            let latest = neighbor_aware_latest(cx);
            if (0..=latest).contains(v) {
                return Ok(Some(*v));
            }
            text::invalid_value(FIELD, *v, 0, latest)
        }
        Some(_) => text::not_an_integer(FIELD),
    };
    Err(fail(text, &JsonPath::new().with(&[FIELD])))
}

/// The latest neighbor-aware block upgrade version of the targeted engine. The crate does not
/// know which release raised it, so every engine version gets 1 (`WallBlock`).
fn neighbor_aware_latest(_: &LoadContext) -> i32 {
    1
}

/// The size: three Ints, none negative; no upper bound.
fn size(root: &Compound) -> Step<[i32; 3]> {
    const FIELD: &str = "size";
    let size = triple(root, FIELD)?;
    if size.iter().any(|v| *v < 0) {
        return Err(fail(text::negative(FIELD), &JsonPath::new().with(&[FIELD])));
    }
    Ok(size)
}

/// The format 2 block indices (`_parseBlockIndices`, `_readBlockIndexArray`): a List of one or
/// two `IntArray`s of equal length. A second layer of all -1 is dropped, as vanilla does.
fn block_indices(body: &Compound, size: [i32; 3]) -> Step<BlockIndices> {
    const FIELD: &str = "block_indices";
    let invalid = |text| fail(text, &JsonPath::new().with(&["structure", FIELD]));
    let layers = layer_list(body)?;
    let count = layers.len();
    if !(1..=2).contains(&count) {
        return Err(invalid(text::one_or_two_arrays(FIELD, count)));
    }
    // A list holds one tag type, so the layers are all `IntArray`s or neither is: vanilla's
    // "second array" text cannot be reached from a file.
    let ValueList::IntArray(layers) = layers else {
        return Err(invalid(text::first_array(FIELD)));
    };
    let primary = layers[0].clone();
    let secondary = layers.get(1).cloned();
    if secondary
        .as_ref()
        .is_some_and(|layer| layer.len() != primary.len())
    {
        return Err(invalid(text::same_size(FIELD)));
    }
    check_volume(primary.len(), size)?;
    Ok(BlockIndices::from_layers(primary, secondary))
}

/// The `block_indices` list of `structure`, or the required-field error.
pub(crate) fn layer_list(body: &Compound) -> Step<&ValueList> {
    match body.get(key("block_indices")) {
        Some(Value::List(layers)) => Ok(layers),
        _ => Err(fail(
            text::required("block_indices"),
            &JsonPath::new().with(&["structure", "block_indices"]),
        )),
    }
}

/// The volume check: a non-empty layer 0 has one index per
/// position; the volume is an `i32` product, which wraps.
pub(crate) fn check_volume(count: usize, [x, y, z]: [i32; 3]) -> Step<()> {
    let volume = x.wrapping_mul(y).wrapping_mul(z);
    if count != 0 && usize::try_from(volume).ok() != Some(count) {
        return Err(fail(
            text::volume("block_indices", "size"),
            &JsonPath::new().with(&["structure", "block_indices"]),
        ));
    }
    Ok(())
}

/// `_parsePalettes`: a compound of palettes, each loaded inside the scope
/// `Parsing Structure Block Palette: <name>`; any failure fails the file. Vanilla walks its
/// sorted map, so a file with two bad palettes reports the first by name.
fn palettes(body: &Compound) -> Step<IndexMap<String, Palette>> {
    const FIELD: &str = "palette";
    let Some(palettes) = compound(body, FIELD) else {
        return Err(fail(
            text::required(FIELD),
            &JsonPath::new().with(&["structure", FIELD]),
        ));
    };
    let mut read = IndexMap::new();
    for (name, value) in sorted(palettes) {
        let name = text_of(name);
        let at = JsonPath::new().with(&["structure", FIELD, &name]);
        let Value::Compound(value) = value else {
            return Err(fail(text::compound_elements(FIELD), &at));
        };
        read.insert(name, palette(value, &at)?);
    }
    // The file's order, for write-back.
    Ok(palettes
        .keys()
        .filter_map(|name| read.swap_remove_entry(&text_of(name)))
        .collect())
}

/// One palette.
fn palette(palette: &Compound, at: &JsonPath) -> Step<Palette> {
    let block_palette = block_palette(palette, at)?;
    let block_position_data = block_position_data(palette, at)?;
    Ok(Palette {
        block_palette,
        block_position_data,
        extra: extra(palette, &["block_palette", "block_position_data"]),
    })
}

/// A block palette: a list of compounds, cloned unchecked.
fn block_palette(palette: &Compound, at: &JsonPath) -> Step<Vec<Compound>> {
    const FIELD: &str = "block_palette";
    let at = at.child(FIELD);
    let Some(Value::List(list)) = palette.get(key(FIELD)) else {
        return Err(fail(text::required(FIELD), &at));
    };
    compounds(list).ok_or_else(|| fail(text::invalid_block(0), &at.index(0)))
}

/// The block position data: decimal keys, compound values; the index is
/// not checked against the volume.
fn block_position_data(
    palette: &Compound,
    at: &JsonPath,
) -> Step<BTreeMap<i32, BlockPositionData>> {
    const FIELD: &str = "block_position_data";
    let at = at.child(FIELD);
    let Some(positions) = compound(palette, FIELD) else {
        return Err(fail(text::required(FIELD), &at));
    };
    let mut read = BTreeMap::new();
    for (name, value) in sorted(positions) {
        let name = text_of(name);
        let at = at.child(&name);
        // The whole key is read as a decimal i32.
        let Ok(index) = name.parse::<i32>() else {
            return Err(fail(text::not_a_number(FIELD, &name), &at));
        };
        let Value::Compound(value) = value else {
            return Err(fail(text::compound_value(FIELD, &name), &at));
        };
        read.insert(index, position(value, &at)?);
    }
    Ok(read)
}

/// One block position entry: an optional block entity compound and an
/// optional list of scheduled ticks.
fn position(entry: &Compound, at: &JsonPath) -> Step<BlockPositionData> {
    const ENTITY: &str = "block_entity_data";
    const TICKS: &str = "tick_queue_data";
    let invalid = |text, at: &JsonPath| fail(text, at);
    let block_entity_data = match entry.get(key(ENTITY)) {
        None => None,
        Some(Value::Compound(data)) => Some(data.clone()),
        Some(_) => return Err(invalid(text::compound_field(ENTITY), &at.child(ENTITY))),
    };
    let tick_queue_data = match entry.get(key(TICKS)) {
        None => None,
        Some(Value::List(list)) => {
            let at = at.child(TICKS);
            let ticks = compounds(list)
                .ok_or_else(|| invalid(text::compound_at(0, TICKS), &at.index(0)))?;
            Some(ticks.iter().map(tick).collect())
        }
        Some(_) => return Err(invalid(text::list_field(TICKS), &at.child(TICKS))),
    };
    Ok(BlockPositionData {
        block_entity_data,
        tick_queue_data,
        extra: extra(entry, &[ENTITY, TICKS]),
    })
}

/// One scheduled tick: `tick_delay` by `getInt`, other tags ignored by vanilla.
fn tick(tick: &Compound) -> TickQueueEntry {
    TickQueueEntry {
        tick_delay: tick.get(key("tick_delay")).map(|delay| match delay {
            Value::Int(delay) => *delay,
            _ => 0,
        }),
        extra: extra(tick, &["tick_delay"]),
    }
}

/// `_parseEntities`: a list of compounds, cloned unchecked; a non-compound
/// element fails the file.
fn entities(body: &Compound) -> Step<Vec<Compound>> {
    const FIELD: &str = "entities";
    let at = JsonPath::new().with(&["structure", FIELD]);
    let Some(Value::List(list)) = body.get(key(FIELD)) else {
        return Err(fail(text::required(FIELD), &at));
    };
    compounds(list).ok_or_else(|| fail(text::invalid_entity(0), &at.index(0)))
}

/// The error that ends the load, at `at`.
#[expect(
    clippy::unnecessary_box_returns,
    reason = "the read's error is a boxed finding"
)]
pub(crate) fn fail(code: Code, at: &JsonPath) -> Box<Diagnostic> {
    Box::new(Diagnostic::of(code).at(at.clone()))
}

// ---- vanilla's tag reads ----------------------------------------------------------------

/// A tag name as a map key.
pub(crate) fn key(name: &str) -> &[u8] {
    name.as_bytes()
}

/// A tag name as text (lossy for bytes that are not UTF-8).
fn text_of(name: &[u8]) -> String {
    String::from_utf8_lossy(name).into_owned()
}

/// The Int at `name`, or 0 when the tag is absent or not an Int.
fn int(compound: &Compound, name: &str) -> i32 {
    match compound.get(key(name)) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    }
}

/// The compound at `name`, or `None` when absent or of another type.
fn compound<'a>(compound: &'a Compound, name: &str) -> Option<&'a Compound> {
    match compound.get(key(name)) {
        Some(Value::Compound(found)) => Some(found),
        _ => None,
    }
}

/// Each Int of a list, 0 for an element of another type.
pub(crate) fn ints(list: &ValueList) -> Vec<i32> {
    match list {
        ValueList::Int(values) => values.clone(),
        other => vec![0; other.len()],
    }
}

/// A list of three Ints (`size`, `structure_world_origin`; `_parseSize`,
/// `_parseStructureWorldOrigin`): absent or not a List is the required-field
/// error, another length "expects 3 elements"; elements of another type read as 0.
fn triple(compound: &Compound, name: &str) -> Step<[i32; 3]> {
    let Some(Value::List(list)) = compound.get(key(name)) else {
        return Err(fail(text::required(name), &JsonPath::new().with(&[name])));
    };
    ints(list)
        .try_into()
        .map_err(|_| fail(text::three_elements(name), &JsonPath::new().with(&[name])))
}

/// The compounds of a list, cloned; `None` when the list holds another tag (so its first
/// element is not a compound). An empty list of any tag is no compounds.
fn compounds(list: &ValueList) -> Option<Vec<Compound>> {
    match list {
        ValueList::Compound(items) => Some(items.clone()),
        _ if list.is_empty() => Some(Vec::new()),
        _ => None,
    }
}

/// The entries of `compound` in vanilla's `std::map` order (bytewise by name).
fn sorted(compound: &Compound) -> Vec<(&[u8], &Value)> {
    let mut entries: Vec<(&[u8], &Value)> = compound
        .iter()
        .map(|(name, value)| (name.as_slice(), value))
        .collect();
    entries.sort_by(|a, b| a.0.cmp(b.0));
    entries
}

/// The tags of `compound` other than `known`, in file order.
fn extra(compound: &Compound, known: &[&str]) -> Compound {
    compound
        .iter()
        .filter(|(name, _)| !known.iter().any(|k| k.as_bytes() == name.as_slice()))
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect()
}
