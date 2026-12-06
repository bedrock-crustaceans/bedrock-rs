//! `crate::aabb_volumes` against the real fixture world: byte-identical round trips for every
//! real `0x77` `AabbVolumes` record the corpus contains, the structure shared by all of them,
//! and the malformed synthetic cases.
//!
//! Only one world in the corpus carries this key: the 1.26 seed world at
//! `tests/fixtures/level.tar.gz`, so the tests open that world directly rather than going
//! through `support::fixtures()`.

use bedrock_level::aabb_volumes::{decode_aabb_volumes, encode_aabb_volumes};
use bedrock_level::key::KeyVariant;

use crate::common as support;

use bedrock_level::error::Error;

/// Exactly 39 real `0x77` records exist in the whole corpus, all in the
/// 1.26 world. This pins the exact count so any drift is noticed.
#[test]
fn the_1_26_world_has_exactly_thirty_nine_aabb_volumes_records() {
    let (_tmp, db) = support::open_seed_world();
    assert_eq!(support::scan_values(&db, KeyVariant::AabbVolumes).len(), 39);
}

/// Every real `0x77` record decodes and re-encodes byte-identically, and
/// every decoded record has at least one entry (a guard against a decoder
/// that silently accepts and returns nothing): the corpus contains no
/// real `N = 0` record, only synthetic ones in `src/aabb_volumes.rs`.
#[test]
fn every_real_record_round_trips_byte_identically() {
    let (_tmp, db) = support::open_seed_world();
    let records = support::scan_values(&db, KeyVariant::AabbVolumes);

    for bytes in &records {
        let value = decode_aabb_volumes(bytes).unwrap_or_else(|e| panic!("failed to decode: {e}"));
        assert!(
            !value.entries.is_empty(),
            "every real record observed has at least one entry"
        );
        let re_encoded = encode_aabb_volumes(&value).unwrap();
        assert_eq!(
            &re_encoded, bytes,
            "aabbVolumes record did not round-trip byte-identically"
        );
    }
}

/// Every real record's header is `(1, 1, 0)` and its structure id is
/// `minecraft:trial_chambers`. True of the whole corpus, but the decoder
/// asserts neither: it keeps both as data.
#[test]
fn every_real_record_shares_the_same_header_and_structure_id() {
    let (_tmp, db) = support::open_seed_world();
    for bytes in support::scan_values(&db, KeyVariant::AabbVolumes) {
        let value = decode_aabb_volumes(&bytes).unwrap();
        assert_eq!(value.header, (1, 1, 0));
        assert_eq!(value.structure_id, b"minecraft:trial_chambers");
    }
}

/// The trailer length formula (`4 * (3*N + 2)` bytes) holds for every real
/// record, with `N` ranging from 1 to 39 entries across the corpus.
#[test]
fn every_real_record_trailer_matches_the_length_formula() {
    let (_tmp, db) = support::open_seed_world();
    for bytes in support::scan_values(&db, KeyVariant::AabbVolumes) {
        let value = decode_aabb_volumes(&bytes).unwrap();
        let n = value.entries.len();
        assert_eq!(value.trailer.len(), 4 * (3 * n + 2));
    }
}

#[test]
fn malformed_synthetic_cases_error_never_panic() {
    assert!(matches!(decode_aabb_volumes(&[]), Err(Error::Invalid(_))));
    assert!(matches!(
        decode_aabb_volumes(&[0u8; 11]),
        Err(Error::Invalid(_))
    ));

    // Well-formed header and empty structure id, but a claimed entry count
    // with no entry bytes behind it.
    let mut truncated_entries = vec![0u8; 12];
    truncated_entries.extend_from_slice(&0u16.to_le_bytes());
    truncated_entries.extend_from_slice(&3i32.to_le_bytes());
    assert!(matches!(
        decode_aabb_volumes(&truncated_entries),
        Err(Error::Invalid(_))
    ));

    // Well-formed up through a zero entry count, but a trailer one byte
    // short of the 8 the length formula requires.
    let mut short_trailer = vec![0u8; 12];
    short_trailer.extend_from_slice(&0u16.to_le_bytes());
    short_trailer.extend_from_slice(&0i32.to_le_bytes());
    short_trailer.extend_from_slice(&[0u8; 7]);
    assert!(matches!(
        decode_aabb_volumes(&short_trailer),
        Err(Error::Invalid(_))
    ));
}
