//! `crate::border_blocks` against real fixture worlds: byte-identical
//! round trips for every real `0x38` `BorderBlocks` record the corpus
//! contains, plus the malformed synthetic cases.

use crate::common as support;

use bedrock_level::error::Error;

use bedrock_level::border_blocks::{decode_border_blocks, encode_border_blocks};
use bedrock_level::key::KeyVariant;

/// Only two fixtures in the corpus carry any `0x38` records at all: 9 in
/// `v1_18_30`, 2 in `v1_19_30`. This pins the exact counts so any drift in
/// either fixture (or the scan itself) is noticed.
#[test]
fn v1_18_30_has_exactly_nine_border_blocks_records() {
    let (_tmp, db) = support::fixture_named("v1_18_30").open();
    let records = support::scan_values(&db, KeyVariant::BorderBlocks);
    assert_eq!(records.len(), 9);
}

#[test]
fn v1_19_30_has_exactly_two_border_blocks_records() {
    let (_tmp, db) = support::fixture_named("v1_19_30").open();
    let records = support::scan_values(&db, KeyVariant::BorderBlocks);
    assert_eq!(records.len(), 2);
}

/// Every real `0x38` record across the corpus decodes and re-encodes
/// byte-identically, and every decoded position list is nonempty (a
/// guard against a decoder that silently accepts and returns nothing).
#[test]
fn every_real_record_round_trips_byte_identically() {
    for fixture_name in ["v1_18_30", "v1_19_30"] {
        let (_tmp, db) = support::fixture_named(fixture_name).open();
        for bytes in support::scan_values(&db, KeyVariant::BorderBlocks) {
            let positions = decode_border_blocks(&bytes)
                .unwrap_or_else(|e| panic!("{fixture_name}: failed to decode: {e}"));
            assert!(
                !positions.is_empty(),
                "{fixture_name}: every real record observed has at least one position"
            );
            let re_encoded = encode_border_blocks(&positions).unwrap();
            assert_eq!(
                re_encoded, bytes,
                "{fixture_name}: border blocks record did not round-trip byte-identically"
            );
        }
    }
}

#[test]
fn malformed_synthetic_cases_error_never_panic() {
    assert!(matches!(decode_border_blocks(&[]), Err(Error::Invalid(_))));
    assert!(matches!(
        decode_border_blocks(&[0x05, 0x01, 0x02]),
        Err(Error::Invalid(_))
    ));
    assert!(matches!(
        decode_border_blocks(&[0x00, 0xff]),
        Err(Error::Invalid(_))
    ));
}
