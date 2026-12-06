//! Reading a structure file: little-endian NBT, then the load steps in the game's order.

use std::collections::BTreeMap;

use bedrock_addon_core::load::LoadContext;
use indexmap::IndexMap;
use nbtx::{Compound, Named, Value, ValueList};
use std::sync::Arc;

use super::compress::{self, InflateError};
use super::{
    BlockIndices, BlockPositionData, Compression, Contents, Deflated, Layout, Palette, Structure,
    TickQueueEntry, codes, text, write,
};
use bedrock_addon_core::diagnostic::{Code, CodeDef, Diagnostic, DiagnosticDetail};
use bedrock_addon_json::JsonPath;

pub(crate) type Step<T> = Result<T, Box<Diagnostic>>;

pub(crate) fn decode(bytes: &[u8]) -> Step<(Named<Value>, usize)> {
    let mut reader = bytes;
    match nbtx::from_le_bytes::<Named<Value>>(&mut reader) {
        Ok(root) => Ok((root, bytes.len() - reader.len())),
        Err(error) => Err(malformed(error.to_string())),
    }
}

/// The game reads bytes that are not NBT as an empty root, which fails the `format_version` step.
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

/// The `structure` of a compressed file once inflated.
pub(crate) struct Packed {
    deflated: Deflated,
    body: Compound,
}

/// `packed` is the inflated `structure` of a compressed file: the file's tree holds its compound
/// in place of the `ByteArray`, and the layout keeps the stream.
pub(crate) fn layout(
    own: Value,
    mut file: Named<Value>,
    bytes: &[u8],
    consumed: usize,
    compression: Option<Compression>,
    packed: Option<Packed>,
) -> Layout {
    let (root, trailing) = bytes.split_at(consumed);
    let deflated = packed.map(|Packed { deflated, body }| {
        if let Value::Compound(members) = &mut file.value
            && let Some(slot) = members.get_mut(key("structure"))
        {
            *slot = Value::Compound(body);
        }
        deflated
    });
    let mut layout = Layout {
        compression,
        deflated,
        ..Layout::default()
    };
    if !write::finish(own, &layout).is_ok_and(|written| written == root) {
        layout.source = Some(Arc::new(file));
    }
    layout.trailing = trailing.into();
    layout
}

/// Everything of a structure file but the shape of its `block_indices`, which the format decides.
pub(crate) struct Parts<I> {
    pub neighbor_aware_block_upgrade_version: Option<i32>,
    pub size: [i32; 3],
    pub structure_world_origin: [i32; 3],
    pub block_indices: I,
    pub entities: Vec<Compound>,
    pub palette: IndexMap<String, Palette>,
    pub body_extra: Compound,
    pub extra: Compound,
    pub compression: Option<Compression>,
    pub packed: Option<Packed>,
}

/// The load steps after `format_version`; `indices` reads `block_indices` in the file format's shape.
pub(crate) fn parts<I>(
    root: &Compound,
    cx: &LoadContext,
    indices: impl FnOnce(&Compound, [i32; 3]) -> Step<I>,
) -> Step<Parts<I>> {
    let neighbor_aware_block_upgrade_version = neighbor_aware_version(root, cx)?;
    let size = size(root)?;
    let structure_world_origin = triple(root, "structure_world_origin")?;
    let compression = compression(root)?;
    let packed = match compression {
        Some(Compression::Zlib) => Some(inflate(root)?),
        _ => None,
    };
    // The game ends the load here without a code.
    let Some(body) = packed
        .as_ref()
        .map(|packed| &packed.body)
        .or_else(|| compound(root, "structure"))
    else {
        return Err(fail(
            text::required("structure"),
            &JsonPath::new().with(&["structure"]),
        ));
    };
    let block_indices = indices(body, size)?;
    let palette = palettes(body)?;
    let entities = entities(body)?;
    let body_extra = extra(body, &["block_indices", "entities", "palette"]);
    Ok(Parts {
        neighbor_aware_block_upgrade_version,
        size,
        structure_world_origin,
        block_indices,
        palette,
        entities,
        body_extra,
        extra: extra(
            root,
            &[
                "compression",
                "format_version",
                "neighbor_aware_block_upgrade_version",
                "size",
                "structure_world_origin",
                "structure",
            ],
        ),
        compression,
        packed,
    })
}

