//! `crate::hardcoded_spawn_areas` against real fixture worlds: byte-identical
//! round trips for every real `0x39` `HardcodedSpawnAreas` record the corpus
//! contains.

use crate::common as support;

use bedrock_level::error::Error;

use bedrock_level::hardcoded_spawn_areas::{
    decode_hardcoded_spawn_areas, encode_hardcoded_spawn_areas,
};
use bedrock_level::key::KeyVariant;

/// Only two fixtures in the corpus carry any `0x39` records at all: 1 in
/// `v1_17_20/caves_and_cliffs`, 31 in `v1_18`. This pins the exact counts so
/// any drift in either fixture (or the scan itself) is noticed.
#[test]
fn v1_17_20_caves_and_cliffs_has_exactly_one_hardcoded_spawn_areas_record() {
    let (_tmp, db) = support::fixture_named("v1_17_20_caves_and_cliffs").open();
    let records = support::scan_values(&db, KeyVariant::HardcodedSpawnAreas);
    assert_eq!(records.len(), 1);
}

#[test]
fn v1_18_has_exactly_thirty_one_hardcoded_spawn_areas_records() {
    let (_tmp, db) = support::fixture_named("v1_18").open();
    let records = support::scan_values(&db, KeyVariant::HardcodedSpawnAreas);
    assert_eq!(records.len(), 31);
}

/// Every real `0x39` value of the carrying fixtures, with the name of its fixture.
fn real_hardcoded_spawn_areas_records() -> Vec<(&'static str, Vec<u8>)> {
    let mut records = Vec::new();
    for fixture_name in ["v1_17_20_caves_and_cliffs", "v1_18"] {
        let (_tmp, db) = support::fixture_named(fixture_name).open();
        for bytes in support::scan_values(&db, KeyVariant::HardcodedSpawnAreas) {
            records.push((fixture_name, bytes));
        }
    }
    records
}

/// Every real `0x39` record across the corpus decodes and re-encodes
/// byte-identically.
#[test]
fn every_real_record_round_trips_byte_identically() {
    for (fixture_name, bytes) in real_hardcoded_spawn_areas_records() {
        let areas = decode_hardcoded_spawn_areas(&bytes)
            .unwrap_or_else(|e| panic!("{fixture_name}: failed to decode: {e}"));
        let re_encoded = encode_hardcoded_spawn_areas(&areas).unwrap();
        assert_eq!(
            re_encoded, bytes,
            "{fixture_name}: hardcodedSpawnAreas record did not round-trip byte-identically"
        );
    }
}

/// Every decoded value's tag byte is one of the four values actually
/// observed corpus-wide: a guard against silently accepting a byte layout
/// other than the one established.
#[test]
fn every_real_area_has_an_observed_tag_byte() {
    for (fixture_name, bytes) in real_hardcoded_spawn_areas_records() {
        for area in decode_hardcoded_spawn_areas(&bytes).unwrap() {
            assert!(
                [1, 2, 3, 5].contains(&area.tag),
                "{fixture_name}: unexpected tag byte {} -- either real data has grown a \
                 new tag value, or the decoder misaligned the record boundaries",
                area.tag
            );
        }
    }
}

/// The 32 real records (see above) hold 45 areas in all.
#[test]
fn the_real_records_hold_forty_five_areas_in_all() {
    let total: usize = real_hardcoded_spawn_areas_records()
        .iter()
        .map(|(_, bytes)| decode_hardcoded_spawn_areas(bytes).unwrap().len())
        .sum();
    assert_eq!(total, 45);
}

#[test]
fn malformed_synthetic_cases_error_never_panic() {
    assert!(matches!(
        decode_hardcoded_spawn_areas(&[]),
        Err(Error::Invalid(_))
    ));
    assert!(matches!(
        decode_hardcoded_spawn_areas(&[0x01, 0x00, 0x00, 0x00]),
        Err(Error::Invalid(_))
    ));
    assert!(matches!(
        decode_hardcoded_spawn_areas(&(-1i32).to_le_bytes()),
        Err(Error::Invalid(_))
    ));
}
