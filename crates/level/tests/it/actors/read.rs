//! `bedrock_level::actor` against the real fixture worlds: `digp` and `actorprefix` key
//! recognition, byte-identical round trips of both storage schemes and of the legacy inline
//! `0x32` list, and the merged per-chunk actor read. No fixture has a dangling digest entry (a
//! `digp` entry naming no `actorprefix` record), so that case is built on a real chunk's own
//! records.

use crate::common as support;

use super::scan::{chunk_with_a_dangling_digest_entry, scan};

use bedrock_level::actor::{
    ActorRecord, ChunkActors, decode_actor_digest, decode_actor_record, decode_legacy_entities,
    encode_actor_digest, encode_actor_record, encode_legacy_entities,
};
use bedrock_level::chunk::ChunkRecords;
use bedrock_level::error::Error;
use bedrock_level::key::KeyVariant;

/// `digp` and `actorprefix` keys are recognized in the exact counts the fixtures contain, so a
/// regression in either key's shape (or in `Key::deserialize`'s length and prefix check) fails
/// here rather than as a vaguer "some record went missing".
#[test]
fn digp_and_actorprefix_keys_are_recognized_in_exact_counts() {
    let cases = [
        ("v1_18_30", 793usize, 108usize, 3748usize),
        ("v1_19_30", 794, 111, 3754),
        ("v1_20_81", 3058, 96, 121),
    ];

    for (name, expected_digp_keys, expected_digp_entries, expected_actorprefix_keys) in cases {
        let fixture = support::fixture_named(name);
        let (_tmp, db) = fixture.open();
        let scan = scan(&db);

        assert_eq!(
            scan.digp.len(),
            expected_digp_keys,
            "{name}: digp key count"
        );
        let total_entries: usize = scan
            .digp
            .iter()
            .map(|(_, _, bytes)| decode_actor_digest(bytes).unwrap().len())
            .sum();
        assert_eq!(
            total_entries, expected_digp_entries,
            "{name}: total digp digest entries"
        );
        assert_eq!(
            scan.actorprefix.len(),
            expected_actorprefix_keys,
            "{name}: actorprefix key count"
        );
    }
}

/// Every real `digp` value across the three actor-bearing fixtures decodes and re-encodes
/// byte-identically: `decode_actor_digest` splits it into 8-byte entries and
/// `encode_actor_digest` concatenates them back unchanged.
#[test]
fn digp_values_round_trip_byte_identically() {
    let mut records_tested = 0usize;

    for name in ["v1_18_30", "v1_19_30", "v1_20_81"] {
        let fixture = support::fixture_named(name);
        let (_tmp, db) = fixture.open();
        let scan = scan(&db);
        assert!(!scan.digp.is_empty(), "{name}: no digp keys found");

        for (pos, dim, bytes) in &scan.digp {
            let entries = decode_actor_digest(bytes)
                .unwrap_or_else(|e| panic!("{name}: {pos:?}/{dim:?}: decode failed: {e}"));
            let re_encoded = encode_actor_digest(&entries);
            assert_eq!(
                &re_encoded, bytes,
                "{name}: {pos:?}/{dim:?}: digp value did not round-trip byte-identically"
            );
            records_tested += 1;
        }
    }

    assert_eq!(records_tested, 793 + 794 + 3058);
}

/// Every real `actorprefix` record across the three fixtures decodes as one NBT compound and
/// re-encodes byte-identically: the guarantee `nbt::actor_storage_key` pins for one non-UTF-8
/// record, over the whole corpus.
#[test]
fn actorprefix_records_round_trip_byte_identically() {
    let mut records_tested = 0usize;

    for name in ["v1_18_30", "v1_19_30", "v1_20_81"] {
        let fixture = support::fixture_named(name);
        let (_tmp, db) = fixture.open();
        let scan = scan(&db);
        assert!(
            !scan.actorprefix.is_empty(),
            "{name}: no actorprefix keys found"
        );

        for (storage_key, bytes) in &scan.actorprefix {
            let decoded = decode_actor_record(bytes).unwrap_or_else(|e| {
                panic!("{name}: actorprefix {storage_key:02x?}: decode failed: {e}")
            });
            let re_encoded = encode_actor_record(&decoded).unwrap_or_else(|e| {
                panic!("{name}: actorprefix {storage_key:02x?}: encode failed: {e}")
            });
            assert_eq!(
                &re_encoded, bytes,
                "{name}: actorprefix {storage_key:02x?}: value did not round-trip byte-identically"
            );
            records_tested += 1;
        }
    }

    assert_eq!(records_tested, 3748 + 3754 + 121);
}

