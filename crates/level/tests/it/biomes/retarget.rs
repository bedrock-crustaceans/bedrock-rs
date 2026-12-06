//! Cross-family retargeting: 2D (`0x2d`) to 3D (`0x2b`) biome promotion.
//!
//! Exercises [`Chunk::encode_as`]'s promotion path (source chunk version in the 8-24 family,
//! target >= 25) against the imported fixtures, selected by capability
//! ([`support::Fixture::capabilities`]) rather than by name.

use crate::common as support;

use bedrock_level::biome::{Biomes2d, Biomes3d, COLUMNS};
use bedrock_level::chunk::ChunkRecords;
use bedrock_level::chunk_version::{DEFAULT_WRITE_VERSION, fragment_count_for};
use bedrock_level::height_map::HeightMap;
use bedrock_level::key::{KeyVariant, subchunk_index_to_key};
use bedrock_level::level::Level;
use bedrock_level::level_chunk::{
    Chunk, ChunkBiomes, RetargetOutcome, StructuralShortfall, StructuralWriteReport, Terrain,
};
use bedrock_level::types::{BlockPosition, ChunkPosition};
use bedrock_shared::world::dimension::Dimension;

/// The first chunk (any dimension) that carries `Terrain::SubChunks` with at least one
/// subchunk *and* a `0x2d` [`ChunkBiomes::Columns`] record -- the shape a promotion needs.
/// `None` if the fixture has no such chunk (not expected for any 2D fixture this crate
/// imports, but reported rather than assumed).
fn first_promotable_chunk(level: &Level) -> Option<(Dimension, ChunkPosition, Chunk)> {
    for &dimension in level.dimensions() {
        for position in level.chunk_positions(dimension) {
            let Some(chunk) = level.chunk(dimension, position).ok().flatten() else {
                continue;
            };
            let has_subchunks = matches!(chunk.terrain(), Terrain::SubChunks(s) if !s.is_empty());
            let has_columns = matches!(chunk.biomes(), Some(ChunkBiomes::Columns(_)));
            if has_subchunks && has_columns {
                return Some((dimension, position, chunk));
            }
        }
    }
    None
}

/// The first chunk carrying `Terrain::SubChunks` with at least one subchunk, regardless of
/// its biome record -- used for the 3D-fixture-targeted-at-8-24 case, which does not need a
/// promotable chunk (it exercises the ordinary family-clamp refusal).
fn first_chunk_with_terrain(level: &Level) -> Option<(Dimension, ChunkPosition, Chunk)> {
    for &dimension in level.dimensions() {
        for position in level.chunk_positions(dimension) {
            let Some(chunk) = level.chunk(dimension, position).ok().flatten() else {
                continue;
            };
            let has_terrain = match chunk.terrain() {
                Terrain::Legacy(legacy) => legacy.is_some(),
                Terrain::SubChunks(subchunks) => !subchunks.is_empty(),
            };
            if has_terrain {
                return Some((dimension, position, chunk));
            }
        }
    }
    None
}

/// A chunk of a pure-2D fixture (`biomes_2d && !biomes_3d`, the promotion source family 8-24,
/// never mixed with a 3D record in the same fixture) that a promotion can start from, with the
/// biomes and heightmap it holds before.
struct PromotableChunk {
    fixture: String,
    dimension: Dimension,
    position: ChunkPosition,
    chunk: Chunk,
    source_biomes: Biomes2d,
    source_heightmap: HeightMap,
}

impl PromotableChunk {
    /// Encodes the chunk for `target`.
    fn encode_as(&self, target: u8) -> (ChunkRecords, StructuralWriteReport) {
        self.chunk
            .encode_as(self.position, self.dimension, target)
            .unwrap_or_else(|e| panic!("{}: encode_as({target}) failed: {e}", self.fixture))
    }

    /// Encodes the chunk for `target`, writes the records to a fresh database and reads the
    /// chunk back strictly.
    fn promote_and_decode(&self, target: u8) -> Chunk {
        let (records, _report) = self.encode_as(target);
        support::round_trip_through_fresh_db(&records, self.position, self.dimension)
    }
}

/// The first promotable chunk of every pure-2D fixture that has one; at least one fixture must
/// contribute.
fn promotable_chunks() -> Vec<PromotableChunk> {
    let fixtures: Vec<_> = support::fixtures()
        .into_iter()
        .filter(|f| f.capabilities.biomes_2d && !f.capabilities.biomes_3d)
        .collect();
    assert!(
        !fixtures.is_empty(),
        "expected at least one pure-2D fixture"
    );

    let mut promotable = Vec::new();
    for fixture in &fixtures {
        let (_tmp, level) = support::open_fixture_level(fixture);
        let Some((dimension, position, chunk)) = first_promotable_chunk(&level) else {
            continue;
        };
        let Some(ChunkBiomes::Columns(heightmap)) = chunk.biomes() else {
            panic!("{}: expected Columns biomes", fixture.name);
        };
        let source_biomes = heightmap.biomes().clone();
        let source_heightmap = heightmap.clone();
        promotable.push(PromotableChunk {
            fixture: fixture.name.clone(),
            dimension,
            position,
            chunk,
            source_biomes,
            source_heightmap,
        });
    }
    assert!(
        !promotable.is_empty(),
        "no pure-2D fixture contributed a promotable chunk"
    );
    promotable
}

