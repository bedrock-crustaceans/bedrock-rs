//! The level layer (`Level`, `Chunk`, `DimensionRef`) against the imported version-diverse
//! fixtures: the dimensions, chunk positions and bounds it reports, chunk decoding, the byte-exact
//! read-encode-write round trip, `put_chunk` and `remove_chunk`, and `save`, including the
//! read-only refusals. The lower-level `Database`/`ChunkRecords`/`Key` tests live in the other
//! modules.

use crate::common as support;

use std::collections::{HashMap, HashSet};
use std::io::Cursor;
use std::path::PathBuf;

use bedrock_level::Greedy;
use bedrock_level::biome::Biomes3d;
use bedrock_level::chunk::ChunkRecords;
use bedrock_level::db::Database;
use bedrock_level::error::Error;
use bedrock_level::key::{Key, KeyVariant};
use bedrock_level::level::Level;
use bedrock_level::level_chunk::{Chunk, ChunkBlockPosition, Terrain};
use bedrock_level::settings::LevelSettings;
use bedrock_level::types::{BlockPosition, ChunkPosition};
use bedrock_shared::world::dimension::Dimension;

use super::height_range::known_observed_exceeds_nominal;

/// Maps `index.json`'s lowercase dimension-name strings to `Dimension`.
/// Kept separate from any mapping inside `bedrock_level` itself so the
/// dimension checks below are not simply comparing the crate against its
/// own internal table.
fn dimension_from_fixture_name(name: &str) -> Option<Dimension> {
    match name {
        "overworld" => Some(Dimension::Overworld),
        "nether" => Some(Dimension::Nether),
        "end" => Some(Dimension::End),
        _ => None,
    }
}

/// A from-scratch key scan, independent of `Level::open`'s own index-building
/// scan, so the position-index checks below are cross-checked against
/// something other than the code under test.
fn scan_positions_independently(db: &Database) -> HashMap<Dimension, HashSet<ChunkPosition>> {
    let mut out: HashMap<Dimension, HashSet<ChunkPosition>> = HashMap::new();
    let mut keys = db.keys().expect("failed to iterate keys");
    for kv in &mut keys {
        let mut cursor = Cursor::new(kv.key());
        let Ok(key) = Key::deserialize(&mut cursor) else {
            continue;
        };
        if !key.data.is_chunk_scoped() {
            continue;
        }
        out.entry(key.dimension).or_default().insert(key.chunk);
    }
    out
}

/// Every record of `records` as its key kind and bytes.
pub(super) fn records_by_key(records: &ChunkRecords) -> HashMap<KeyVariant, Vec<u8>> {
    records
        .iter()
        .map(|(key, bytes)| (key.data, bytes.to_vec()))
        .collect()
}

/// Unpacks the fixture `name` and returns the directory that holds it with the path of its world.
fn unpack_world(name: &str) -> (tempfile::TempDir, PathBuf) {
    let tmp = support::unpack_fixture(&support::fixture_named(name));
    let world_path = support::world_dir(&tmp);
    (tmp, world_path)
}

/// Every fixture opens through `Level::open`, and the dimensions it reports
/// are a superset of what `index.json`'s independently recorded dimension
/// list names (a superset, not an exact match, because `Level::dimensions`
/// also unions in dimensions the metadata dictionary names, which
/// `index.json`'s `dimensions` field, built from a plain key scan, does not
/// account for).
#[test]
fn every_fixture_level_reports_at_least_the_indexed_dimensions() {
    let fixtures = support::fixtures();
    assert!(!fixtures.is_empty());

    for fixture in fixtures {
        let (_tmp, level) = support::open_fixture_level(&fixture);

        let expected: HashSet<Dimension> = fixture
            .dimensions
            .iter()
            .filter_map(|d| dimension_from_fixture_name(d))
            .collect();
        let actual: HashSet<Dimension> = level.dimensions().iter().copied().collect();

        assert!(
            !actual.is_empty(),
            "{}: Level::dimensions reported nothing",
            fixture.name
        );
        assert!(
            expected.is_subset(&actual),
            "{}: index dimensions {expected:?} not all present in Level::dimensions {actual:?}",
            fixture.name
        );
    }
}