/// Every real `digp` digest entry across the three fixtures resolves to a real `actorprefix`
/// record: the checked-in fixtures have no dangling entries.
/// `chunk_actors_read_reports_a_synthesized_dangling_entry` covers the dangling path itself.
#[test]
fn every_real_digp_entry_resolves_to_an_actorprefix_record() {
    let cases = [("v1_18_30", 108usize), ("v1_19_30", 111), ("v1_20_81", 96)];

    for (name, expected_resolved) in cases {
        let fixture = support::fixture_named(name);
        let (_tmp, db) = fixture.open();
        let scan = scan(&db);

        let actorprefix_keys = scan.actorprefix_keys();

        let mut resolved = 0usize;
        let mut dangling = 0usize;
        for (pos, dim, bytes) in &scan.digp {
            for entry in decode_actor_digest(bytes).unwrap() {
                if actorprefix_keys.contains(&entry) {
                    resolved += 1;
                } else {
                    dangling += 1;
                    println!("{name}: {pos:?}/{dim:?}: dangling digp entry {entry:02x?}");
                }
            }
        }

        assert_eq!(resolved, expected_resolved, "{name}: resolved digp entries");
        assert_eq!(
            dangling, 0,
            "{name}: dangling digp entries in real fixture data"
        );
    }
}

/// Every legacy inline `0x32` list decodes and re-encodes byte-identically, including the empty
/// ones (zero compounds, zero bytes). `v1_18`, which predates the `digp`/`actorprefix` scheme,
/// carries these: 6170 records, 61 of them nonempty, 124 entities in all (a chunk with no
/// entities still gets an empty `0x32` record).
#[test]
fn legacy_0x32_entities_round_trip_byte_identically() {
    let fixture = support::fixture_named("v1_18");
    let (_tmp, db) = fixture.open();
    let scan = scan(&db);

    assert_eq!(scan.legacy_0x32.len(), 6170, "v1_18: 0x32 record count");

    let mut total_entities = 0usize;
    let mut nonempty_records = 0usize;
    for (_, _, bytes) in &scan.legacy_0x32 {
        if !bytes.is_empty() {
            nonempty_records += 1;
        }
        let decoded = decode_legacy_entities(bytes)
            .unwrap_or_else(|e| panic!("failed to decode a 0x32 record: {e}"));
        total_entities += decoded.len();
        let re_encoded = encode_legacy_entities(&decoded).unwrap();
        assert_eq!(
            &re_encoded, bytes,
            "0x32 record did not round-trip byte-identically"
        );
    }

    assert_eq!(nonempty_records, 61, "v1_18: nonempty 0x32 records");
    assert_eq!(total_entities, 124, "v1_18: total legacy entities");
}

/// A `digp` value whose length is not a multiple of 8 is an error, not a silently truncated or
/// padded result. Built by corrupting a real record rather than a synthetic buffer.
#[test]
fn a_truncated_real_digp_value_is_rejected_as_malformed() {
    let fixture = support::fixture_named("v1_18_30");
    let (_tmp, db) = fixture.open();
    let scan = scan(&db);

    let (_, _, real_bytes) = scan.first_with_actors();

    let mut truncated = real_bytes.clone();
    truncated.pop();
    assert!(matches!(
        decode_actor_digest(&truncated),
        Err(Error::Invalid(_))
    ));
}

