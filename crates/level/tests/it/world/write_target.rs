//! Write-target selection: [`Chunk::encode_as`]'s structural retargeting against the imported
//! version-diverse fixtures (selected by [`support::fixtures`], never hardcoded), plus the
//! derived-default and family-grouping guarantees [`bedrock_level::chunk_version`] makes.

use crate::common as support;

use bedrock_level::chunk::ChunkRecords;
use bedrock_level::chunk_version::{
    DEFAULT_WRITE_VERSION, FormatProfile, KNOWN_CHUNK_VERSION_CEILING,
};
use bedrock_level::key::{KeyVariant, subchunk_index_to_key};
use bedrock_level::level::Level;
use bedrock_level::level_chunk::{
    Chunk, RetargetOutcome, StructuralShortfall, StructuralWriteReport, Terrain,
};
use bedrock_level::types::ChunkPosition;
use bedrock_shared::world::dimension::Dimension;

use super::level_api::records_by_key;

/// The window of chunk versions whose subchunk keys carry the `+4` index offset.
const TARGET_IN_OFFSET_WINDOW: u8 = 27;

/// The first chunk position in `level` (any dimension) that actually carries terrain --
/// `Terrain::SubChunks` with at least one subchunk, or `Terrain::Legacy` with a record --
/// skipping generation-progress stubs that have nothing for retargeting to move. `None` if
/// the fixture has no such chunk at all (not expected for any imported fixture, but a real
/// outcome this helper reports rather than panicking on, since a bulk-selection helper
/// should not assume every fixture's shape).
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

/// Calls `check` with the first chunk that carries terrain of every fixture (and the level it
/// came from), and requires at least one fixture to have contributed one.
fn for_each_fixture_terrain_chunk(
    mut check: impl FnMut(&support::Fixture, &Level, Dimension, ChunkPosition, &Chunk),
) {
    let mut checked = 0usize;

    for fixture in support::fixtures() {
        let (_tmp, level) = support::open_fixture_level(&fixture);
        let Some((dimension, position, chunk)) = first_chunk_with_terrain(&level) else {
            continue;
        };
        check(&fixture, &level, dimension, position, &chunk);
        checked += 1;
    }

    assert!(checked > 0, "no fixture contributed a chunk with terrain");
}

/// A target guaranteed to sit in a different chunk-version family than `family`: one past
/// the family's own ceiling when there is room (the common "modernize an old chunk" shape),
/// otherwise one below the family's floor (only the unbounded last family, `25..=255`,
/// has no room above).
fn out_of_family_target(family: std::ops::RangeInclusive<u8>) -> u8 {
    match family.end().checked_add(1) {
        Some(above) => above,
        None => family.start().saturating_sub(1),
    }
}

/// The version stamp (`0x2c`) among `records`, if there is one.
fn version_stamp(records: &ChunkRecords) -> Option<u8> {
    records
        .iter()
        .find(|(key, _)| key.data == KeyVariant::ChunkVersion)
        .map(|(_, bytes)| bytes[0])
}