/// `Level::chunk_positions` matches an independent key scan exactly, for
/// every dimension of every fixture -- not just non-empty, but the same
/// set, guarding against a vacuous pass where both sides happened to be
/// empty for the same wrong reason.
#[test]
fn chunk_positions_match_an_independent_scan() {
    let mut total_checked = 0usize;

    for fixture in support::fixtures() {
        let (_tmp, level) = support::open_fixture_level(&fixture);
        let independent = scan_positions_independently(level.raw());

        for &dimension in level.dimensions() {
            let from_level: HashSet<ChunkPosition> = level.chunk_positions(dimension).collect();
            let from_scan = independent.get(&dimension).cloned().unwrap_or_default();
            assert_eq!(
                from_level, from_scan,
                "{}: dimension {dimension:?} chunk-position mismatch against an independent scan",
                fixture.name
            );
            total_checked += from_level.len();
        }
    }

    assert!(
        total_checked > 0,
        "no chunk positions were checked across any fixture"
    );
}

/// The first 20 chunks of `Level::chunks` for each dimension of every fixture decode without
/// error, carry the position and dimension they were read for, and are positions
/// `Level::chunk_positions` knows.
///
/// Bounded rather than exhaustive: `Level::chunks(dim).take(N)` pays for one database scan and
/// decodes only the first `N` groups it materialized. [`chunk_positions_match_an_independent_scan`]
/// already establishes that every indexed position exists on disk; this adds that decoding one
/// succeeds.
#[test]
fn every_chunk_decodes_without_error() {
    const SAMPLE_PER_DIMENSION: usize = 20;
    let mut total_decoded = 0usize;

    for fixture in support::fixtures() {
        let (_tmp, level) = support::open_fixture_level(&fixture);

        for &dimension in level.dimensions() {
            let has_positions = level.chunk_positions(dimension).next().is_some();

            let sample: Vec<(ChunkPosition, Chunk)> = level
                .chunks(dimension)
                .unwrap_or_else(|e| panic!("{}: chunks({dimension:?}) failed: {e}", fixture.name))
                .take(SAMPLE_PER_DIMENSION)
                .collect::<Result<Vec<_>, _>>()
                .unwrap_or_else(|e| {
                    panic!(
                        "{}: chunks({dimension:?}) yielded an error: {e}",
                        fixture.name
                    )
                });

            assert!(
                !has_positions || !sample.is_empty(),
                "{}: chunks({dimension:?}) yielded nothing where chunk_positions had entries",
                fixture.name
            );
            for (position, chunk) in &sample {
                assert_eq!(chunk.position(), *position);
                assert_eq!(chunk.dimension(), dimension);
                assert!(
                    level.chunk_positions(dimension).any(|p| p == *position),
                    "{}: chunks({dimension:?}) yielded {position:?}, which chunk_positions does not know about",
                    fixture.name
                );
            }

            total_decoded += sample.len();
        }
    }

    assert!(total_decoded > 0, "decoded zero chunks across all fixtures");
}

/// `Level::chunk` decodes the first indexed position of each dimension of every fixture, and the
/// chunk carries that position and dimension. One position per dimension, because each
/// `Level::chunk` call costs a full database scan (see `ChunkRecords::read`).
#[test]
fn chunk_by_position_decodes_the_first_chunk_of_each_dimension() {
    let mut decoded = 0usize;

    for fixture in support::fixtures() {
        let (_tmp, level) = support::open_fixture_level(&fixture);

        for &dimension in level.dimensions() {
            let Some(position) = level.chunk_positions(dimension).next() else {
                continue;
            };
            let chunk = level
                .chunk(dimension, position)
                .unwrap_or_else(|e| {
                    panic!(
                        "{}: chunk({dimension:?}, {position:?}) errored: {e}",
                        fixture.name
                    )
                })
                .unwrap_or_else(|| {
                    panic!(
                        "{}: chunk({dimension:?}, {position:?}) unexpectedly absent",
                        fixture.name
                    )
                });
            assert_eq!(chunk.position(), position);
            assert_eq!(chunk.dimension(), dimension);
            decoded += 1;
        }
    }

    assert!(decoded > 0, "decoded zero chunks across all fixtures");
}

