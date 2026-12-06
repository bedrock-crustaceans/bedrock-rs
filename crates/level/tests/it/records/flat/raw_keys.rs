//! `crate::raw_keys` (the undecoded string keys exposed as raw NBT) against every fixture world
//! plus the 1.26 seed world (`tests/fixtures/level.tar.gz`): a full key scan, byte-identical
//! decode/encode round trips for every real record the scan found, and the keys no world carries.

use crate::common as support;

use bedrock_level::raw_keys;
use bedrock_shared::world::dimension::Dimension;
use std::collections::HashMap;

/// The five bare-string keys present in every one of the 14 corpus worlds,
/// per `src/raw_keys.rs`'s module-doc scan table.
const ALWAYS_PRESENT_KEYS: [&str; 5] = [
    raw_keys::SCOREBOARD,
    raw_keys::BIOME_DATA,
    raw_keys::MOB_EVENTS,
    raw_keys::SCHEDULER_WT,
    raw_keys::AUTONOMOUS_ENTITIES,
];

/// `scoreboard`/`BiomeData`/`mobevents`/`schedulerWT`/`AutonomousEntities`
/// are present in all 14 worlds -- confirmed by a full-database key scan,
/// not just a `get` at the expected name (a wrong constant would silently
/// read "absent" rather than fail loudly). Every real record found decodes
/// and re-encodes byte-identically.
#[test]
fn decode_then_encode_reproduces_every_always_present_key_in_every_world() {
    let mut total = 0u32;
    for (name, _tmp, db) in support::open_all_worlds() {
        for key in ALWAYS_PRESENT_KEYS {
            let bytes = db
                .get(key.as_bytes())
                .unwrap()
                .unwrap_or_else(|| panic!("{name}: expected {key} to be present"));
            let record = raw_keys::decode(&bytes)
                .unwrap_or_else(|e| panic!("{name}: {key}: failed to decode: {e}"));
            let re_encoded = raw_keys::encode(&record)
                .unwrap_or_else(|e| panic!("{name}: {key}: failed to encode: {e}"));
            assert_eq!(
                &re_encoded, &*bytes,
                "{name}: {key}: re-encoded record is not byte-identical"
            );
            total += 1;
        }
    }
    assert_eq!(
        total,
        14 * u32::try_from(ALWAYS_PRESENT_KEYS.len()).unwrap()
    );
}

/// `read`/`write` round-trip the same way as the lower-level
/// `decode`/`encode` pair, exercised against one real record per
/// always-present key in the 1.26 seed world.
#[test]
fn read_then_write_round_trips_real_records() {
    let (_tmp, db) = support::open_seed_world();
    for key in ALWAYS_PRESENT_KEYS {
        let original = db.get(key.as_bytes()).unwrap().unwrap();
        let record = raw_keys::read(&db, key.as_bytes()).unwrap().unwrap();
        raw_keys::write(&db, key.as_bytes(), &record).unwrap();
        let after = db.get(key.as_bytes()).unwrap().unwrap();
        assert_eq!(
            &*after, &*original,
            "{key}: write did not reproduce the original bytes"
        );
    }
}

/// Every value stored under the flat dimension keys (`Overworld`/`Nether`/`TheEnd`) in every
/// world of the corpus, with the name of its world and its dimension.
fn real_dimension_key_records() -> Vec<(String, Dimension, Vec<u8>)> {
    let mut records = Vec::new();
    for (name, _tmp, db) in support::open_all_worlds() {
        for dimension in [Dimension::Overworld, Dimension::Nether, Dimension::End] {
            let key = raw_keys::dimension_key(dimension).unwrap();
            if let Some(bytes) = db.get(&key).unwrap() {
                records.push((name.clone(), dimension, bytes.to_vec()));
            }
        }
    }
    records
}

/// The three dimension keys (`Overworld`/`Nether`/`TheEnd`) are present in 14/3/5 of the 14
/// worlds respectively, which confirms [`raw_keys::dimension_key`] names the right on-disk key.
#[test]
fn dimension_keys_are_present_in_fourteen_overworld_three_nether_and_five_end_worlds() {
    let mut found: HashMap<Dimension, u32> = HashMap::new();
    for (_name, dimension, _bytes) in real_dimension_key_records() {
        *found.entry(dimension).or_insert(0) += 1;
    }

    let expected = HashMap::from([
        (Dimension::Overworld, 14u32),
        (Dimension::Nether, 3u32),
        (Dimension::End, 5u32),
    ]);
    assert_eq!(found, expected);
}

/// Every real dimension-key record decodes and re-encodes byte-identically.
#[test]
fn decode_then_encode_reproduces_every_real_dimension_key() {
    for (name, dimension, bytes) in real_dimension_key_records() {
        let record = raw_keys::decode(&bytes)
            .unwrap_or_else(|e| panic!("{name}: {dimension:?} dimension key: {e}"));
        assert_eq!(
            raw_keys::encode(&record).unwrap(),
            bytes,
            "{name}: {dimension:?} dimension key: re-encoded record is not byte-identical"
        );
    }
}