/// The on-disk key index of the subchunk at absolute `index` among `records`, read under the
/// key form of chunk version `version`.
fn subchunk_key_index(records: &ChunkRecords, index: i8, version: u8) -> i8 {
    records
        .iter()
        .find_map(|(key, _)| match key.data {
            KeyVariant::SubChunk { index: key_index }
                if key.subchunk_absolute_index(version) == Some(index) =>
            {
                Some(key_index)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("subchunk {index} missing among the encoded records"))
}

#[test]
fn encode_as_at_the_own_version_reports_no_retarget_or_shortfall() {
    for_each_fixture_terrain_chunk(|fixture, _level, dimension, position, chunk| {
        let own_version = chunk.chunk_version();
        let (_records, report) = chunk
            .encode_as(position, dimension, own_version)
            .unwrap_or_else(|e| panic!("{}: encode_as(own version) failed: {e}", fixture.name));

        assert_eq!(report.requested, own_version, "{}", fixture.name);
        assert_eq!(report.achieved, own_version, "{}", fixture.name);
        assert_eq!(
            report.retarget,
            RetargetOutcome::Unretargeted,
            "{}: {report:?}",
            fixture.name
        );
        assert_eq!(report.shortfall, None, "{}: {report:?}", fixture.name);
    });
}

#[test]
fn encode_as_at_the_own_version_reproduces_the_original_records() {
    for_each_fixture_terrain_chunk(|fixture, level, dimension, position, chunk| {
        let original = ChunkRecords::read(level.raw(), position, dimension)
            .unwrap()
            .expect("position came from the level's own index");

        let (records, _report) = chunk
            .encode_as(position, dimension, chunk.chunk_version())
            .unwrap_or_else(|e| panic!("{}: encode_as(own version) failed: {e}", fixture.name));

        assert_eq!(
            records_by_key(&original),
            records_by_key(&records),
            "{}: encode_as at the chunk's own version must reproduce the original records \
             byte for byte, as Chunk::encode_at does",
            fixture.name
        );
    });
}

/// `chunk` retargeted to the newest *confirmed* version of its own family, not the family's
/// literal (possibly open-ended, up to 255) upper bound: see `KNOWN_CHUNK_VERSION_CEILING` for
/// why writing past it would be an extrapolation rather than a real target. Returns the target
/// with the encoded records and report.
fn encode_at_the_family_ceiling(
    fixture: &support::Fixture,
    chunk: &Chunk,
    position: ChunkPosition,
    dimension: Dimension,
) -> (u8, ChunkRecords, StructuralWriteReport) {
    let family = FormatProfile::version_family(chunk.chunk_version());
    let target = (*family.end()).min(KNOWN_CHUNK_VERSION_CEILING);

    let (records, report) = chunk
        .encode_as(position, dimension, target)
        .unwrap_or_else(|e| panic!("{}: encode_as(family ceiling) failed: {e}", fixture.name));
    (target, records, report)
}

#[test]
fn retargeting_to_the_family_ceiling_reports_the_achieved_version() {
    for_each_fixture_terrain_chunk(|fixture, _level, dimension, position, chunk| {
        let (target, _records, report) =
            encode_at_the_family_ceiling(fixture, chunk, position, dimension);

        assert_eq!(report.requested, target, "{}", fixture.name);
        assert_eq!(report.achieved, target, "{}: {report:?}", fixture.name);
        assert_eq!(report.shortfall, None, "{}: {report:?}", fixture.name);
        assert_eq!(
            report.retarget.moved(),
            target != chunk.chunk_version(),
            "{}: {report:?}",
            fixture.name
        );
    });
}

#[test]
fn a_chunk_retargeted_to_its_family_ceiling_decodes_to_the_same_terrain_and_biomes() {
    for_each_fixture_terrain_chunk(|fixture, _level, dimension, position, chunk| {
        let (target, records, _report) =
            encode_at_the_family_ceiling(fixture, chunk, position, dimension);

        let round_tripped = support::round_trip_through_fresh_db(&records, position, dimension);
        assert_eq!(
            round_tripped.chunk_version(),
            target,
            "{}: DecodeVersion::Found(target) expected",
            fixture.name
        );
        assert_eq!(
            round_tripped.terrain(),
            chunk.terrain(),
            "{}: terrain must be semantically identical after an in-family retarget",
            fixture.name
        );
        assert_eq!(
            round_tripped.biomes(),
            chunk.biomes(),
            "{}: biomes must be semantically identical after an in-family retarget",
            fixture.name
        );
    });
}

/// What `chunk.encode_as` did with a request for a version outside the chunk's own family.
struct CrossFamilyEncode {
    family: std::ops::RangeInclusive<u8>,
    target: u8,
    records: ChunkRecords,
    report: StructuralWriteReport,
}

/// Encodes `chunk` at a version one past its family's ceiling (or below its floor for the
/// unbounded last family), as [`out_of_family_target`] picks.
fn encode_across_families(
    fixture: &support::Fixture,
    chunk: &Chunk,
    position: ChunkPosition,
    dimension: Dimension,
) -> CrossFamilyEncode {
    let family = FormatProfile::version_family(chunk.chunk_version());
    let target = out_of_family_target(family.clone());
    assert!(
        !family.contains(&target),
        "{}: test bug, chosen target {target} is inside {family:?}",
        fixture.name
    );

    let (records, report) = chunk
        .encode_as(position, dimension, target)
        .unwrap_or_else(|e| panic!("{}: encode_as(cross-family) failed: {e}", fixture.name));
    assert_eq!(report.requested, target, "{}", fixture.name);

    CrossFamilyEncode {
        family,
        target,
        records,
        report,
    }
}

/// A chunk of the 8-24 family requested one version past its ceiling lands on 25 -- the one
/// cross-family conversion this crate actually performs: promoting 2D `0x2d` biomes to 3D
/// `0x2b` volumes. It is not a refusal: `achieved` reaches `target` directly, `shortfall` stays
/// `None`, and the biome record on disk changes kind. Every other family refuses (see
/// `a_request_outside_the_family_is_a_shortfall_clamped_to_the_family_edge`), since the reverse
/// (3D to 2D) is lossy and non-paletted/legacy-terrain conversions need a provider this crate
/// does not invoke here.
#[test]
fn a_chunk_of_family_8_to_24_requested_at_25_is_promoted_to_3d_biomes() {
    let mut promoted = 0usize;

    for_each_fixture_terrain_chunk(|fixture, _level, dimension, position, chunk| {
        let CrossFamilyEncode {
            family,
            target,
            records,
            report,
        } = encode_across_families(fixture, chunk, position, dimension);
        if family != (8..=24) {
            return;
        }

        assert_eq!(
            target, 25,
            "{}: test bug, expected the promotion target to be 25",
            fixture.name
        );
        assert_eq!(report.achieved, target, "{}: {report:?}", fixture.name);
        assert_eq!(report.shortfall, None, "{}: {report:?}", fixture.name);
        assert_eq!(
            report.retarget,
            RetargetOutcome::Promoted,
            "{}: {report:?}",
            fixture.name
        );

        assert!(
            records
                .iter()
                .any(|(key, _)| key.data == KeyVariant::Biome3d),
            "{}: a promoted chunk must carry 0x2b",
            fixture.name
        );
        assert!(
            !records
                .iter()
                .any(|(key, _)| key.data == KeyVariant::HeightMap),
            "{}: a promoted chunk must not carry 0x2d",
            fixture.name
        );
        promoted += 1;
    });

    assert!(
        promoted > 0,
        "no fixture chunk of the 8-24 family was promoted"
    );
}

/// Every family other than 8-24 refuses a cross-family request with `DifferentFamily`.
///
/// Above the family, the achieved version clamps down to the family's own ceiling. Below the
/// family, it does NOT clamp up to the family floor -- that would manufacture a version nobody
/// asked for (and, for the 25..=255 family, could silently walk the chunk into the 25-28 offset
/// window as a side effect); the chunk stays at its own current version, unretargeted. Either
/// way the achieved version is never the requested target itself, since that would overstate
/// what the write actually did.
#[test]
fn a_request_outside_the_family_is_a_shortfall_clamped_to_the_family_edge() {
    let mut refused = 0usize;

    for_each_fixture_terrain_chunk(|fixture, _level, dimension, position, chunk| {
        let CrossFamilyEncode {
            family,
            target,
            report,
            ..
        } = encode_across_families(fixture, chunk, position, dimension);
        if family == (8..=24) {
            return;
        }

        assert_eq!(
            report.shortfall,
            Some(StructuralShortfall::DifferentFamily),
            "{}: {report:?}",
            fixture.name
        );
        let expected_achieved = if target > *family.end() {
            *family.end()
        } else {
            chunk.chunk_version()
        };
        assert_eq!(
            report.achieved, expected_achieved,
            "{}: {report:?}",
            fixture.name
        );
        assert_ne!(report.achieved, target, "{}: {report:?}", fixture.name);
        // `retarget.moved()` tracks whether the stamp actually moved off the chunk's own
        // decode version -- not whether a shortfall occurred. The two usually coincide for a
        // cross-family request, but not when the chunk already sat exactly at its own
        // family's edge (clamping then reproduces its own version).
        assert_eq!(
            report.retarget.moved(),
            report.achieved != chunk.chunk_version(),
            "{}: {report:?}",
            fixture.name
        );
        refused += 1;
    });

    assert!(
        refused > 0,
        "no fixture chunk was refused a cross-family request"
    );
}

/// The `0x2c` stamp written for a cross-family request is the achieved version, never the
/// requested target (the promoted 25, or the clamped version after a refusal).
#[test]
fn a_cross_family_request_stamps_the_achieved_version() {
    for_each_fixture_terrain_chunk(|fixture, _level, dimension, position, chunk| {
        let CrossFamilyEncode {
            records, report, ..
        } = encode_across_families(fixture, chunk, position, dimension);

        assert_eq!(
            version_stamp(&records),
            Some(report.achieved),
            "{}: the 0x2c stamp must equal the achieved version, not the requested target: {report:?}",
            fixture.name
        );
    });
}

/// The first fixture chunk with a negative-Y 3D-biome version, retargeted from its own version
/// (39/40) down into the 25-28 offset window (27) and back up again.
struct OffsetWindowTrip {
    fixture_name: String,
    dimension: Dimension,
    chunk: Chunk,
    own_version: u8,
    down_records: ChunkRecords,
    down_report: StructuralWriteReport,
    down: Chunk,
    up_records: ChunkRecords,
    up_report: StructuralWriteReport,
    up: Chunk,
}

/// Picks a chunk of a real negative-Y 3D-biome fixture (preferring one with a negative subchunk
/// index, so the offset math is exercised on a real negative value) and runs it down into the
/// window and back up, decoding the written records each way.
fn retarget_a_negative_y_chunk_down_into_the_window_and_back() -> OffsetWindowTrip {
    let candidate = support::fixtures()
        .into_iter()
        .find(|f| f.capabilities.negative_y && f.chunk_versions.iter().any(|&v| v >= 39));
    let Some(fixture) = candidate else {
        panic!("no fixture with capabilities.negative_y and a chunk_version >= 39 found");
    };

    let (_tmp, level) = support::open_fixture_level(&fixture);

    let mut chosen: Option<(Dimension, ChunkPosition, Chunk)> = None;
    'search: for &dimension in level.dimensions() {
        for position in level.chunk_positions(dimension) {
            let Some(chunk) = level.chunk(dimension, position).ok().flatten() else {
                continue;
            };
            if let Terrain::SubChunks(subchunks) = chunk.terrain()
                && subchunks.keys().any(|&index| index < 0)
            {
                chosen = Some((dimension, position, chunk));
                break 'search;
            }
        }
    }
    let (dimension, position, chunk) = chosen
        .or_else(|| first_chunk_with_terrain(&level))
        .unwrap_or_else(|| panic!("{}: no chunk with terrain found", fixture.name));

    let own_version = chunk.chunk_version();
    let family = FormatProfile::version_family(own_version);
    assert!(
        family.contains(&TARGET_IN_OFFSET_WINDOW),
        "{}: chunk's own family {family:?} must contain the offset window for this to be an \
         in-family retarget",
        fixture.name
    );

    let (down_records, down_report) = chunk
        .encode_as(position, dimension, TARGET_IN_OFFSET_WINDOW)
        .unwrap_or_else(|e| panic!("{}: encode_as(27) failed: {e}", fixture.name));
    let down = support::round_trip_through_fresh_db(&down_records, position, dimension);

    let (up_records, up_report) = down
        .encode_as(position, dimension, own_version)
        .unwrap_or_else(|e| panic!("{}: encode_as(back up) failed: {e}", fixture.name));
    let up = support::round_trip_through_fresh_db(&up_records, position, dimension);

    OffsetWindowTrip {
        fixture_name: fixture.name,
        dimension,
        chunk,
        own_version,
        down_records,
        down_report,
        down,
        up_records,
        up_report,
        up,
    }
}

/// Retargeting a real negative-Y chunk from its own version (39/40) down into the 25-28 window
/// writes every subchunk key with the `+4` offset, which differs from the un-offset index.
#[test]
fn retargeting_into_the_offset_window_shifts_every_subchunk_key() {
    let trip = retarget_a_negative_y_chunk_down_into_the_window_and_back();
    let name = &trip.fixture_name;

    assert_eq!(trip.down_report.achieved, TARGET_IN_OFFSET_WINDOW);
    assert_eq!(trip.down_report.shortfall, None, "{:?}", trip.down_report);

    let Terrain::SubChunks(subchunks) = trip.chunk.terrain() else {
        panic!("{name}: expected subchunk terrain");
    };
    for &index in subchunks.keys() {
        let expected_key_index =
            subchunk_index_to_key(index, TARGET_IN_OFFSET_WINDOW, trip.dimension);
        let actual_key_index =
            subchunk_key_index(&trip.down_records, index, TARGET_IN_OFFSET_WINDOW);
        assert_eq!(
            actual_key_index, expected_key_index,
            "{name}: subchunk {index}'s key must carry the +4 offset inside the 25-28 window"
        );
        // Every real absolute index in this corpus is far from i8's extremes, so saturation
        // never makes the offset and un-offset forms coincide.
        assert_ne!(actual_key_index, index, "{name}: subchunk {index}");
    }
}

/// Retargeting the version-27 chunk back up to its own version writes every subchunk key
/// without the offset again.
#[test]
fn retargeting_out_of_the_offset_window_removes_the_key_shift() {
    let trip = retarget_a_negative_y_chunk_down_into_the_window_and_back();
    let name = &trip.fixture_name;

    assert_eq!(trip.up_report.achieved, trip.own_version);
    assert_eq!(trip.up_report.shortfall, None, "{:?}", trip.up_report);

    let Terrain::SubChunks(down_subchunks) = trip.down.terrain() else {
        panic!("{name}: expected subchunk terrain");
    };
    for &index in down_subchunks.keys() {
        let expected_key_index = subchunk_index_to_key(index, trip.own_version, trip.dimension);
        let actual_key_index = subchunk_key_index(&trip.up_records, index, trip.own_version);
        assert_eq!(
            actual_key_index, expected_key_index,
            "{name}: subchunk {index}'s key must lose the offset back outside the window"
        );
    }
}

/// Down into the window and back up again, the chunk decodes at each stop with the terrain and
/// biomes it started with.
#[test]
fn a_round_trip_through_the_offset_window_keeps_terrain_and_biomes() {
    let trip = retarget_a_negative_y_chunk_down_into_the_window_and_back();
    let name = &trip.fixture_name;

    assert_eq!(trip.down.chunk_version(), TARGET_IN_OFFSET_WINDOW);
    assert_eq!(trip.down.terrain(), trip.chunk.terrain(), "{name}");
    assert_eq!(trip.down.biomes(), trip.chunk.biomes(), "{name}");

    assert_eq!(trip.up.chunk_version(), trip.own_version);
    assert_eq!(
        trip.up.terrain(),
        trip.chunk.terrain(),
        "{name}: full round trip"
    );
    assert_eq!(
        trip.up.biomes(),
        trip.chunk.biomes(),
        "{name}: full round trip"
    );
}

/// A chunk with a subchunk deeper than the 25-28 offset window can represent (absolute index
/// below `-4`), retargeted into that window.
struct RefusedWindowRetarget {
    fixture_name: String,
    own_version: u8,
    deepest_index: i8,
    dimension: Dimension,
    records: ChunkRecords,
    report: StructuralWriteReport,
}

/// Encodes the deepest Overworld chunk of the corpus at version 27.
///
/// Selected by *scanning* `index.json`'s recorded `subchunk_height_range` for the negative-Y
/// fixture with the lowest real Overworld floor, not by fixture name or file order, so the
/// choice survives fixtures being added or removed.
fn encode_the_deepest_chunk_into_the_offset_window() -> RefusedWindowRetarget {
    let fixture = support::fixtures()
        .into_iter()
        .filter(|f| f.capabilities.negative_y)
        .min_by_key(|f| {
            f.subchunk_height_range
                .get("overworld")
                .map(|[min_y, _]| *min_y)
        })
        .expect("at least one negative_y fixture");
    let floor = fixture
        .subchunk_height_range
        .get("overworld")
        .unwrap_or_else(|| {
            panic!(
                "{}: no recorded overworld subchunk_height_range",
                fixture.name
            )
        })[0];
    let deepest_index = i8::try_from(floor.div_euclid(16))
        .unwrap_or_else(|_| panic!("{}: floor {floor} out of i8 range", fixture.name));
    assert!(
        deepest_index < bedrock_level::key::SUBCHUNK_KEY_INDEX_OFFSET_WINDOW_FLOOR,
        "{}: expected the corpus's deepest fixture to have a floor below the window's -4 \
         representable floor; got index {deepest_index} (block floor {floor}) -- if this \
         fires, no fixture in the corpus exercises the refusal these tests pin any more",
        fixture.name
    );

    let (_tmp, level) = support::open_fixture_level(&fixture);
    let mut chosen: Option<(Dimension, ChunkPosition, Chunk)> = None;
    'search: for &dimension in level.dimensions() {
        if dimension != Dimension::Overworld {
            // The offset window (and this fixture's recorded floor) only ever applies to
            // the Overworld -- see `subchunk_key_index_is_offset`.
            continue;
        }
        for position in level.chunk_positions(dimension) {
            let Some(chunk) = level.chunk(dimension, position).ok().flatten() else {
                continue;
            };
            if let Terrain::SubChunks(subchunks) = chunk.terrain()
                && subchunks.keys().next() == Some(&deepest_index)
            {
                chosen = Some((dimension, position, chunk));
                break 'search;
            }
        }
    }
    let (dimension, position, chunk) = chosen.unwrap_or_else(|| {
        panic!(
            "{}: no Overworld chunk found with a subchunk at the recorded minimum index {deepest_index}",
            fixture.name
        )
    });

    let own_version = chunk.chunk_version();
    let family = FormatProfile::version_family(own_version);
    assert!(
        family.contains(&TARGET_IN_OFFSET_WINDOW),
        "{}: expected the chunk's own family to contain the offset window",
        fixture.name
    );

    let (records, report) = chunk
        .encode_as(position, dimension, TARGET_IN_OFFSET_WINDOW)
        .unwrap_or_else(|e| panic!("{}: encode_as(27) failed: {e}", fixture.name));

    RefusedWindowRetarget {
        fixture_name: fixture.name,
        own_version,
        deepest_index,
        dimension,
        records,
        report,
    }
}

