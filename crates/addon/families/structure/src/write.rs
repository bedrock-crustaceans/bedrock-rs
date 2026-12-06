//! Writing a structure back as little-endian NBT.
//!
//! The typed value becomes the tree the game writes (compounds sorted by name, empty lists of
//! End tags). A loaded file that differs keeps its own tree in `Layout`, and the writer lays the
//! new tree over it, so an unchanged structure is written back byte for byte.

use nbtx::{Compound, Named, Value, ValueList};

use super::compress;
use super::{BlockPositionData, Compression, Deflated, Layout, Palette, Structure, TickQueueEntry};
use bedrock_addon_json::EncodeError;
use bedrock_addon_json::JsonPath;
use indexmap::IndexMap;

impl Structure {
    /// The structure's file: little-endian NBT with an empty root name.
    ///
    /// An unchanged loaded structure is written back byte for byte; an all -1 second
    /// `block_indices` layer is dropped on load, so it is not written.
    ///
    /// # Errors
    ///
    /// Returns an [`EncodeError`] when a string or tag name is longer than 32 767 bytes or
    /// containers nest deeper than 512.
    pub fn to_bytes(&self) -> Result<Vec<u8>, EncodeError> {
        finish(self.tree(), &self.layout)
    }
}

pub(crate) fn finish(tree: Value, layout: &Layout) -> Result<Vec<u8>, EncodeError> {
    let mut root: Named<Value> = match &layout.source {
        Some(source) => Named::new(source.name.clone(), patch(tree, &source.value)),
        None => Named::new("", tree),
    };
    if layout.compression == Some(Compression::Zlib) {
        pack(&mut root.value, layout.deflated.as_ref())?;
    }
    let mut out = encode(&root)?;
    out.extend_from_slice(&layout.trailing);
    Ok(out)
}

/// The stream the file held (`previous`) is kept while it still inflates to the same bytes: another
/// zlib does not reproduce it.
fn pack(root: &mut Value, previous: Option<&Deflated>) -> Result<(), EncodeError> {
    let Value::Compound(members) = root else {
        return Ok(());
    };
    let Some(slot) = members.get_mut(b"structure".as_slice()) else {
        return Ok(());
    };
    let name = previous.map_or_else(Vec::new, |previous| previous.name.to_vec());
    let body = std::mem::replace(slot, Value::ByteArray(Vec::new()));
    let plain = encode(&Named::new(name, body))?;
    *slot = Value::ByteArray(match previous {
        Some(previous) if compress::inflates_to(&previous.data, &plain) => previous.data.to_vec(),
        _ => compress::deflate(&plain).map_err(|_| EncodeError::unsupported(JsonPath::new()))?,
    });
    Ok(())
}

pub(super) fn encode(root: &Named<Value>) -> Result<Vec<u8>, EncodeError> {
    nbtx::to_le_bytes(root).map_err(|_| EncodeError::unsupported(JsonPath::new()))
}

pub(crate) struct Tree<'a> {
    pub format_version: i32,
    pub neighbor_aware_block_upgrade_version: Option<i32>,
    pub size: [i32; 3],
    pub structure_world_origin: [i32; 3],
    pub block_indices: Value,
    pub entities: &'a [Compound],
    pub palette: &'a IndexMap<String, Palette>,
    pub body_extra: &'a Compound,
    pub extra: &'a Compound,
    pub compression: Option<Compression>,
}

pub(crate) fn root_tree(tree: Tree<'_>) -> Value {
    let mut root = tree.extra.clone();
    if let Some(compression) = tree.compression {
        root.insert("compression".into(), Value::Int(compression.tag()));
    }
    root.insert("format_version".into(), Value::Int(tree.format_version));
    if let Some(version) = tree.neighbor_aware_block_upgrade_version {
        root.insert(
            "neighbor_aware_block_upgrade_version".into(),
            Value::Int(version),
        );
    }
    root.insert("size".into(), ints(&tree.size));
    root.insert(
        "structure_world_origin".into(),
        ints(&tree.structure_world_origin),
    );
    let mut body = tree.body_extra.clone();
    body.insert("block_indices".into(), tree.block_indices);
    body.insert("entities".into(), compounds(tree.entities));
    let palettes = tree
        .palette
        .iter()
        .map(|(name, palette)| (name.as_str().into(), palette_tree(palette)))
        .collect();
    body.insert("palette".into(), sorted(palettes));
    root.insert("structure".into(), sorted(body));
    sorted(root)
}

impl Structure {
    /// Format 2: one `IntArray` layer, and a second only when the structure has one.
    pub(crate) fn tree(&self) -> Value {
        let indices = &self.structure.block_indices;
        let layers = std::iter::once(&indices.primary).chain(indices.secondary.as_ref());
        root_tree(Tree {
            format_version: Self::FORMAT_VERSION,
            neighbor_aware_block_upgrade_version: self.neighbor_aware_block_upgrade_version,
            size: self.size,
            structure_world_origin: self.structure_world_origin,
            block_indices: Value::List(ValueList::IntArray(layers.cloned().collect())),
            entities: &self.structure.entities,
            palette: &self.structure.palette,
            body_extra: &self.structure.extra,
            extra: &self.extra,
            compression: self.layout.compression,
        })
    }
}

fn palette_tree(palette: &Palette) -> Value {
    let mut out = palette.extra.clone();
    out.insert("block_palette".into(), compounds(&palette.block_palette));
    let positions = palette
        .block_position_data
        .iter()
        .map(|(index, data)| (index.to_string().into(), position(data)))
        .collect();
    out.insert("block_position_data".into(), sorted(positions));
    sorted(out)
}