/// The problems between the records a chunk was read as and the records it was read back as
/// after a round trip through a fresh database; empty when they agree.
///
/// A `Biome3d` record is the one exception to strict byte identity (a packed-word padding-bit
/// finding, see `biomes::biomes_3d_corpus::decodes_and_round_trips_every_record`): its bytes may
/// differ as long as both decode to the same value.
fn round_trip_differences(
    original: &HashMap<KeyVariant, Vec<u8>>,
    round_tripped: &HashMap<KeyVariant, Vec<u8>>,
) -> Vec<String> {
    let mut problems = Vec::new();
    for (key, bytes) in original {
        match round_tripped.get(key) {
            None => problems.push(format!("{key:?}: present originally, missing after round trip")),
            Some(rt) if rt != bytes && *key == KeyVariant::Biome3d => {
                let original_decoded =
                    Biomes3d::from_disk::<Greedy, _>(&mut Cursor::new(bytes.as_slice()));
                let round_tripped_decoded =
                    Biomes3d::from_disk::<Greedy, _>(&mut Cursor::new(rt.as_slice()));
                if !matches!(
                    (&original_decoded, &round_tripped_decoded),
                    (Ok(a), Ok(b)) if a == b
                ) {
                    problems.push(format!(
                        "{key:?}: byte mismatch that also decodes differently (or fails to decode)"
                    ));
                }
            }
            Some(rt) if rt != bytes => problems.push(format!(
                "{key:?}: {} bytes originally, {} bytes after round trip (first differing byte at {:?})",
                bytes.len(),
                rt.len(),
                bytes.iter().zip(rt.iter()).position(|(a, b)| a != b)
            )),
            _ => {}
        }
    }
    for key in round_tripped.keys() {
        if !original.contains_key(key) {
            problems.push(format!(
                "{key:?}: absent originally, present after round trip"
            ));
        }
    }
    problems
}

/// Reading a chunk, encoding it unmodified, and writing it into a *fresh*
/// database reproduces every record byte for byte, apart from the `Biome3d`
/// padding bits (see [`round_trip_differences`]). Checked for one chunk per
/// fixture (the first position in its first dimension): the per-record round
/// trips are pinned exhaustively in the `subchunk` and `biomes` modules, so this is
/// about the level layer's own plumbing (`Chunk::decode` and `Chunk::encode`).
///
/// Calls [`Chunk::encode`] and [`ChunkRecords::write`] directly rather than
/// `Level::put_chunk`: the fresh database holds nothing at `position`, so
/// `put_chunk` would take the same-coordinates fast path, and going around it
/// keeps the coverage exact. `put_chunk_can_introduce_a_brand_new_chunk` and
/// `put_chunk_at_another_position_leaves_exactly_the_encoded_records` cover
/// `put_chunk` itself.
#[test]
fn read_encode_write_round_trip_preserves_records_byte_for_byte() {
    let mut checked = 0usize;

    for fixture in support::fixtures() {
        let (_tmp, level) = support::open_fixture_level(&fixture);

        let Some(&dimension) = level.dimensions().first() else {
            continue;
        };
        let Some(position) = level.chunk_positions(dimension).next() else {
            continue;
        };

        let original = ChunkRecords::read(level.raw(), position, dimension)
            .unwrap()
            .expect("position came from the level's own index");
        let chunk = level
            .chunk(dimension, position)
            .unwrap()
            .expect("position came from the level's own index");

        let (_fresh_dir, fresh_db) = support::open_fresh_db();

        chunk
            .encode()
            .unwrap_or_else(|e| panic!("{}: Chunk::encode failed: {e}", fixture.name))
            .write(&fresh_db)
            .unwrap_or_else(|e| panic!("{}: writing the encoded chunk failed: {e}", fixture.name));

        let round_tripped = ChunkRecords::read(&fresh_db, position, dimension)
            .unwrap()
            .unwrap_or_else(|| panic!("{}: round-tripped chunk is missing entirely", fixture.name));

        let problems =
            round_trip_differences(&records_by_key(&original), &records_by_key(&round_tripped));
        assert!(
            problems.is_empty(),
            "{}: chunk {position:?}/{dimension:?} did not round-trip byte-identically through a fresh database:\n{}",
            fixture.name,
            problems.join("\n")
        );
        checked += 1;
    }

    assert!(checked > 0, "round-trip check ran against zero fixtures");
}

