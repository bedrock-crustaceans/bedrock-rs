//! The subchunk key index-byte offset (see `crates/level/src/key.rs`) against the imported
//! fixture worlds. Two independent checks:
//!
//! - `subchunk_key_matches_v9_record_index_everywhere`: every version-9 subchunk record's
//!   embedded index byte equals its key's raw index byte. No imported fixture carries a version-9
//!   record whose chunk version falls inside the offset window (25..=28), so this pins delta == 0
//!   everywhere instead of demonstrating a nonzero delta directly.
//! - The experimental caves-and-cliffs tests: `v1_17_20_caves_and_cliffs`, the one fixture whose
//!   chunk version (25) is inside the window, carries only version-8 subchunk records, which
//!   embed no index byte to compare against. The offset is inferred from the raw key index range
//!   instead: it is exactly four sections taller than its non-experimental sibling `v1_17_20`,
//!   entirely on the low end, with every raw index non-negative, while the un-offset 1.17.40
//!   experimental world (`v1_17_40_caves_and_cliffs`, chunk version 31, outside the window)
//!   stores that same extra depth as negative indices.

use crate::common as support;

use std::collections::BTreeMap;
use std::io::Cursor;

use bedrock_level::key::{Key, KeyVariant, subchunk_index_from_key};
use bedrock_shared::world::dimension::Dimension;

/// One decoded `0x2f` record: the key's raw index byte, the record's own
/// version byte, and -- only for version 9 -- the index byte embedded in
/// the record body (the byte immediately after version + layer count).
struct SubChunkRow {
    dimension: Dimension,
    key_index: i8,
    record_index: Option<i8>,
}

fn scan_subchunks(fixture_name: &str, db: &bedrock_level::db::Database) -> Vec<SubChunkRow> {
    let mut rows = Vec::new();
    let mut keys = db.keys().expect("failed to iterate database");

    for kv in &mut keys {
        let key_bytes = kv.key();
        let mut cursor = Cursor::new(key_bytes.as_ref());
        let Ok(key) = Key::deserialize(&mut cursor) else {
            continue;
        };

        if let KeyVariant::SubChunk { index } = key.data {
            let value = kv.value();
            let record_version = value.first().copied().unwrap_or(0);
            // Layout: version(1) | layer_count(1) | index(1, only version 9) | ...
            let record_index = (record_version == 9).then(|| {
                value
                    .get(2)
                    .unwrap_or_else(|| {
                        panic!(
                            "{fixture_name}: version-9 subchunk record at key index {index} is \
                         shorter than its own header (missing the embedded index byte)"
                        )
                    })
                    .cast_signed()
            });

            rows.push(SubChunkRow {
                dimension: key.dimension,
                key_index: index,
                record_index,
            });
        }
    }

    rows
}

/// Per-fixture, per-dimension key index range for version-9 subchunk
/// records ([min, max], inclusive), used to compare the raw on-disk range
/// between sibling plain/experimental worlds.
fn overworld_key_index_range(rows: &[SubChunkRow]) -> (i8, i8) {
    let indices: Vec<i8> = rows
        .iter()
        .filter(|r| r.dimension == Dimension::Overworld)
        .map(|r| r.key_index)
        .collect();
    (
        *indices.iter().min().expect("no overworld subchunks found"),
        *indices.iter().max().expect("no overworld subchunks found"),
    )
}

/// For every fixture, every version-9 subchunk record's embedded index byte must equal the raw
/// index byte on its own key. A nonzero delta would mean either the window or the conversion
/// direction is wrong. Every imported fixture's chunk version falls outside 25..=28, so every
/// delta pins to 0.
#[test]
fn subchunk_key_matches_v9_record_index_everywhere() {
    let mut any_v9_checked = false;

    for fixture in support::fixtures() {
        let (_tmp, db) = fixture.open();
        let rows = scan_subchunks(&fixture.name, &db);

        let mut mismatches: BTreeMap<i32, u32> = BTreeMap::new();
        let mut v9_count = 0u32;

        for row in &rows {
            let Some(record_index) = row.record_index else {
                continue;
            };
            v9_count += 1;
            let delta = i32::from(row.key_index) - i32::from(record_index);
            if delta != 0 {
                *mismatches.entry(delta).or_default() += 1;
            }
        }

        assert!(
            mismatches.is_empty(),
            "{}: key index disagreed with the version-9 record's embedded index \
             (delta -> count): {mismatches:?}",
            fixture.name,
        );

        if v9_count > 0 {
            any_v9_checked = true;
        }
    }

    assert!(
        any_v9_checked,
        "expected at least one fixture with version-9 subchunk records"
    );
}

/// The overworld key index ranges of the three fixtures the offset is inferred from: the plain
/// 1.17.20 world (chunk version 22, no offset), the experimental 1.17.20 world (chunk version 25,
/// the start of the offset window) and the later, un-offset experimental 1.17.40 world (chunk
/// version 31, past the window, storing real negative indices directly).
struct CavesAndCliffsRanges {
    plain_1_17_20: (i8, i8),
    experimental_1_17_20: (i8, i8),
    experimental_1_17_40: (i8, i8),
}

fn caves_and_cliffs_ranges() -> CavesAndCliffsRanges {
    let plain = support::fixture_named("v1_17_20");
    let experimental_20 = support::fixture_named("v1_17_20_caves_and_cliffs");
    let experimental_40 = support::fixture_named("v1_17_40_caves_and_cliffs");

    assert_eq!(
        plain.chunk_versions,
        vec![22],
        "test assumes v1_17_20 is chunk version 22"
    );
    assert_eq!(
        experimental_20.chunk_versions,
        vec![25],
        "test assumes v1_17_20_caves_and_cliffs is chunk version 25, the \
         start of the offset window"
    );
    assert_eq!(
        experimental_40.chunk_versions,
        vec![31],
        "test assumes v1_17_40_caves_and_cliffs is chunk version 31, past \
         the offset window"
    );

    let range_of = |fixture: &support::Fixture| {
        let (_tmp, db) = fixture.open();
        overworld_key_index_range(&scan_subchunks(&fixture.name, &db))
    };
    CavesAndCliffsRanges {
        plain_1_17_20: range_of(&plain),
        experimental_1_17_20: range_of(&experimental_20),
        experimental_1_17_40: range_of(&experimental_40),
    }
}

/// Raw, unconverted: the 1.17.20 experimental world's on-disk indices never go negative, and
/// cover exactly 4 more sections than its plain sibling, all appended below (min stays 0, max
/// grows by 4).
#[test]
fn experimental_caves_and_cliffs_stores_four_more_sections_than_its_plain_sibling() {
    let ranges = caves_and_cliffs_ranges();
    assert_eq!(ranges.plain_1_17_20, (0, 6));
    assert_eq!(ranges.experimental_1_17_20, (0, 10));
}

/// Converting the 1.17.20 experimental range through the offset (chunk version 25, Overworld)
/// reproduces the 1.17.40 experimental world's genuinely negative range exactly: the same
/// physical depth, stored two different ways on either side of the window.
#[test]
fn experimental_caves_and_cliffs_key_range_converted_through_the_offset_matches_the_unoffset_world()
{
    let ranges = caves_and_cliffs_ranges();
    let converted_range = (
        subchunk_index_from_key(ranges.experimental_1_17_20.0, 25, Dimension::Overworld),
        subchunk_index_from_key(ranges.experimental_1_17_20.1, 25, Dimension::Overworld),
    );
    assert_eq!(converted_range, ranges.experimental_1_17_40);
    assert_eq!(ranges.experimental_1_17_40, (-4, 6));
}