/// A chunk too deep for the 25-28 offset window refuses a retarget into it: the report names the
/// shortfall and the chunk stays at its own version, rather than silently writing a wrong,
/// sign-flipped key byte and reporting success.
#[test]
fn retargeting_into_the_offset_window_is_refused_for_a_chunk_too_deep_to_represent() {
    let refused = encode_the_deepest_chunk_into_the_offset_window();
    let name = &refused.fixture_name;
    let report = &refused.report;

    assert_eq!(report.requested, TARGET_IN_OFFSET_WINDOW, "{name}");
    assert_eq!(report.achieved, refused.own_version, "{name}: {report:?}");
    assert_eq!(
        report.retarget,
        RetargetOutcome::Unretargeted,
        "{name}: {report:?}"
    );
    assert_eq!(
        report.shortfall,
        Some(StructuralShortfall::DepthUnrepresentableInOffsetWindow),
        "{name}: {report:?}"
    );
}

/// The `0x2c` stamp of a refused offset-window retarget stays at the chunk's own version --
/// never 27, which would overstate what was actually converted.
#[test]
fn a_refused_offset_window_retarget_keeps_the_chunk_version_stamp() {
    let refused = encode_the_deepest_chunk_into_the_offset_window();

    assert_eq!(
        version_stamp(&refused.records),
        Some(refused.own_version),
        "{}: the 0x2c stamp must stay at the chunk's own version",
        refused.fixture_name
    );
}

