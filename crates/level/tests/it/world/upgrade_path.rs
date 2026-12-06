//! What a world upgrade leaves in the records, scoped to what this crate has: no content-upgrade
//! chain exists yet (`level_chunk`'s module docs: a version-42 chunk's numeric palette entry
//! stays numeric, a legacy `{name, val}` entry stays legacy), so nothing here can assert that
//! an upgraded chunk's *content* matches what the same position holds in an equivalent modern
//! world. What can be asserted is structural: the same subchunk set, the same per-layer
//! palette size, the same biome storage form.
//!
//! The corpus has one fixture that is itself the product of an upgrade, and two around it:
//!
//! - `v1_17_40_superflat`: the pre-upgrade world, chunk version 22 throughout.
//! - `v1_18_updated_superflat`: the same world after 1.18 touched a fraction of its chunks,
//!   with the same 72 Overworld chunk positions. 65 still carry chunk version 22 (2D biomes,
//!   the pre-negative-Y height range); the other 7 were rewritten at version 39 (3D biomes)
//!   the moment 1.18 first loaded them.
//! - `v1_18_superflat`: an unrelated, freshly generated 1.18 superflat world (different chunk
//!   positions entirely), what a chunk 1.18 writes from scratch looks like.
//!
//! The 65 untouched chunks are compared to their pre-upgrade selves byte for byte; the 7
//! touched ones to `v1_18_superflat`'s structural shape.

use crate::common as support;

use std::collections::{BTreeMap, HashMap, HashSet};

use bedrock_level::chunk::ChunkRecords;
use bedrock_level::key::KeyVariant;
use bedrock_level::level_chunk::{Chunk, ChunkBiomes, Terrain};
use bedrock_level::types::ChunkPosition;
use bedrock_shared::world::dimension::Dimension;

type ChunkId = (ChunkPosition, Dimension);

/// Per-subchunk shape: its vertical index paired with each layer's palette length, in layer
/// order. Two subchunks with the same shape are not necessarily the same blocks (a palette of
/// 4 entries says nothing about which 4), which is why content equivalence cannot be asserted.
fn subchunk_shapes(chunk: &Chunk) -> Vec<(i8, Vec<usize>)> {
    let Terrain::SubChunks(subchunks) = chunk.terrain() else {
        return Vec::new();
    };
    subchunks
        .iter()
        .map(|(&index, subchunk)| {
            let mut lens = Vec::new();
            let mut i = 0;
            while let Some(layer) = subchunk.get_layer(i) {
                lens.push(layer.palette().len());
                i += 1;
            }
            (index, lens)
        })
        .collect()
}

fn chunk_version_of(records: &ChunkRecords) -> Option<u8> {
    records
        .get(KeyVariant::ChunkVersion)
        .or_else(|| records.get(KeyVariant::LegacyVersion))
        .and_then(|bytes| bytes.first().copied())
}

/// Every chunk's records in `v1_17_40_superflat` (before the upgrade) and in
/// `v1_18_updated_superflat` (after it).
fn pre_and_post_upgrade_records() -> (
    HashMap<ChunkId, ChunkRecords>,
    HashMap<ChunkId, ChunkRecords>,
) {
    let (_tmp_pre, db_pre) = support::fixture_named("v1_17_40_superflat").open();
    let (_tmp_post, db_post) = support::fixture_named("v1_18_updated_superflat").open();
    (
        ChunkRecords::read_all(&db_pre).unwrap(),
        ChunkRecords::read_all(&db_post).unwrap(),
    )
}

/// The upgrade adds and removes no chunks, it only rewrites some of them.
#[test]
fn the_upgrade_neither_adds_nor_removes_chunk_positions() {
    let (pre_records, post_records) = pre_and_post_upgrade_records();

    let pre_ids: HashSet<ChunkId> = pre_records.keys().copied().collect();
    let post_ids: HashSet<ChunkId> = post_records.keys().copied().collect();
    assert_eq!(pre_ids, post_ids);
}

/// Every chunk the upgrade left at its original version (22) is byte-for-byte identical to
/// the pre-upgrade record: an untouched record really is untouched all the way down to the
/// bytes, not merely "decodes the same".
#[test]
fn chunks_left_at_version_22_are_byte_identical_after_the_upgrade() {
    let (pre_records, post_records) = pre_and_post_upgrade_records();

    for (id, pre_group) in &pre_records {
        let post_group = &post_records[id];
        if chunk_version_of(post_group) != Some(22) {
            continue;
        }
        let pre_map: HashMap<KeyVariant, &[u8]> =
            pre_group.iter().map(|(k, b)| (k.data, b)).collect();
        let post_map: HashMap<KeyVariant, &[u8]> =
            post_group.iter().map(|(k, b)| (k.data, b)).collect();
        assert_eq!(
            pre_map, post_map,
            "{id:?}: still chunk version 22 in the post-upgrade world, but its record group \
             is not byte-identical to the pre-upgrade world"
        );
    }
}