/// Asserts that `volumes`' `biome_at` agrees with `source`'s per-column ids at every column,
/// for every subchunk index `0..fragment_count` -- the promotion is lossless upward, so a
/// promoted volume must answer every subchunk exactly as the source's flat 2D record would
/// have for that whole-height column.
fn assert_promoted_biomes_match_source(
    volumes: &Biomes3d,
    source: &Biomes2d,
    fragment_count: usize,
    context: &str,
) {
    for subchunk_index in 0..fragment_count {
        for z in 0..16usize {
            for x in 0..16usize {
                let expected = u32::from(source.id_at(x, z).unwrap());
                let actual = volumes
                    .biome_at(
                        subchunk_index,
                        BlockPosition(u8::try_from(x).unwrap(), 0, u8::try_from(z).unwrap()),
                    )
                    .unwrap_or_else(|| {
                        panic!("{context}: biome_at({subchunk_index}, {x}, {z}) returned None")
                    });
                assert_eq!(
                    actual, expected,
                    "{context}: subchunk {subchunk_index} column ({x}, {z})"
                );
            }
        }
    }
}

/// The volumes a promoted chunk decodes to; panics if it holds anything else.
fn volumes_of<'a>(decoded: &'a Chunk, context: &str) -> &'a Biomes3d {
    let Some(ChunkBiomes::Volumes(volumes)) = decoded.biomes() else {
        panic!(
            "{context}: expected Volumes biomes after promotion, got {:?}",
            decoded.biomes()
        );
    };
    volumes
}

#[test]
fn promotion_to_the_newest_version_reports_a_clean_promotion() {
    let target = DEFAULT_WRITE_VERSION;
    for source in promotable_chunks() {
        let (_records, report) = source.encode_as(target);

        assert_eq!(report.requested, target, "{}", source.fixture);
        assert_eq!(report.achieved, target, "{}: {report:?}", source.fixture);
        assert_eq!(
            report.retarget,
            RetargetOutcome::Promoted,
            "{}: {report:?}",
            source.fixture
        );
        assert_eq!(report.shortfall, None, "{}: {report:?}", source.fixture);
    }
}

#[test]
fn promotion_replaces_the_2d_record_with_a_3d_record() {
    for source in promotable_chunks() {
        let (records, _report) = source.encode_as(DEFAULT_WRITE_VERSION);

        assert!(
            !records
                .iter()
                .any(|(key, _)| key.data == KeyVariant::HeightMap),
            "{}: 0x2d must be absent after promotion",
            source.fixture
        );
        assert!(
            records
                .iter()
                .any(|(key, _)| key.data == KeyVariant::Biome3d),
            "{}: 0x2b must be present after promotion",
            source.fixture
        );
    }
}

#[test]
fn a_promoted_chunk_decodes_strictly_at_the_newest_version_with_one_fragment_per_subchunk() {
    let target = DEFAULT_WRITE_VERSION;
    for source in promotable_chunks() {
        let decoded = source.promote_and_decode(target);
        assert_eq!(
            decoded.chunk_version(),
            target,
            "{}: must decode strictly at the achieved version",
            source.fixture
        );

        let volumes = volumes_of(&decoded, &source.fixture);
        assert_eq!(
            volumes.fragments().len(),
            fragment_count_for(target).get(),
            "{}: fragment count must match fragment_count_for(target)",
            source.fixture
        );
    }
}

#[test]
fn promoted_volumes_answer_every_subchunk_with_the_biome_of_the_2d_column() {
    let target = DEFAULT_WRITE_VERSION;
    for source in promotable_chunks() {
        let decoded = source.promote_and_decode(target);
        let volumes = volumes_of(&decoded, &source.fixture);

        assert_promoted_biomes_match_source(
            volumes,
            &source.source_biomes,
            fragment_count_for(target).get(),
            &source.fixture,
        );
    }
}

#[test]
fn promotion_keeps_the_height_map() {
    for source in promotable_chunks() {
        let decoded = source.promote_and_decode(DEFAULT_WRITE_VERSION);
        let volumes = volumes_of(&decoded, &source.fixture);

        for i in 0..COLUMNS {
            let expected = source.source_heightmap.heights()[i].cast_unsigned();
            let actual = volumes.heightmap()[i];
            assert_eq!(actual, expected, "{}: heightmap column {i}", source.fixture);
        }
    }
}