/// The deepest subchunk's key byte of a refused offset-window retarget is exactly what the
/// chunk's own (unchanged) version produces -- never the window-shifted form the original bug
/// wrote. The un-offset form is itself negative here (an ordinary, correct negative-Y key
/// outside the window); the window-shifted form would ALSO be negative, but a different, wrong
/// value, so this checks the exact byte rather than merely its sign.
#[test]
fn a_refused_offset_window_retarget_keeps_the_deepest_subchunk_key_unshifted() {
    let refused = encode_the_deepest_chunk_into_the_offset_window();
    let name = &refused.fixture_name;

    let expected_key_index = subchunk_index_to_key(
        refused.deepest_index,
        refused.own_version,
        refused.dimension,
    );
    let window_shifted_key_index = refused.deepest_index.saturating_add(4);
    assert!(
        window_shifted_key_index < 0,
        "test sanity: expected the refused window-shifted byte to itself be negative"
    );

    let actual_key_index =
        subchunk_key_index(&refused.records, refused.deepest_index, refused.own_version);
    assert_eq!(
        actual_key_index, expected_key_index,
        "{name}: the deepest subchunk's key must reflect the achieved (unchanged) version"
    );
    assert_ne!(
        actual_key_index, window_shifted_key_index,
        "{name}: the deepest subchunk's key must not carry the refused offset-window shift"
    );
}

/// The derived write-target default is the newest chunk version this crate's profile table
/// actually confirms, not a hardcoded literal repeated here: `DEFAULT_WRITE_VERSION` and
/// `KNOWN_CHUNK_VERSION_CEILING` are two names tied together by a `const _: () = assert!`
/// beside `INTRODUCED_IN` in `chunk_version.rs`, which this checks from the public API.
#[test]
fn default_write_version_is_the_derived_newest_confirmed_version() {
    assert_eq!(DEFAULT_WRITE_VERSION, KNOWN_CHUNK_VERSION_CEILING);
}

/// A freshly opened `Level` writes at the derived default version.
#[test]
fn a_freshly_opened_level_writes_at_the_default_version() {
    let fixture = support::fixtures()
        .into_iter()
        .next()
        .expect("at least one fixture");
    let (_tmp, level) = support::open_fixture_level(&fixture);
    assert_eq!(level.write_version(), DEFAULT_WRITE_VERSION);
}