fn position(data: &BlockPositionData) -> Value {
    let mut out = data.extra.clone();
    if let Some(entity) = &data.block_entity_data {
        out.insert("block_entity_data".into(), Value::Compound(entity.clone()));
    }
    if let Some(ticks) = &data.tick_queue_data {
        let ticks: Vec<Compound> = ticks.iter().map(tick).collect();
        out.insert("tick_queue_data".into(), compounds(&ticks));
    }
    sorted(out)
}

fn tick(tick: &TickQueueEntry) -> Compound {
    let mut out = tick.extra.clone();
    if let Some(delay) = tick.tick_delay {
        out.insert("tick_delay".into(), Value::Int(delay));
    }
    out.sort_keys();
    out
}

/// Sorted by name, as the game writes compounds.
fn sorted(mut compound: Compound) -> Value {
    compound.sort_keys();
    Value::Compound(compound)
}

pub(crate) fn list_of_ints(values: &[i32]) -> ValueList {
    if values.is_empty() {
        ValueList::End
    } else {
        ValueList::Int(values.to_vec())
    }
}

fn ints(values: &[i32]) -> Value {
    Value::List(list_of_ints(values))
}

fn compounds(values: &[Compound]) -> Value {
    Value::List(if values.is_empty() {
        ValueList::End
    } else {
        ValueList::Compound(values.to_vec())
    })
}

#[derive(Clone, Copy)]
enum Shape {
    /// Raw compounds and unknown tags: written as the structure holds them.
    Opaque,
    /// The game reads a tag of another type as 0, so such a file tag is kept while the value is 0.
    Int,
    List(&'static Shape),
    Compound(fn(&[u8]) -> Shape),
}

const INT: Shape = Shape::Int;
const INTS: Shape = Shape::List(&INT);
const OPAQUE: Shape = Shape::Opaque;
const TICK: Shape = Shape::Compound(tick_member);

fn root_member(name: &[u8]) -> Shape {
    match name {
        b"size" | b"structure_world_origin" => INTS,
        b"structure" => Shape::Compound(contents_member),
        _ => Shape::Opaque,
    }
}

fn contents_member(name: &[u8]) -> Shape {
    match name {
        // Format 1's lists of Ints; format 2's `IntArray` layers are written as held.
        b"block_indices" => Shape::List(&INTS),
        b"entities" => Shape::List(&OPAQUE),
        b"palette" => Shape::Compound(|_| Shape::Compound(palette_member)),
        _ => Shape::Opaque,
    }
}

fn palette_member(name: &[u8]) -> Shape {
    match name {
        b"block_palette" => Shape::List(&OPAQUE),
        b"block_position_data" => Shape::Compound(|_| Shape::Compound(position_member)),
        _ => Shape::Opaque,
    }
}

fn position_member(name: &[u8]) -> Shape {
    match name {
        b"tick_queue_data" => Shape::List(&TICK),
        _ => Shape::Opaque,
    }
}

fn tick_member(name: &[u8]) -> Shape {
    match name {
        b"tick_delay" => Shape::Int,
        _ => Shape::Opaque,
    }
}

fn patch(new: Value, old: &Value) -> Value {
    lay(new, old, Shape::Compound(root_member))
}

fn lay(new: Value, old: &Value, shape: Shape) -> Value {
    match (shape, new, old) {
        (Shape::Int, Value::Int(0), old) if !matches!(old, Value::Int(_)) => old.clone(),
        (Shape::List(element), Value::List(new), Value::List(old)) => {
            Value::List(lay_list(new, old, *element))
        }
        (Shape::Compound(member), Value::Compound(new), Value::Compound(old)) => {
            Value::Compound(lay_compound(new, old, member))
        }
        (_, new, _) => new,
    }
}

/// Linear in the members: each new member is taken from its slot by index, never shifted.
fn lay_compound(new: Compound, old: &Compound, member: fn(&[u8]) -> Shape) -> Compound {
    let places: Vec<Option<usize>> = old.keys().map(|name| new.get_index_of(name)).collect();
    let mut slots: Vec<Option<Value>> = Vec::with_capacity(new.len());
    let mut names = Vec::with_capacity(new.len());
    for (name, value) in new {
        names.push(Some(name));
        slots.push(Some(value));
    }
    let mut out = Compound::with_capacity(slots.len());
    for ((name, old_value), place) in old.iter().zip(places) {
        let Some(index) = place else { continue };
        if let (Some(key), Some(value)) = (names[index].take(), slots[index].take()) {
            out.insert(key, lay(value, old_value, member(name)));
        }
    }
    out.extend(
        names
            .into_iter()
            .zip(slots)
            .filter_map(|(name, value)| Some((name?, value?))),
    );
    out
}

/// An empty list keeps the file's tag.
fn lay_list(new: ValueList, old: &ValueList, element: Shape) -> ValueList {
    if new.is_empty() && old.is_empty() {
        return old.clone();
    }
    if matches!(element, Shape::Opaque) || new.len() != old.len() {
        return new;
    }
    if new == *old {
        return old.clone();
    }
    let laid: Vec<Value> = new
        .clone()
        .into_values()
        .into_iter()
        .zip(old.iter())
        .map(|(new, old)| lay(new, &old, element))
        .collect();
    ValueList::try_from(laid).unwrap_or(new)
}