/// A target inside the 25-28 window, where the Overworld subchunk keys carry a +4 offset.
const TARGET_IN_OFFSET_WINDOW: u8 = 27;

#[test]
fn promotion_into_the_offset_window_reports_a_clean_promotion() {
    for source in promotable_chunks() {
        let (_records, report) = source.encode_as(TARGET_IN_OFFSET_WINDOW);

        // No 2D-biomes fixture in this corpus has a subchunk deep enough to trip the
        // offset-window depth refusal (that only happens for negative-Y worlds, which this
        // family predates) -- assert that explicitly rather than silently branching on it.
        assert_eq!(
            report.shortfall, None,
            "{}: expected a clean promotion into the offset window, got {report:?}",
            source.fixture
        );
        assert_eq!(
            report.retarget,
            RetargetOutcome::Promoted,
            "{}: {report:?}",
            source.fixture
        );
        assert_eq!(
            report.achieved, TARGET_IN_OFFSET_WINDOW,
            "{}",
            source.fixture
        );
    }
}

#[test]
fn promotion_into_the_offset_window_keys_every_subchunk_with_the_offset() {
    for source in promotable_chunks() {
        let (records, _report) = source.encode_as(TARGET_IN_OFFSET_WINDOW);

        let Terrain::SubChunks(subchunks) = source.chunk.terrain() else {
            panic!("{}: expected subchunk terrain", source.fixture);
        };
        for &index in subchunks.keys() {
            let expected_key_index =
                subchunk_index_to_key(index, TARGET_IN_OFFSET_WINDOW, source.dimension);
            let actual_key_index = records
                .iter()
                .find_map(|(key, _)| match key.data {
                    KeyVariant::SubChunk { index: key_index }
                        if key.subchunk_absolute_index(TARGET_IN_OFFSET_WINDOW) == Some(index) =>
                    {
                        Some(key_index)
                    }
                    _ => None,
                })
                .unwrap_or_else(|| {
                    panic!(
                        "{}: subchunk {index} missing after promotion",
                        source.fixture
                    )
                });
            assert_eq!(
                actual_key_index, expected_key_index,
                "{}: subchunk {index}'s key must carry the +4 offset inside the 25-28 window",
                source.fixture
            );
        }
    }
}

#[test]
fn a_chunk_promoted_into_the_offset_window_decodes_at_that_version_with_volume_biomes() {
    for source in promotable_chunks() {
        let decoded = source.promote_and_decode(TARGET_IN_OFFSET_WINDOW);

        assert_eq!(
            decoded.chunk_version(),
            TARGET_IN_OFFSET_WINDOW,
            "{}",
            source.fixture
        );
        assert!(
            matches!(decoded.biomes(), Some(ChunkBiomes::Volumes(_))),
            "{}: expected Volumes biomes after promotion into the window",
            source.fixture
        );
    }
}

/// Encodes the first chunk with terrain of the first `biomes_3d` fixture for a target squarely
/// inside the 8-24 family, below the 3D chunk's own family. Returns the chunk's own version, the
/// records and the report.
fn encode_a_3d_chunk_for_the_8_24_family() -> (u8, ChunkRecords, StructuralWriteReport) {
    let fixture = support::fixtures()
        .into_iter()
        .find(|f| f.capabilities.biomes_3d)
        .expect("at least one biomes_3d fixture");

    let (_tmp, level) = support::open_fixture_level(&fixture);
    let Some((dimension, position, chunk)) = first_chunk_with_terrain(&level) else {
        panic!("{}: no chunk with terrain found", fixture.name);
    };

    let own_version = chunk.chunk_version();
    assert!(
        own_version >= 25,
        "{}: expected a 3D-biome fixture's chunk to sit at version 25+, got {own_version}",
        fixture.name
    );

    let (records, report) = chunk
        .encode_as(position, dimension, 15)
        .unwrap_or_else(|e| panic!("{}: encode_as(15) failed: {e}", fixture.name));
    (own_version, records, report)
}

#[test]
fn a_3d_chunk_targeted_at_8_24_reports_a_different_family() {
    let (own_version, _records, report) = encode_a_3d_chunk_for_the_8_24_family();

    assert_eq!(report.requested, 15);
    assert_eq!(report.achieved, own_version, "{report:?}");
    assert_eq!(report.retarget, RetargetOutcome::Unretargeted, "{report:?}");
    assert_eq!(
        report.shortfall,
        Some(StructuralShortfall::DifferentFamily),
        "{report:?}"
    );
}

#[test]
fn a_3d_chunk_targeted_at_8_24_keeps_its_own_version_stamp() {
    let (own_version, records, _report) = encode_a_3d_chunk_for_the_8_24_family();

    let stamp = records
        .iter()
        .find(|(key, _)| key.data == KeyVariant::ChunkVersion)
        .map(|(_, bytes)| bytes[0]);
    assert_eq!(stamp, Some(own_version));
}
