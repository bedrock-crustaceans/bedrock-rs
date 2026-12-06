//! `crate::checksums` against real fixture worlds: byte-identical round
//! trips for every real `0x3b` Checksums record the corpus contains.

use crate::common as support;

use bedrock_level::error::Error;

use bedrock_level::checksums::{decode_checksums, encode_checksums};
use bedrock_level::key::KeyVariant;

/// Exactly three fixtures in the corpus carry any `0x3b` records at all:
/// `v1_16`, `v1_17_20`, and `v1_17_20/caves_and_cliffs`; every fixture
/// past that era carries none. This pins the exact counts (700 in all) so any
/// drift in a fixture (or the scan itself) is noticed.
#[test]
fn v1_16_has_exactly_four_hundred_thirty_six_checksums_records() {
    let (_tmp, db) = support::fixture_named("v1_16").open();
    assert_eq!(support::scan_values(&db, KeyVariant::Checksums).len(), 436);
}

#[test]
fn v1_17_20_has_exactly_eighty_two_checksums_records() {
    let (_tmp, db) = support::fixture_named("v1_17_20").open();
    assert_eq!(support::scan_values(&db, KeyVariant::Checksums).len(), 82);
}

#[test]
fn v1_17_20_caves_and_cliffs_has_exactly_one_hundred_eighty_two_checksums_records() {
    let (_tmp, db) = support::fixture_named("v1_17_20_caves_and_cliffs").open();
    assert_eq!(support::scan_values(&db, KeyVariant::Checksums).len(), 182);
}

#[test]
fn no_other_fixture_carries_checksums_records() {
    for fixture in support::fixtures() {
        if CHECKSUM_FIXTURES.contains(&fixture.name.as_str()) {
            continue;
        }
        let (_tmp, db) = fixture.open();
        assert_eq!(
            support::scan_values(&db, KeyVariant::Checksums).len(),
            0,
            "{}: expected no 0x3b records outside the three known-carrying fixtures",
            fixture.name
        );
    }
}

/// The fixtures that carry `0x3b` records.
const CHECKSUM_FIXTURES: [&str; 3] = ["v1_16", "v1_17_20", "v1_17_20_caves_and_cliffs"];

/// Every real `0x3b` value of the carrying fixtures, with the name of its fixture.
fn real_checksums_records() -> Vec<(&'static str, Vec<u8>)> {
    let mut records = Vec::new();
    for fixture_name in CHECKSUM_FIXTURES {
        let (_tmp, db) = support::fixture_named(fixture_name).open();
        for bytes in support::scan_values(&db, KeyVariant::Checksums) {
            records.push((fixture_name, bytes));
        }
    }
    records
}

/// Every real `0x3b` record across the corpus decodes and re-encodes
/// byte-identically.
#[test]
fn every_real_record_round_trips_byte_identically() {
    for (fixture_name, bytes) in real_checksums_records() {
        let records = decode_checksums(&bytes)
            .unwrap_or_else(|e| panic!("{fixture_name}: failed to decode: {e}"));
        let re_encoded = encode_checksums(&records).unwrap();
        assert_eq!(
            re_encoded, bytes,
            "{fixture_name}: checksums record did not round-trip byte-identically"
        );
    }
}

/// Every decoded record's tag equals the on-disk tag byte of one of this
/// crate's own chunk-scoped record kinds, checked here against the full
/// corpus rather than only the handful of examples in the unit tests.
#[test]
fn every_real_record_tag_is_the_tag_byte_of_a_known_key_variant() {
    let known_tags: &[i16] = &[0x2b, 0x2d, 0x2f, 0x31, 0x32];
    for (fixture_name, bytes) in real_checksums_records() {
        for record in decode_checksums(&bytes).unwrap() {
            assert!(
                known_tags.contains(&record.tag),
                "{fixture_name}: unexpected checksum tag 0x{:x}",
                record.tag
            );
        }
    }
}

#[test]
fn malformed_synthetic_cases_error_never_panic() {
    assert!(matches!(decode_checksums(&[]), Err(Error::Invalid(_))));
    assert!(matches!(
        decode_checksums(&[0x01, 0x00, 0x00, 0x00]),
        Err(Error::Invalid(_))
    ));
    assert!(matches!(
        decode_checksums(&(-1i32).to_le_bytes()),
        Err(Error::Invalid(_))
    ));
}
