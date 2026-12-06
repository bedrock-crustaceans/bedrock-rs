//! `crate::ticks` against every real fixture world plus the 1.26 seed world
//! (`tests/fixtures/level.tar.gz`): the corpus-wide count, shape and byte-identical round trips
//! of the real `0x33` `PendingTicks` and `0x3a` `RandomTicks` records.

use crate::common as support;

use bedrock_level::key::KeyVariant;
use bedrock_level::ticks::{decode_tick_list, encode_tick_list};

/// Every real value of kind `variant` across every world of the corpus, with the name of its
/// world.
fn real_tick_records(variant: KeyVariant) -> Vec<(String, Vec<u8>)> {
    let mut records = Vec::new();
    for (world_name, _tmp, db) in support::open_all_worlds() {
        for bytes in support::scan_values(&db, variant) {
            records.push((world_name.clone(), bytes));
        }
    }
    records
}

/// Every real record of kind `variant` decodes and re-encodes byte-identically.
fn assert_every_real_record_round_trips(variant: KeyVariant) {
    for (world_name, bytes) in real_tick_records(variant) {
        let list = decode_tick_list(&bytes)
            .unwrap_or_else(|e| panic!("{world_name}: failed to decode: {e}"));
        let re_encoded = encode_tick_list(&list).unwrap();
        assert_eq!(
            re_encoded, bytes,
            "{world_name}: tick list record did not round-trip byte-identically"
        );
    }
}

/// Every real record of kind `variant` decodes to a well-formed `{currentTick, tickList}`
/// value with at least one entry (the corpus holds no real record with an empty tick list),
/// every entry carrying its position, time and block state.
fn assert_every_real_record_is_well_formed(variant: KeyVariant) {
    for (world_name, bytes) in real_tick_records(variant) {
        let list = decode_tick_list(&bytes).unwrap();
        assert!(
            list.entries().count() > 0,
            "{world_name}: every real record observed has at least one tick-list entry"
        );
        assert!(
            list.current_tick().is_some(),
            "{world_name}: currentTick must decode as an Int"
        );
        for entry in list.entries() {
            assert!(entry.x().is_some(), "{world_name}: entry missing x");
            assert!(entry.y().is_some(), "{world_name}: entry missing y");
            assert!(entry.z().is_some(), "{world_name}: entry missing z");
            assert!(entry.time().is_some(), "{world_name}: entry missing time");
            assert!(
                entry.block_state().is_some(),
                "{world_name}: entry missing blockState"
            );
        }
    }
}

#[test]
fn every_real_pending_ticks_record_round_trips_byte_identically() {
    assert_every_real_record_round_trips(KeyVariant::PendingTicks);
}

#[test]
fn every_real_random_ticks_record_round_trips_byte_identically() {
    assert_every_real_record_round_trips(KeyVariant::RandomTicks);
}

#[test]
fn every_real_pending_ticks_record_is_a_well_formed_non_empty_tick_list() {
    assert_every_real_record_is_well_formed(KeyVariant::PendingTicks);
}

#[test]
fn every_real_random_ticks_record_is_a_well_formed_non_empty_tick_list() {
    assert_every_real_record_is_well_formed(KeyVariant::RandomTicks);
}

/// The corpus holds exactly 141 real `0x33` records, so any drift is noticed.
#[test]
fn the_corpus_holds_one_hundred_forty_one_pending_ticks_records() {
    assert_eq!(real_tick_records(KeyVariant::PendingTicks).len(), 141);
}

/// The corpus holds exactly 182 real `0x3a` records, so any drift is noticed.
#[test]
fn the_corpus_holds_one_hundred_eighty_two_random_ticks_records() {
    assert_eq!(real_tick_records(KeyVariant::RandomTicks).len(), 182);
}
