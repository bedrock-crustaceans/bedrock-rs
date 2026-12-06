//! Building subchunks, layers and biome records from their parts and taking them apart
//! again, for code that keeps blocks in structures of its own.

use std::io::Cursor;

use bedrock_level::Greedy;
use bedrock_level::biome::{BiomeArray, BiomeEncoding, Biomes3d};
use bedrock_level::error::Error;
use bedrock_level::subchunk::{BlockDef, Layer, PaletteEntry, SubChunk, SubChunkVersion};
use indexmap::IndexMap;

fn block(name: &str) -> PaletteEntry {
    PaletteEntry::Modern(BlockDef {
        name: name.to_owned(),
        version: Some(18_168_865),
        states: IndexMap::default(),
    })
}

/// A one-layer `Limitless` subchunk at index -4 whose layer has air and stone, with a stone at
/// position 5, and the indices it was built from.
fn stone_subchunk() -> (SubChunk, Box<[u16; 4096]>) {
    let mut indices = Box::new([0u16; 4096]);
    indices[5] = 1;
    let layer = Layer::from_parts(
        vec![block("minecraft:air"), block("minecraft:stone")],
        indices.clone(),
    )
    .unwrap();
    let chunk = SubChunk::new(SubChunkVersion::Limitless, -4, vec![layer]).unwrap();
    (chunk, indices)
}

fn subchunk_through_disk(chunk: &SubChunk) -> SubChunk {
    let mut out = Cursor::new(Vec::new());
    chunk.to_disk::<Greedy, _>(&mut out).unwrap();
    SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(out.into_inner().as_slice())).unwrap()
}

#[test]
fn a_subchunk_built_from_parts_reads_back_the_same() {
    let (chunk, _) = stone_subchunk();

    assert_eq!(subchunk_through_disk(&chunk), chunk);
}

#[test]
fn a_subchunk_is_taken_apart_into_the_parts_it_was_built_from() {
    let (chunk, indices) = stone_subchunk();
    let read = subchunk_through_disk(&chunk);

    assert_eq!(read.index(), -4);
    assert_eq!(read.layers().len(), 1);
    let (palette, array) = read.into_layers().remove(0).into_parts();
    assert_eq!(palette[1].name(), Some("minecraft:stone"));
    assert_eq!(array.into_indices(), indices);
}

#[test]
fn a_layer_rejects_an_empty_palette() {
    let result = Layer::from_parts(Vec::new(), Box::new([0; 4096]));

    assert!(matches!(result, Err(Error::Invalid(_))), "{result:?}");
}

#[test]
fn a_layer_rejects_a_numeric_palette_entry() {
    let numeric = PaletteEntry::Numeric { id: 1, data: 0 };
    let result = Layer::from_parts(vec![numeric], Box::new([0; 4096]));

    assert!(matches!(result, Err(Error::Invalid(_))), "{result:?}");
}

#[test]
fn a_layer_rejects_indices_past_its_palette() {
    let mut indices = Box::new([0u16; 4096]);
    indices[0] = 1;
    let result = Layer::from_parts(vec![block("minecraft:air")], indices);

    assert!(matches!(result, Err(Error::Invalid(_))), "{result:?}");
}

fn air_layer() -> Layer {
    Layer::from_parts(vec![block("minecraft:air")], Box::new([0; 4096])).unwrap()
}

#[test]
fn a_legacy_subchunk_stores_exactly_one_layer() {
    let two = SubChunk::new(SubChunkVersion::Legacy, 0, vec![air_layer(), air_layer()]);
    let none = SubChunk::new(SubChunkVersion::Legacy, 0, Vec::new());

    assert!(matches!(two, Err(Error::Invalid(_))), "{two:?}");
    assert!(matches!(none, Err(Error::Invalid(_))), "{none:?}");
    assert!(SubChunk::new(SubChunkVersion::Legacy, 0, vec![air_layer()]).is_ok());
}

#[test]
fn a_limitless_subchunk_rejects_more_layers_than_its_count_byte_stores() {
    let result = SubChunk::new(SubChunkVersion::Limitless, 0, vec![air_layer(); 256]);

    assert!(matches!(result, Err(Error::Invalid(_))), "{result:?}");
}

fn mixed_biomes() -> (Biomes3d, Box<[u16; 4096]>) {
    let mut indices = Box::new([0u16; 4096]);
    indices[4095] = 1;
    let array = BiomeArray::from_parts(vec![1, 7], indices.clone()).unwrap();
    let biomes = Biomes3d::new(
        Box::new([3; 256]),
        smallvec::smallvec![
            BiomeEncoding::Palette(array),
            BiomeEncoding::Single(2),
            BiomeEncoding::Inherit,
        ],
    )
    .unwrap();
    (biomes, indices)
}

fn biomes_through_disk(biomes: &Biomes3d) -> Biomes3d {
    let mut out = Cursor::new(Vec::new());
    biomes.to_disk(&mut out).unwrap();
    Biomes3d::from_disk::<Greedy, _>(&mut Cursor::new(out.into_inner().as_slice())).unwrap()
}

#[test]
fn biomes_built_from_parts_read_back_the_same() {
    let (biomes, _) = mixed_biomes();

    assert_eq!(biomes_through_disk(&biomes), biomes);
}

#[test]
fn biomes_are_taken_apart_into_the_parts_they_were_built_from() {
    let (biomes, indices) = mixed_biomes();
    let read = biomes_through_disk(&biomes);

    let (heights, mut fragments) = read.into_parts();
    assert_eq!(heights[0], 3);
    assert_eq!(fragments[1], BiomeEncoding::Single(2));
    let BiomeEncoding::Palette(array) = fragments.remove(0) else {
        panic!("first fragment should be paletted");
    };
    let (palette, array) = array.into_parts();
    assert_eq!(palette, [1, 7]);
    assert_eq!(array.into_indices(), indices);
}

#[test]
fn a_biome_storage_rejects_an_empty_palette() {
    let result = BiomeArray::from_parts(Vec::new(), Box::new([0; 4096]));

    assert!(matches!(result, Err(Error::Invalid(_))), "{result:?}");
}

#[test]
fn a_biome_storage_rejects_indices_past_its_palette() {
    let result = BiomeArray::from_parts(vec![1], Box::new([1; 4096]));

    assert!(matches!(result, Err(Error::Invalid(_))), "{result:?}");
}
