//! `0x2d` (heightmap + 2D biomes) decode/encode against the version-diverse imported fixtures.

use crate::common as support;

use std::io::Cursor;

use bedrock_level::error::Error;
use bedrock_level::height_map::HeightMap;
use bedrock_level::key::{Key, KeyVariant};
use bedrock_shared::world::dimension::Dimension;

/// One real `0x2d` record: where it came from and its raw bytes.
struct HeightMapRecord {
    fixture: support::Fixture,
    dimension: Dimension,
    chunk: bedrock_level::types::ChunkPosition,
    bytes: Vec<u8>,
}

/// Every `0x2d` record of every `biomes_2d` fixture, with at least one per fixture.
fn real_height_map_records() -> Vec<HeightMapRecord> {
    let fixtures: Vec<_> = support::fixtures()
        .into_iter()
        .filter(|f| f.capabilities.biomes_2d)
        .collect();
    assert!(
        fixtures.len() >= 2,
        "expected at least two biomes_2d fixtures, found {}",
        fixtures.len()
    );

    let mut records = Vec::new();
    for fixture in fixtures {
        let (_tmp, db) = fixture.open();
        let mut keys = db
            .keys()
            .unwrap_or_else(|e| panic!("{}: failed to iterate keys: {e}", fixture.name));

        let before = records.len();
        for kv in &mut keys {
            let mut key_cursor = Cursor::new(kv.key());
            let Ok(key) = Key::deserialize(&mut key_cursor) else {
                continue;
            };
            if key.data != KeyVariant::HeightMap {
                continue;
            }
            records.push(HeightMapRecord {
                fixture: fixture.clone(),
                dimension: key.dimension,
                chunk: key.chunk,
                bytes: kv.value().into(),
            });
        }
        assert!(
            records.len() > before,
            "{}: capability biomes_2d is set but no 0x2d records were found",
            fixture.name
        );
    }
    records
}

/// Every `0x2d` record decodes and re-encoding it reproduces the exact on-disk bytes.
#[test]
fn every_real_height_map_round_trips_byte_identical() {
    for record in real_height_map_records() {
        let HeightMapRecord {
            fixture,
            chunk,
            bytes,
            ..
        } = record;
        let decoded =
            HeightMap::from_disk(&mut Cursor::new(bytes.as_slice())).unwrap_or_else(|e| {
                panic!(
                    "{}: chunk {chunk:?}: failed to decode 0x2d record: {e}",
                    fixture.name
                )
            });

        let mut writer = Cursor::new(Vec::new());
        decoded.to_disk(&mut writer).unwrap_or_else(|e| {
            panic!(
                "{}: chunk {chunk:?}: failed to re-encode 0x2d record: {e}",
                fixture.name
            )
        });
        assert_eq!(
            writer.into_inner(),
            bytes,
            "{}: chunk {chunk:?}: re-encoded 0x2d record is not byte-identical",
            fixture.name
        );
    }
}

/// A heightmap value is the height of the column's topmost solid block (or the dimension floor
/// for an empty column), so it falls within the block range the fixture's subchunks span, with
/// one block of slack below the floor for an all-air column.
#[test]
fn every_real_height_map_value_lies_within_the_dimensions_subchunk_range() {
    for record in real_height_map_records() {
        // The fixture index keys its ranges by dimension name. No vanilla fixture carries an
        // add-on dimension (`keys::dimension_widening`), so the other arm is never exercised.
        let dim_name = match record.dimension {
            Dimension::Overworld => "overworld".to_string(),
            Dimension::Nether => "nether".to_string(),
            Dimension::End => "end".to_string(),
            Dimension::Undefined => "undefined".to_string(),
            Dimension::Other(id) => format!("dimension {id}"),
        };
        let decoded = HeightMap::from_disk(&mut Cursor::new(record.bytes.as_slice()))
            .unwrap_or_else(|e| {
                panic!("{}: failed to decode 0x2d record: {e}", record.fixture.name)
            });

        let Some([min, max]) = record.fixture.subchunk_height_range.get(&dim_name) else {
            continue;
        };
        for &h in decoded.heights() {
            let h = i32::from(h);
            assert!(
                h >= *min - 1 && h <= *max,
                "{}: chunk {:?}: heightmap value {h} outside dimension range {min}-1..={max}",
                record.fixture.name,
                record.chunk
            );
        }
    }
}

/// A record whose length isn't the fixed 768 bytes is a decode error, not a panic.
#[test]
fn a_wrong_length_height_map_record_is_refused() {
    for length in [0, 767, 769] {
        let bytes = vec![0u8; length];
        let result = HeightMap::from_disk(&mut Cursor::new(bytes.as_slice()));
        assert!(
            matches!(result, Err(Error::Invalid(_))),
            "a {length}-byte record: {result:?}"
        );
    }
}