/// `Chunk::block`'s whole-column position math resolves to the same entry
/// as scanning the owning subchunk's layer 0 directly -- a known block at a
/// known (derived, not hardcoded) position, across several populated
/// subchunks so the check is not vacuous.
#[test]
fn block_accessor_matches_a_direct_subchunk_scan() {
    let fixture = support::fixture_named("v1_18_superflat");
    let (_tmp, level) = support::open_fixture_level(&fixture);
    let dimension = Dimension::Overworld;

    let mut checked = 0usize;
    'positions: for position in level.chunk_positions(dimension) {
        let chunk = level.chunk(dimension, position).unwrap().unwrap();
        let Terrain::SubChunks(subchunks) = chunk.terrain() else {
            continue;
        };
        for (&index, subchunk) in subchunks {
            let Some(layer) = subchunk.get_layer(0) else {
                continue;
            };
            if layer.is_empty() {
                continue;
            }
            let expected = layer.get(BlockPosition(0, 0, 0));
            let y = i32::from(index) * 16;
            let actual = chunk.block(ChunkBlockPosition::new(0, y, 0));
            assert_eq!(
                actual, expected,
                "{}: chunk {position:?} block() disagreed with a direct layer scan at y={y}",
                fixture.name
            );
            checked += 1;
            if checked >= 5 {
                break 'positions;
            }
        }
    }

    assert!(
        checked > 0,
        "no populated subchunk layer found to spot-check block() against"
    );
}

/// `Level::bounds` resolves to a range containing every subchunk the
/// fixture's index actually observed on disk, for every dimension the
/// index recorded a range for -- except the one documented exception (see
/// `world::height_range::known_observed_exceeds_nominal`), where it must
/// *not* contain it, so a fix that quietly widened the exception away would
/// also be caught here.
#[test]
fn bounds_contains_the_recorded_subchunk_range() {
    let mut checked = 0usize;

    for fixture in support::fixtures() {
        let (_tmp, level) = support::open_fixture_level(&fixture);

        for (dim_name, [min, max]) in &fixture.subchunk_height_range {
            let Some(dimension) = dimension_from_fixture_name(dim_name) else {
                continue;
            };
            let bounds = level
                .bounds(dimension)
                .unwrap_or_else(|| panic!("{}: bounds({dimension:?}) is None", fixture.name));
            let contains = bounds.min <= *min && *max <= bounds.max;

            if known_observed_exceeds_nominal(&fixture.name, dimension) {
                assert!(
                    !contains,
                    "{}: {dimension:?} observed range no longer exceeds resolved bounds -- \
                     update known_observed_exceeds_nominal",
                    fixture.name
                );
            } else {
                assert!(
                    contains,
                    "{}: resolved bounds {}..{} do not contain the observed subchunk range {min}..{max} for {dim_name}",
                    fixture.name, bounds.min, bounds.max
                );
            }
            checked += 1;
        }
    }

    assert!(checked > 0, "bounds check ran against zero dimensions");
}

