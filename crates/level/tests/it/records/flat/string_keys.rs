//! The string-keyed records `map_<id>`, `portals`, `PosTrackDB-<id>` + `PositionTrackDB-LastId`
//! and `BiomeIdsTable` against every fixture world plus the 1.26 seed world
//! (`tests/fixtures/level.tar.gz`): which worlds carry each key, and byte-identical decode/encode
//! round trips for every real record.
//!
//! `DimensionNameIdTable` has no codec: it is single-sourced (see `src/biome_ids_table.rs`'s
//! module docs), and it is also absent from the whole corpus, which the last test pins.

use crate::common as support;

use std::collections::HashMap;

use bedrock_level::biome_ids_table;
use bedrock_level::map_data;
use bedrock_level::portals;
use bedrock_level::position_track;

/// Every real `map_<id>` value of the corpus: the world's name, the id of the key and the bytes.
fn real_map_records() -> Vec<(String, i64, Vec<u8>)> {
    let mut records = Vec::new();
    for (name, _tmp, db) in support::open_all_worlds() {
        for id in map_data::ids(&db).unwrap() {
            let bytes = db.get(map_data::key(id)).unwrap().unwrap();
            records.push((name.clone(), id, bytes.to_vec()));
        }
    }
    records
}

/// `map_<id>` is present in exactly three worlds, 15 records in `v1_12` and 25 each in
/// `v1_18_30` and `v1_19_30`: established by a database-wide prefix scan ([`map_data::ids`]) of
/// the whole corpus.
#[test]
fn map_records_are_present_in_exactly_three_worlds_with_sixty_five_in_all() {
    let mut found: HashMap<String, u32> = HashMap::new();
    for (name, _id, _bytes) in real_map_records() {
        *found.entry(name).or_insert(0) += 1;
    }

    let expected = HashMap::from([
        ("v1_12".to_string(), 15),
        ("v1_18_30".to_string(), 25),
        ("v1_19_30".to_string(), 25),
    ]);
    assert_eq!(found, expected);
}

/// `map_data::decode` then `encode` reproduces every real map record byte-identically, covering
/// both field orderings the corpus shows (see `src/map_data.rs`'s module docs).
#[test]
fn decode_then_encode_reproduces_every_real_map_record() {
    for (name, id, bytes) in real_map_records() {
        let record = map_data::decode(&bytes)
            .unwrap_or_else(|e| panic!("{name}: map_{id}: failed to decode: {e}"));
        let re_encoded = map_data::encode(&record)
            .unwrap_or_else(|e| panic!("{name}: map_{id}: failed to encode: {e}"));
        assert_eq!(
            re_encoded, bytes,
            "{name}: map_{id}: re-encoded record is not byte-identical"
        );
    }
}

/// Every real map record's `mapId` field equals the id in its own key.
#[test]
fn every_real_map_record_carries_the_id_of_its_key() {
    for (name, id, bytes) in real_map_records() {
        let record = map_data::decode(&bytes).unwrap();
        assert_eq!(
            record.map_id(),
            Some(id),
            "{name}: map_{id}: mapId field does not match its own key"
        );
    }
}

/// Every real `portals` value of the corpus with the name of its world.
fn real_portals_records() -> Vec<(String, Vec<u8>)> {
    let mut records = Vec::new();
    for (name, _tmp, db) in support::open_all_worlds() {
        if let Some(bytes) = db.get(portals::KEY).unwrap() {
            records.push((name.clone(), bytes.to_vec()));
        }
    }
    records
}

/// `portals` is present in exactly four worlds, one `PortalRecords` entry each except the seed
/// world's two.
#[test]
fn portals_are_present_in_exactly_four_worlds_with_the_known_record_counts() {
    let found: HashMap<String, u32> = real_portals_records()
        .into_iter()
        .map(|(name, bytes)| {
            let decoded = portals::decode(&bytes).unwrap();
            (name, u32::try_from(decoded.records.len()).unwrap())
        })
        .collect();

    let expected = HashMap::from([
        ("v1_18".to_string(), 1),
        ("v1_18_30".to_string(), 1),
        ("v1_19_30".to_string(), 1),
        ("1_26_seed".to_string(), 2),
    ]);
    assert_eq!(found, expected);
}