fn compression(root: &Compound) -> Step<Option<Compression>> {
    let at = JsonPath::new().with(&["compression"]);
    match root.get(key("compression")) {
        None => Ok(None),
        Some(Value::Int(0)) => Ok(Some(Compression::Plain)),
        Some(Value::Int(1)) => Ok(Some(Compression::Zlib)),
        Some(Value::Int(_)) => Err(fail(Code::from(&codes::UNSUPPORTED_COMPRESSION), &at)),
        Some(_) => Err(fail(Code::from(&codes::COMPRESSION_NOT_AN_INTEGER), &at)),
    }
}

fn inflate(root: &Compound) -> Step<Packed> {
    let at = JsonPath::new().with(&["structure"]);
    let refuse = |code: &'static CodeDef<0>| fail(Code::from(code), &at);
    let data = match root.get(key("structure")) {
        Some(Value::ByteArray(data)) if !data.is_empty() => data,
        _ => return Err(refuse(&codes::INVALID_ZLIB)),
    };
    let inflated = compress::inflate(data, Structure::MAX_INFLATED_BYTES).map_err(|error| {
        refuse(match error {
            InflateError::Corrupt => &codes::INVALID_ZLIB,
            InflateError::TooLarge => &codes::INFLATED_TOO_LARGE,
        })
    })?;
    // The stream must be exactly one NBT root.
    match decode(&inflated) {
        Ok((
            Named {
                name,
                value: Value::Compound(body),
            },
            consumed,
        )) if consumed == inflated.len() => Ok(Packed {
            deflated: Deflated {
                name: Vec::from(name).into(),
                data: data.as_slice().into(),
            },
            body,
        }),
        _ => Err(refuse(&codes::INVALID_ZLIB_NBT)),
    }
}