/// `DimensionRef` is a pure convenience over the id-parameter API: every
/// call it offers must agree exactly with the matching `Level` method.
#[test]
fn dimension_ref_matches_the_id_parameter_api() {
    let mut checked = 0usize;

    for fixture in support::fixtures() {
        let (_tmp, level) = support::open_fixture_level(&fixture);

        for &dimension in level.dimensions() {
            let view = level.dimension(dimension);
            assert_eq!(view.dimension(), dimension);
            assert_eq!(view.bounds(), level.bounds(dimension));

            let via_ref: Vec<ChunkPosition> = view.chunk_positions().collect();
            let via_id: Vec<ChunkPosition> = level.chunk_positions(dimension).collect();
            assert_eq!(
                via_ref, via_id,
                "{}: DimensionRef::chunk_positions diverges from Level::chunk_positions for {dimension:?}",
                fixture.name
            );

            if let Some(position) = via_id.first().copied() {
                let via_ref_chunk = view.chunk(position).unwrap();
                let via_id_chunk = level.chunk(dimension, position).unwrap();
                assert_eq!(via_ref_chunk.is_some(), via_id_chunk.is_some());
                assert_eq!(
                    via_ref_chunk.as_ref().map(Chunk::position),
                    via_id_chunk.as_ref().map(Chunk::position),
                );
            }
            checked += 1;
        }
    }

    assert!(
        checked > 0,
        "DimensionRef parity check ran against zero dimensions"
    );
}

/// `Level::put_chunk` can place a chunk that never existed on disk
/// (`Chunk::new`) at a position the level had nothing at before, updating
/// the position index.
#[test]
fn put_chunk_can_introduce_a_brand_new_chunk() {
    let (_tmp, world_path) = unpack_world("v1_18_superflat");
    let mut level = Level::open_rw(&world_path).unwrap();

    let dimension = Dimension::Overworld;
    let new_position = ChunkPosition(100_000, 100_000);
    assert!(level.chunk(dimension, new_position).unwrap().is_none());
    assert!(!level.chunk_positions(dimension).any(|p| p == new_position));

    let chunk = Chunk::new(new_position, dimension, level.write_version());
    let _report = level.put_chunk(dimension, new_position, &chunk).unwrap();

    assert!(level.chunk_positions(dimension).any(|p| p == new_position));
    let read_back = level.chunk(dimension, new_position).unwrap();
    assert!(read_back.is_some());
}

/// What [`move_a_chunk_onto_a_differing_occupied_position`] leaves behind.
struct MovedChunk {
    _tmp: tempfile::TempDir,
    level: Level,
    dimension: Dimension,
    source_position: ChunkPosition,
    target_position: ChunkPosition,
    /// The records `chunk.encode_at(target_position, dimension)` produces for the moved chunk.
    expected_after: HashMap<KeyVariant, Vec<u8>>,
    /// The kinds of record the target position held before the move.
    target_before_keys: HashSet<KeyVariant>,
}

/// Moves the first chunk of `v1_18_updated_superflat`'s Overworld, with `Level::put_chunk_at`,
/// onto another real position whose records differ from what the moved chunk encodes to there,
/// so there is something stale to clear.
///
/// The move is pinned at the chunk's own version: the expected records come from `encode_at`
/// (no retargeting), while `put_chunk`'s default (the level's write version) would diverge from
/// that on purpose.
fn move_a_chunk_onto_a_differing_occupied_position() -> MovedChunk {
    let (tmp, world_path) = unpack_world("v1_18_updated_superflat");
    let mut level = Level::open_rw(&world_path).unwrap();
    let dimension = Dimension::Overworld;

    let positions: Vec<ChunkPosition> = level.chunk_positions(dimension).collect();
    assert!(
        positions.len() >= 2,
        "need at least two real chunks to exercise a cross-position move"
    );
    let source_position = positions[0];
    let source_chunk = level.chunk(dimension, source_position).unwrap().unwrap();

    let mut chosen: Option<(ChunkPosition, ChunkRecords, HashMap<KeyVariant, Vec<u8>>)> = None;
    for &candidate in &positions[1..] {
        let expected = records_by_key(&source_chunk.encode_at(candidate, dimension).unwrap());
        let existing = ChunkRecords::read(level.raw(), candidate, dimension)
            .unwrap()
            .expect("candidate came from the level's own index");
        if records_by_key(&existing) != expected {
            chosen = Some((candidate, existing, expected));
            break;
        }
    }
    let (target_position, target_before, expected_after) = chosen.unwrap_or_else(|| {
        panic!(
            "no target among {} candidate positions differs from the moved chunk -- \
             fixture lacks the variety this test needs",
            positions.len() - 1
        )
    });
    let target_before_keys: HashSet<KeyVariant> =
        target_before.iter().map(|(k, _)| k.data).collect();

    let _report = level
        .put_chunk_at(
            dimension,
            target_position,
            &source_chunk,
            source_chunk.chunk_version(),
        )
        .unwrap();

    MovedChunk {
        _tmp: tmp,
        level,
        dimension,
        source_position,
        target_position,
        expected_after,
        target_before_keys,
    }
}