/// `ChunkActors::read` resolves a real chunk's `digp` digest against the real `actorprefix`
/// records, and the resolved set matches an independent decode of the same digest exactly (same
/// storage keys, same NBT values, same order).
#[test]
fn chunk_actors_read_resolves_a_real_chunk() {
    let fixture = support::fixture_named("v1_18_30");
    let (_tmp, db) = fixture.open();
    let scan = scan(&db);

    let (pos, dim, digest_bytes) = scan.first_with_actors();

    let expected_entries = decode_actor_digest(digest_bytes).unwrap();
    assert!(!expected_entries.is_empty());

    let records = ChunkRecords::read(&db, *pos, *dim)
        .expect("read chunk records")
        .expect("chunk present in the scan must be readable");
    assert!(
        records.contains(KeyVariant::ActorDigest),
        "{pos:?}/{dim:?}: ChunkRecords group is missing its digp record"
    );

    let actors =
        ChunkActors::read(&records, &db).unwrap_or_else(|e| panic!("{pos:?}/{dim:?}: {e}"));

    assert!(
        actors.dangling.is_empty(),
        "{pos:?}/{dim:?}: unexpected dangling entries"
    );
    assert_eq!(actors.resolved.len(), expected_entries.len());
    assert_eq!(actors.len(), expected_entries.len());

    let resolved_keys: Vec<[u8; 8]> = actors.resolved.iter().map(|r| r.storage_key).collect();
    assert_eq!(
        resolved_keys, expected_entries,
        "{pos:?}/{dim:?}: resolved order must follow digest order"
    );

    for record in &actors.resolved {
        let expected_bytes = &scan
            .actorprefix
            .iter()
            .find(|(k, _)| *k == record.storage_key)
            .unwrap_or_else(|| panic!("actorprefix {:02x?} missing from scan", record.storage_key))
            .1;
        let re_encoded = encode_actor_record(&record.value).unwrap();
        assert_eq!(
            &re_encoded, expected_bytes,
            "{pos:?}/{dim:?}: resolved record for {:02x?} does not round-trip",
            record.storage_key
        );
    }
}

/// A `digp` naming a storage key with no `actorprefix` record is reported as a non-fatal
/// outcome: the fabricated entry lands in `dangling`, every real entry still resolves, and
/// nothing panics or returns an error. The entry is appended to a real chunk's real digest
/// through `ChunkRecords::insert`, the overlay a caller editing a chunk would use.
#[test]
fn chunk_actors_read_reports_a_synthesized_dangling_entry() {
    let (_tmp, db) = support::fixture_named("v1_18_30").open();
    let dangling = chunk_with_a_dangling_digest_entry(&db);

    let actors = ChunkActors::read(&dangling.records, &db).unwrap_or_else(|e| {
        panic!(
            "{:?}/{:?}: unexpected error: {e}",
            dangling.position, dangling.dimension
        )
    });

    assert_eq!(actors.dangling, vec![dangling.fake_key]);
    assert_eq!(actors.resolved.len(), dangling.real_entries.len());
    // `len()` deliberately excludes dangling entries: they name no actor.
    assert_eq!(actors.len(), dangling.real_entries.len());
    let resolved_keys: Vec<[u8; 8]> = actors.resolved.iter().map(|r| r.storage_key).collect();
    assert_eq!(resolved_keys, dangling.real_entries);
}

/// `ChunkActors::read` on a chunk whose `digp` digest is present but empty, with no legacy
/// `0x32` record, returns an empty result rather than an error. Most chunks of `v1_18_30` are
/// like this: `digp_and_actorprefix_keys_are_recognized_in_exact_counts` pins 793 `digp` keys but
/// only 108 entries in all.
#[test]
fn chunk_actors_read_on_an_actorless_chunk_is_empty() {
    let fixture = support::fixture_named("v1_18_30");
    let (_tmp, db) = fixture.open();
    let scan = scan(&db);

    let (pos, dim) = scan.first_with_an_empty_digest();

    let records = ChunkRecords::read(&db, pos, dim)
        .expect("read chunk records")
        .expect("chunk present in the scan must be readable");
    let actors = ChunkActors::read(&records, &db).unwrap();
    assert!(actors.is_empty());
    assert_eq!(actors.len(), 0);
}

/// `ActorRecord` equality compares the storage key and the value field by field.
#[test]
fn actor_record_equality_matches_field_by_field() {
    let a = ActorRecord {
        storage_key: [1; 8],
        value: nbtx::Value::Byte(3),
    };
    let b = ActorRecord {
        storage_key: [1; 8],
        value: nbtx::Value::Byte(3),
    };
    let c = ActorRecord {
        storage_key: [2; 8],
        value: nbtx::Value::Byte(3),
    };
    assert_eq!(a, b);
    assert_ne!(a, c);
}
