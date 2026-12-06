//! `decode_actor_digest_version` and `encode_actor_digest_version` against the real `0x41`
//! `ActorDigestVersion` records of the fixture worlds, and against malformed values.

use crate::common as support;

use bedrock_level::actor::{decode_actor_digest_version, encode_actor_digest_version};
use bedrock_level::error::Error;
use bedrock_level::key::KeyVariant;

/// Every real `0x41` value in the corpus, as `(world name, raw bytes)`. Exactly three worlds
/// carry any (see `exact_counts_across_the_corpus`).
fn real_records() -> Vec<(&'static str, Vec<u8>)> {
    let (_tmp, v1_19_30) = support::fixture_named("v1_19_30").open();
    let (_tmp, v1_20_81) = support::fixture_named("v1_20_81").open();
    let (_tmp, world_1_26) = support::open_seed_world();

    let mut records = Vec::new();
    for (name, db) in [
        ("v1_19_30", &v1_19_30),
        ("v1_20_81", &v1_20_81),
        ("level.tar.gz (1.26)", &world_1_26),
    ] {
        for bytes in support::scan_values(db, KeyVariant::ActorDigestVersion) {
            records.push((name, bytes));
        }
    }
    records
}

/// Exactly three worlds in the corpus carry any `0x41` records: 210 in `v1_19_30`, 297 in
/// `v1_20_81`, and 90 in the 1.26 world (`tests/fixtures/level.tar.gz`). `v1_18_30`, which
/// already uses the `digp` actor-digest scheme (793 `digp` keys, see `actors::read`), carries
/// none: the `0x41` stamp comes with a later subset of the worlds that use the scheme. The exact
/// per-world counts are pinned so any drift is noticed.
#[test]
fn exact_counts_across_the_corpus() {
    let (_tmp, db) = support::fixture_named("v1_19_30").open();
    assert_eq!(
        support::scan_values(&db, KeyVariant::ActorDigestVersion).len(),
        210
    );

    let (_tmp, db) = support::fixture_named("v1_20_81").open();
    assert_eq!(
        support::scan_values(&db, KeyVariant::ActorDigestVersion).len(),
        297
    );

    let (_tmp, db) = support::open_seed_world();
    assert_eq!(
        support::scan_values(&db, KeyVariant::ActorDigestVersion).len(),
        90
    );
}

/// Every real `0x41` record decodes to version 0, the only version the corpus holds.
#[test]
fn every_real_record_is_version_zero() {
    for (name, bytes) in real_records() {
        let version = decode_actor_digest_version(&bytes)
            .unwrap_or_else(|e| panic!("{name}: failed to decode: {e}"));
        assert_eq!(
            version, 0,
            "{name}: every real record observed is version 0"
        );
    }
}

/// Every real `0x41` record decodes and re-encodes byte-identically; the record count is
/// asserted so a scan that silently finds nothing cannot pass.
#[test]
fn every_real_record_round_trips_byte_identically() {
    let records = real_records();
    for (name, bytes) in &records {
        let version = decode_actor_digest_version(bytes)
            .unwrap_or_else(|e| panic!("{name}: failed to decode: {e}"));
        assert_eq!(
            &encode_actor_digest_version(version),
            bytes,
            "{name}: actorDigestVersion record did not round-trip byte-identically"
        );
    }
    assert_eq!(
        records.len(),
        597,
        "expected exactly 597 real 0x41 records total"
    );
}

#[test]
fn a_value_that_is_not_one_byte_long_is_refused() {
    assert!(matches!(
        decode_actor_digest_version(&[]),
        Err(Error::Invalid(_))
    ));
    assert!(matches!(
        decode_actor_digest_version(&[0x00, 0x00]),
        Err(Error::Invalid(_))
    ));
    assert!(matches!(
        decode_actor_digest_version(&[0x01, 0x02, 0x03]),
        Err(Error::Invalid(_))
    ));
}