/// `Level::put_chunk_at` writing a chunk to a position *different* from its own, where that
/// target position already holds different real content, leaves the target byte-exact to what a
/// direct `chunk.encode_at(target, dim)` would produce, and every record kind the target had
/// that the moved chunk's encode does not cover is gone, not merely changed. This is the
/// cross-position path that `read_encode_write_round_trip_preserves_records_byte_for_byte`
/// cannot exercise (its fresh database has nothing at the target to clear). The one case the
/// guarantee does not cover, a chunk from a *different* `Level` moved to coordinates this level
/// already occupies, is documented on `Level::put_chunk`.
#[test]
fn put_chunk_at_another_position_leaves_exactly_the_encoded_records() {
    let moved = move_a_chunk_onto_a_differing_occupied_position();

    let actual_after =
        ChunkRecords::read(moved.level.raw(), moved.target_position, moved.dimension)
            .unwrap()
            .expect("target position still exists after the move");
    let actual_after_map = records_by_key(&actual_after);

    assert_eq!(
        actual_after_map, moved.expected_after,
        "put_chunk's result at the target position does not match a direct encode_at"
    );

    let expected_after_keys: HashSet<KeyVariant> = moved.expected_after.keys().copied().collect();
    for stale_key in moved.target_before_keys.difference(&expected_after_keys) {
        assert!(
            !actual_after_map.contains_key(stale_key),
            "stale record {stale_key:?} survived the move to {:?}",
            moved.target_position
        );
    }
}

/// The source position is untouched by `Level::put_chunk_at` writing the chunk to a different
/// position.
#[test]
fn put_chunk_at_another_position_leaves_the_source_chunk_in_place() {
    let moved = move_a_chunk_onto_a_differing_occupied_position();

    let source_still_there = moved
        .level
        .chunk(moved.dimension, moved.source_position)
        .unwrap();
    assert_eq!(
        source_still_there.map(|c| c.position()),
        Some(moved.source_position)
    );
}

/// Renames `v1_18_superflat`'s world through `Level::set_name` on an `open_rw` handle, saves it,
/// and closes the handle (`rusty-leveldb` holds an exclusive lock on `db/` for as long as any
/// handle on it is alive, so a test that reopens the world needs the first handle gone).
fn rename_and_save(new_name: &str) -> (tempfile::TempDir, PathBuf) {
    let (tmp, world_path) = unpack_world("v1_18_superflat");

    let mut level = Level::open_rw(&world_path).unwrap();
    assert_ne!(level.name(), new_name);
    level.set_name(new_name);
    level.save().unwrap_or_else(|e| panic!("save failed: {e}"));
    drop(level);

    (tmp, world_path)
}

/// `Level::save` on an `open_rw` handle rewrites `level.dat` after `Level::set_name`: it decodes
/// strictly and carries the new name.
#[test]
fn save_writes_the_new_name_to_level_dat() {
    let (_tmp, world_path) = rename_and_save("a renamed test world");

    let level_dat = std::fs::read(world_path.join("level.dat")).expect("level.dat written");
    let settings = LevelSettings::read(level_dat.as_slice())
        .expect("freshly saved level.dat decodes strictly");
    assert_eq!(settings.level_name, "a renamed test world");
}