/// 65 of the 72 chunks stay at version 22 and 7 are rewritten at version 39; none is at any
/// other version. The counts are exact rather than `> 0` so a change in either fixture's
/// content is noticed instead of absorbed by a loosened assertion.
#[test]
fn the_upgrade_leaves_65_chunks_at_version_22_and_moves_7_to_version_39() {
    let (_, post_records) = pre_and_post_upgrade_records();

    let mut by_version = BTreeMap::<Option<u8>, usize>::new();
    for records in post_records.values() {
        *by_version.entry(chunk_version_of(records)).or_insert(0) += 1;
    }

    assert_eq!(by_version, BTreeMap::from([(Some(22), 65), (Some(39), 7)]));
}

/// The 7 upgraded chunks of `v1_18_updated_superflat`, and the 6 chunks of `v1_18_superflat`.
fn upgraded_and_fresh_chunks() -> (Vec<Chunk>, Vec<Chunk>) {
    let (_tmp_post, db_post) = support::fixture_named("v1_18_updated_superflat").open();
    let (_tmp_fresh, db_fresh) = support::fixture_named("v1_18_superflat").open();
    let decode = |records: HashMap<ChunkId, ChunkRecords>, db| {
        records
            .into_iter()
            .map(|(id, records)| {
                Chunk::decode(records, db)
                    .unwrap_or_else(|e| panic!("{id:?}: Chunk::decode failed: {e}"))
            })
            .collect::<Vec<_>>()
    };

    let post_records = ChunkRecords::read_all(&db_post).unwrap();
    let upgraded = decode(
        post_records
            .into_iter()
            .filter(|(_, records)| chunk_version_of(records) == Some(39))
            .collect(),
        &db_post,
    );
    let fresh = decode(ChunkRecords::read_all(&db_fresh).unwrap(), &db_fresh);
    (upgraded, fresh)
}

#[test]
fn the_corpus_holds_seven_upgraded_and_six_freshly_generated_superflat_chunks() {
    let (upgraded, fresh) = upgraded_and_fresh_chunks();

    assert_eq!((upgraded.len(), fresh.len()), (7, 6));
}

#[test]
fn upgraded_and_fresh_superflat_chunks_both_carry_3d_biomes() {
    let (upgraded, fresh) = upgraded_and_fresh_chunks();

    for chunk in upgraded.iter().chain(&fresh) {
        assert!(
            matches!(chunk.biomes(), Some(ChunkBiomes::Volumes(_))),
            "{:?}: expected 3D biomes",
            chunk.position()
        );
    }
}

/// Every chunk on both sides has exactly one populated subchunk with one block layer holding
/// a 4-entry palette: the flat terrain's single slab, whatever its exact blocks turn out to be
/// once content mapping exists. The palette's blocks themselves cannot be compared yet.
#[test]
fn upgraded_and_fresh_superflat_chunks_share_one_subchunk_with_a_four_entry_block_layer() {
    let (upgraded, fresh) = upgraded_and_fresh_chunks();

    for chunk in upgraded.iter().chain(&fresh) {
        let shapes = subchunk_shapes(chunk);
        assert_eq!(
            shapes.len(),
            1,
            "expected exactly one populated subchunk, found {shapes:?}"
        );
        let (_, layers) = &shapes[0];
        assert_eq!(
            layers,
            &vec![4usize],
            "expected exactly one block layer with a 4-entry palette, found {layers:?}"
        );
    }
}

/// Absolute placement differs by exactly the height-range gap `index.json` records: the
/// upgraded chunks stay in their original 0..16 range (subchunk index 0) rather than moving
/// into 1.18's -64..320 range, where a freshly generated world's equivalent slab lands at
/// subchunk index -4.
#[test]
fn upgraded_chunks_keep_subchunk_index_0_while_fresh_chunks_use_index_minus_4() {
    let (upgraded, fresh) = upgraded_and_fresh_chunks();

    let populated_indices = |chunks: &[Chunk]| {
        let mut by_index = BTreeMap::<i8, usize>::new();
        for chunk in chunks {
            *by_index.entry(subchunk_shapes(chunk)[0].0).or_insert(0) += 1;
        }
        by_index
    };
    assert_eq!(
        populated_indices(&upgraded),
        BTreeMap::from([(0i8, 7usize)]),
        "every upgraded chunk's populated subchunk at index 0 (its unmoved 0..16 height range)"
    );
    assert_eq!(
        populated_indices(&fresh),
        BTreeMap::from([(-4i8, 6usize)]),
        "every freshly generated chunk's populated subchunk at index -4 (a fresh 1.18 world's \
         -64..320 height range)"
    );
}