pub(crate) fn structure(root: &Compound, cx: &LoadContext) -> Step<(Structure, Option<Packed>)> {
    let parts = parts(root, cx, block_indices)?;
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

/// Absent, 0 and any tag other than Int are the required-field error.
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

/// The crate does not know which release raised the latest version, so every engine gets 1.
fn neighbor_aware_latest(_: &LoadContext) -> i32 {
    1
}

fn size(root: &Compound) -> Step<[i32; 3]> {
    const FIELD: &str = "size";
    let size = triple(root, FIELD)?;
    if size.iter().any(|v| *v < 0) {
        return Err(fail(text::negative(FIELD), &JsonPath::new().with(&[FIELD])));
    }
    Ok(size)
}

fn block_indices(body: &Compound, size: [i32; 3]) -> Step<BlockIndices> {
    const FIELD: &str = "block_indices";
    let invalid = |text| fail(text, &JsonPath::new().with(&["structure", FIELD]));
    let layers = layer_list(body)?;
    let count = layers.len();
    if !(1..=2).contains(&count) {
        return Err(invalid(text::one_or_two_arrays(FIELD, count)));
    }
    // A list holds one tag type, so vanilla's "second array" text cannot be reached.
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

pub(crate) fn layer_list(body: &Compound) -> Step<&ValueList> {
    match body.get(key("block_indices")) {
        Some(Value::List(layers)) => Ok(layers),
        _ => Err(fail(
            text::required("block_indices"),
            &JsonPath::new().with(&["structure", "block_indices"]),
        )),
    }
}

/// The volume is an `i32` product, which wraps, as in the game.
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

/// Palettes are read in name order, so a file with two bad palettes reports the first by name.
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
    // Back to the file's order, for write-back.
    Ok(palettes
        .keys()
        .filter_map(|name| read.swap_remove_entry(&text_of(name)))
        .collect())
}

fn palette(palette: &Compound, at: &JsonPath) -> Step<Palette> {
    let block_palette = block_palette(palette, at)?;
    let block_position_data = block_position_data(palette, at)?;
    Ok(Palette {
        block_palette,
        block_position_data,
        extra: extra(palette, &["block_palette", "block_position_data"]),
    })
}

fn block_palette(palette: &Compound, at: &JsonPath) -> Step<Vec<Compound>> {
    const FIELD: &str = "block_palette";
    let at = at.child(FIELD);
    let Some(Value::List(list)) = palette.get(key(FIELD)) else {
        return Err(fail(text::required(FIELD), &at));
    };
    compounds(list).ok_or_else(|| fail(text::invalid_block(0), &at.index(0)))
}

/// The index is not checked against the volume.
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

/// A `tick_delay` that is not an Int reads as 0.
fn tick(tick: &Compound) -> TickQueueEntry {
    TickQueueEntry {
        tick_delay: tick.get(key("tick_delay")).map(|delay| match delay {
            Value::Int(delay) => *delay,
            _ => 0,
        }),
        extra: extra(tick, &["tick_delay"]),
    }
}

fn entities(body: &Compound) -> Step<Vec<Compound>> {
    const FIELD: &str = "entities";
    let at = JsonPath::new().with(&["structure", FIELD]);
    let Some(Value::List(list)) = body.get(key(FIELD)) else {
        return Err(fail(text::required(FIELD), &at));
    };
    compounds(list).ok_or_else(|| fail(text::invalid_entity(0), &at.index(0)))
}

#[expect(
    clippy::unnecessary_box_returns,
    reason = "the read's error is a boxed finding"
)]
pub(crate) fn fail(code: Code, at: &JsonPath) -> Box<Diagnostic> {
    Box::new(Diagnostic::of(code).at(at.clone()))
}

pub(crate) fn key(name: &str) -> &[u8] {
    name.as_bytes()
}

fn text_of(name: &[u8]) -> String {
    String::from_utf8_lossy(name).into_owned()
}

fn int(compound: &Compound, name: &str) -> i32 {
    match compound.get(key(name)) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    }
}

fn compound<'a>(compound: &'a Compound, name: &str) -> Option<&'a Compound> {
    match compound.get(key(name)) {
        Some(Value::Compound(found)) => Some(found),
        _ => None,
    }
}

pub(crate) fn ints(list: &ValueList) -> Vec<i32> {
    match list {
        ValueList::Int(values) => values.clone(),
        other => vec![0; other.len()],
    }
}

/// Elements of another type read as 0.
fn triple(compound: &Compound, name: &str) -> Step<[i32; 3]> {
    let Some(Value::List(list)) = compound.get(key(name)) else {
        return Err(fail(text::required(name), &JsonPath::new().with(&[name])));
    };
    ints(list)
        .try_into()
        .map_err(|_| fail(text::three_elements(name), &JsonPath::new().with(&[name])))
}

/// An empty list of any tag is no compounds.
fn compounds(list: &ValueList) -> Option<Vec<Compound>> {
    match list {
        ValueList::Compound(items) => Some(items.clone()),
        _ if list.is_empty() => Some(Vec::new()),
        _ => None,
    }
}

/// Entries in bytewise name order, as the game walks them.
fn sorted(compound: &Compound) -> Vec<(&[u8], &Value)> {
    let mut entries: Vec<(&[u8], &Value)> = compound
        .iter()
        .map(|(name, value)| (name.as_slice(), value))
        .collect();
    entries.sort_by(|a, b| a.0.cmp(b.0));
    entries
}

fn extra(compound: &Compound, known: &[&str]) -> Compound {
    compound
        .iter()
        .filter(|(name, _)| !known.iter().any(|k| k.as_bytes() == name.as_slice()))
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect()
}