/// `Level::save` on an `open_rw` handle rewrites `levelname.txt` after `Level::set_name`:
/// exactly the new name, plain text, nothing else.
#[test]
fn save_writes_the_new_name_to_levelname_txt() {
    let (_tmp, world_path) = rename_and_save("a renamed test world");

    let levelname =
        std::fs::read_to_string(world_path.join("levelname.txt")).expect("levelname.txt written");
    assert_eq!(levelname, "a renamed test world");
}

/// Reopening through `Level::open` sees the rename: `save` reached disk, not just the in-memory
/// settings of the handle that made it.
#[test]
fn a_saved_name_is_seen_after_reopening() {
    let (_tmp, world_path) = rename_and_save("a renamed test world");

    let reopened = Level::open(&world_path).unwrap();
    assert_eq!(reopened.name(), "a renamed test world");
}

/// `Level::save` on an `open` (read-only) handle is refused rather than silently doing nothing,
/// and leaves `level.dat` untouched and `levelname.txt` uncreated.
#[test]
fn save_on_read_only_handle_errors_and_does_not_write() {
    let (_tmp, world_path) = unpack_world("v1_18_superflat");

    let before = std::fs::read(world_path.join("level.dat")).unwrap();
    let levelname_existed_before = world_path.join("levelname.txt").exists();

    let mut level = Level::open(&world_path).unwrap();
    level.set_name("should never reach disk");
    let result = level.save();
    assert!(
        matches!(result, Err(Error::Invalid(_))),
        "save on a read-only handle should be refused: {result:?}"
    );

    let after = std::fs::read(world_path.join("level.dat")).unwrap();
    assert_eq!(before, after, "read-only save must not modify level.dat");
    assert_eq!(
        world_path.join("levelname.txt").exists(),
        levelname_existed_before,
        "read-only save must not create levelname.txt"
    );
}

/// `Level::put_chunk` on an `open` (read-only) handle is refused rather than writing straight
/// through to `db/`, and the chunk is neither readable nor in the position index afterwards.
#[test]
fn put_chunk_on_read_only_handle_errors_and_does_not_write() {
    let (_tmp, world_path) = unpack_world("v1_18_superflat");

    let mut level = Level::open(&world_path).unwrap();
    let dimension = Dimension::Overworld;
    let new_position = ChunkPosition(100_000, 100_000);
    assert!(level.chunk(dimension, new_position).unwrap().is_none());

    let chunk = Chunk::new(new_position, dimension, level.write_version());
    let result = level.put_chunk(dimension, new_position, &chunk);
    assert!(
        matches!(result, Err(Error::Invalid(_))),
        "put_chunk on a read-only handle should be refused: {result:?}"
    );

    assert!(
        level.chunk(dimension, new_position).unwrap().is_none(),
        "read-only put_chunk must not write the chunk"
    );
    assert!(
        !level.chunk_positions(dimension).any(|p| p == new_position),
        "read-only put_chunk must not update the position index"
    );
}

/// `Level::remove_chunk` on an `open` (read-only) handle is refused rather than deleting
/// anything from `db/`, and the chunk stays readable and in the position index.
#[test]
fn remove_chunk_on_read_only_handle_errors_and_does_not_remove() {
    let (_tmp, world_path) = unpack_world("v1_18_superflat");

    let mut level = Level::open(&world_path).unwrap();
    let dimension = Dimension::Overworld;
    let position = level
        .chunk_positions(dimension)
        .next()
        .expect("v1_18_superflat has at least one overworld chunk");
    assert!(level.chunk(dimension, position).unwrap().is_some());

    let result = level.remove_chunk(dimension, position);
    assert!(
        matches!(result, Err(Error::Invalid(_))),
        "remove_chunk on a read-only handle should be refused: {result:?}"
    );

    assert!(
        level.chunk(dimension, position).unwrap().is_some(),
        "read-only remove_chunk must not delete the chunk"
    );
    assert!(
        level.chunk_positions(dimension).any(|p| p == position),
        "read-only remove_chunk must not update the position index"
    );
}

