//! `crate::finalized_state` against every real fixture world plus the 1.26 seed world
//! (`tests/fixtures/level.tar.gz`): the corpus-wide count, on-disk width, byte-identical round
//! trips and observed value distribution of the real `0x36` `FinalizedState` records.

use crate::common as support;

use bedrock_level::finalized_state::{
    FinalizedState, Stage, decode_finalized_state, encode_finalized_state,
};
use bedrock_level::key::KeyVariant;

/// Every real `0x36` value of every world of the corpus, with the name of its world.
fn real_finalized_state_records() -> Vec<(String, Vec<u8>)> {
    let mut records = Vec::new();
    for (world_name, _tmp, db) in support::open_all_worlds() {
        for bytes in support::scan_values(&db, KeyVariant::FinalizedState) {
            records.push((world_name.clone(), bytes));
        }
    }
    records
}

/// The corpus holds 11,331 real `0x36` records; this pins the count so any drift is noticed.
#[test]
fn the_corpus_holds_eleven_thousand_three_hundred_thirty_one_finalized_state_records() {
    assert_eq!(real_finalized_state_records().len(), 11331);
}

/// Every real `0x36` record is exactly 4 bytes (`FinalizedState::Int`); none of them is the
/// legacy 1-byte width, which `FinalizedState` still models.
#[test]
fn every_real_record_is_four_bytes_wide() {
    for (world_name, bytes) in real_finalized_state_records() {
        assert_eq!(
            bytes.len(),
            4,
            "{world_name}: every real FinalizedState record found is 4 bytes"
        );
        let value = decode_finalized_state(&bytes)
            .unwrap_or_else(|e| panic!("{world_name}: failed to decode: {e}"));
        assert!(matches!(value, FinalizedState::Int(_)));
    }
}

/// Every real `0x36` record decodes and re-encodes byte-identically.
#[test]
fn every_real_record_round_trips_byte_identically() {
    for (world_name, bytes) in real_finalized_state_records() {
        let value = decode_finalized_state(&bytes)
            .unwrap_or_else(|e| panic!("{world_name}: failed to decode: {e}"));
        assert_eq!(
            encode_finalized_state(&value),
            bytes,
            "{world_name}: finalizedState record did not round-trip byte-identically"
        );
    }
}

/// Every real `0x36` record's value is `0` (needs ticking) or `2` (done), and both occur.
/// `1` (needs population) never appears in the corpus.
#[test]
fn every_real_record_is_needs_ticking_or_done() {
    let mut seen_needs_ticking = false;
    let mut seen_done = false;
    for (world_name, bytes) in real_finalized_state_records() {
        let value = decode_finalized_state(&bytes).unwrap();
        match value.stage() {
            Stage::NeedsTicking => seen_needs_ticking = true,
            Stage::Done => seen_done = true,
            other => panic!(
                "{world_name}: unexpected stage {other:?} (raw {})",
                value.raw_value()
            ),
        }
    }
    assert!(seen_needs_ticking);
    assert!(seen_done);
}