/// `portals::decode` then `encode` reproduces every real record byte-identically.
#[test]
fn decode_then_encode_reproduces_every_real_portals_record() {
    for (name, bytes) in real_portals_records() {
        let decoded = portals::decode(&bytes)
            .unwrap_or_else(|e| panic!("{name}: failed to decode portals: {e}"));
        assert_eq!(
            portals::encode(&decoded).unwrap(),
            bytes,
            "{name}: re-encoded portals record is not byte-identical"
        );
    }
}

/// The worlds that carry the `PositionTrackDB-LastId` counter.
fn position_track_worlds() -> Vec<(String, tempfile::TempDir, bedrock_level::db::Database)> {
    support::open_all_worlds()
        .into_iter()
        .filter(|(_, _, db)| db.get(position_track::LAST_ID_KEY).unwrap().is_some())
        .collect()
}

/// `PosTrackDB-<id>` / `PositionTrackDB-LastId` are present in exactly one world in the whole
/// corpus (the 1.26 seed). `position_track::read_all` (driven off the `LastId` counter) finds
/// its one real entry.
#[test]
fn position_tracking_is_present_in_exactly_one_world_with_one_entry() {
    let worlds = position_track_worlds();
    assert_eq!(worlds.len(), 1, "expected exactly one world with a LastId");

    let (name, _tmp, db) = &worlds[0];
    assert_eq!(name, "1_26_seed");
    assert_eq!(position_track::read_all(db).unwrap().len(), 1);
}

/// The real `PositionTrackDB-LastId` record re-encodes byte-identically.
#[test]
fn decode_then_encode_reproduces_the_real_position_track_last_id() {
    for (name, _tmp, db) in position_track_worlds() {
        let bytes = db.get(position_track::LAST_ID_KEY).unwrap().unwrap();
        let last_id = position_track::decode_last_id(&bytes)
            .unwrap_or_else(|e| panic!("{name}: failed to decode LastId: {e}"));
        assert_eq!(
            &position_track::encode_last_id(&last_id).unwrap(),
            &*bytes,
            "{name}: re-encoded LastId is not byte-identical"
        );
    }
}

/// The real `PosTrackDB-<id>` entry re-encodes byte-identically and names its own key.
#[test]
fn decode_then_encode_reproduces_the_real_position_track_entry() {
    for (name, _tmp, db) in position_track_worlds() {
        for (id, entry) in position_track::read_all(&db).unwrap() {
            let entry = entry
                .unwrap_or_else(|e| panic!("{name}: PosTrackDB-0x{id:08x}: failed to decode: {e}"));
            let key_bytes = position_track::key(id);
            let original = db.get(&key_bytes).unwrap().unwrap();
            assert_eq!(
                &position_track::encode_entry(&entry).unwrap(),
                &*original,
                "{name}: PosTrackDB-0x{id:08x}: re-encoded entry is not byte-identical"
            );
            assert_eq!(entry.key(), Some(key_bytes));
        }
    }
}

/// `BiomeIdsTable` is absent from every world in the corpus: a standing assertion so a corpus
/// that starts carrying the key is noticed. It is still implemented (see
/// `src/biome_ids_table.rs`'s module docs for why an unattested key is modeled) and
/// self-round-trips through synthetic data in its own unit tests.
#[test]
fn biome_ids_table_is_absent_from_the_whole_corpus() {
    let mut found = 0;
    for (_name, _tmp, db) in support::open_all_worlds() {
        if db.get(biome_ids_table::KEY).unwrap().is_some() {
            found += 1;
        }
    }
    assert_eq!(found, 0, "expected BiomeIdsTable in zero real worlds");
}

/// `DimensionNameIdTable` is absent from every world in the corpus too --
/// consistent with leaving it unimplemented as single-sourced (see
/// `src/biome_ids_table.rs`'s module docs).
#[test]
fn dimension_name_id_table_is_absent_from_the_whole_corpus() {
    let mut found = 0;
    for (_name, _tmp, db) in support::open_all_worlds() {
        if db
            .get(b"DimensionNameIdTable".as_slice())
            .unwrap()
            .is_some()
        {
            found += 1;
        }
    }
    assert_eq!(
        found, 0,
        "expected DimensionNameIdTable in zero real worlds"
    );
}