/// The position of the malformed chunk [`level_with_a_malformed_chunk`] plants.
const MALFORMED_CHUNK_POSITION: ChunkPosition = ChunkPosition(424_242, 424_242);

/// `v1_18_superflat` opened read-only after a `0x30` `LegacyTerrain` record too short to hold the
/// established 49,152-byte column was written at [`MALFORMED_CHUNK_POSITION`]: `Chunk::decode`
/// cannot decode it at all. Fixtures carry no malformed chunks (they are all game-written data),
/// so this goes in through a raw `db/` write and a fresh position-index scan (`Level::open`),
/// not through any public chunk-writing API.
fn level_with_a_malformed_chunk() -> (tempfile::TempDir, Level) {
    let (tmp, world_path) = unpack_world("v1_18_superflat");
    let dimension = Dimension::Overworld;

    {
        let level = Level::open_rw(&world_path).unwrap();
        assert!(
            level
                .chunk(dimension, MALFORMED_CHUNK_POSITION)
                .unwrap()
                .is_none(),
            "the malformed position must not collide with a real chunk from the fixture"
        );

        let bad_key = Key {
            chunk: MALFORMED_CHUNK_POSITION,
            dimension,
            data: KeyVariant::LegacyTerrain,
        };
        let mut key_bytes = Vec::new();
        bad_key.serialize(&mut key_bytes).unwrap();
        // Far short of the established length: `LegacyTerrain::from_disk` errors reading the
        // id array before it gets anywhere near the tail.
        level.raw().insert(&key_bytes, [0u8; 4]).unwrap();
        // The position index is only built at open time, and the exclusive lock on `db/` is
        // held until this handle drops, so a fresh handle must pick up the new key.
    }

    let level = Level::open(&world_path).unwrap();
    assert!(
        level
            .chunk_positions(dimension)
            .any(|p| p == MALFORMED_CHUNK_POSITION),
        "the malformed record should surface through the position index like any other"
    );
    (tmp, level)
}

/// `Level::chunks`' per-item error names the chunk that failed: `ChunkError` carries the
/// position and dimension alongside the underlying decode error, only that one chunk fails, and
/// the fixture's real chunks still decode.
#[test]
fn chunks_bulk_error_names_the_failing_chunk_position_and_dimension() {
    let (_tmp, level) = level_with_a_malformed_chunk();
    let dimension = Dimension::Overworld;

    let mut ok_count = 0;
    let mut bad_error = None;
    for result in level.chunks(dimension).unwrap() {
        match result {
            Ok((position, _)) => {
                assert_ne!(
                    position, MALFORMED_CHUNK_POSITION,
                    "the malformed record must not decode successfully"
                );
                ok_count += 1;
            }
            Err(err) => {
                assert!(
                    bad_error.is_none(),
                    "only the one malformed chunk should fail to decode"
                );
                bad_error = Some(err);
            }
        }
    }

    assert!(
        ok_count > 0,
        "the fixture's real chunks should still decode"
    );
    let err = bad_error.expect("the malformed chunk should surface as an Err");
    assert_eq!(err.position, MALFORMED_CHUNK_POSITION);
    assert_eq!(err.dimension, dimension);
}

/// The `Display` text of `Level::chunks`' per-item `ChunkError` names the failing position: this
/// pins the message text itself.
#[test]
fn chunks_bulk_error_display_names_the_failing_position() {
    let (_tmp, level) = level_with_a_malformed_chunk();

    let err = level
        .chunks(Dimension::Overworld)
        .unwrap()
        .find_map(Result::err)
        .expect("the malformed chunk should surface as an Err");
    let message = err.to_string();
    assert!(
        message.contains("424242"),
        "ChunkError's Display should name the failing position: {message}"
    );
}
