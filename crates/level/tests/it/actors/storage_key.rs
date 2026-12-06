//! The actor storage-key derivation (`bedrock_level::actor::{derive_storage_key,
//! storage_key_for_record}`) against the real `actorprefix` records of the four fixtures that
//! carry any (`v1_18_30`, `v1_19_30`, `v1_20_81` and the 1.26 seed world): every one of their
//! 7,712 records matches exactly one of two formulas, chosen by whether the record's NBT carries
//! an `internalComponents` compound.
//!
//! - `storage_key_for_record` reproduces every real record's `actorprefix` key, and the
//!   `internalComponents` present/absent split matches the corpus per world.
//! - `derive_storage_key` against one real formula-A record, one real formula-B record and one
//!   real formula-A record whose session is `0`.
//! - `ChunkActors::add_with_derived_key` against a real chunk and `Level`; a record with no
//!   `UniqueID` and no embedded key is refused rather than given a made-up key.

use crate::common as support;

use super::scan::{SEED_WORLD, actorprefix_records, open_world, scan, unique_id};

use std::io::Cursor;
use std::path::PathBuf;

use bstr::BStr;

use bedrock_level::actor::{
    ActorStorageKey, ChunkActors, actorprefix_key_bytes, derive_storage_key, storage_key_for_record,
};
use bedrock_level::error::Error;
use bedrock_level::level::Level;
use bedrock_level::level_chunk::Chunk;
use bedrock_level::types::ChunkPosition;
use bedrock_shared::world::dimension::Dimension;

/// Whether an actor record carries an `internalComponents` compound, the mark of formula A.
fn has_internal_components(value: &nbtx::Value) -> bool {
    let nbtx::Value::Compound(fields) = value else {
        return false;
    };
    fields.get(BStr::new("internalComponents")).is_some()
}

/// Whether an actor record's `identifier` is the string `identifier`.
fn has_identifier(value: &nbtx::Value, identifier: &str) -> bool {
    let nbtx::Value::Compound(fields) = value else {
        return false;
    };
    matches!(
        fields.get(BStr::new("identifier")),
        Some(nbtx::Value::String(s)) if s.as_slice() == identifier.as_bytes()
    )
}

/// Per-world corpus pin: (world name, total `actorprefix` records with a decodable `UniqueID`,
/// records carrying `internalComponents` [formula A, the embedded-key branch], records without
/// it [formula B]). The 1.26 seed world carries no formula-B (painting) records; the other
/// three carry them all: 7,631 formula-A plus 81 formula-B is 7,712 in total.
const WORLD_COUNTS: &[(&str, usize, usize, usize)] = &[
    ("v1_18_30", 3748, 3720, 28),
    ("v1_19_30", 3754, 3726, 28),
    ("v1_20_81", 121, 96, 25),
    (SEED_WORLD, 89, 89, 0),
];

/// `storage_key_for_record` reproduces every real `actorprefix` record's on-disk storage key,
/// across all 7,712 real records of the four fixtures with actor data.
#[test]
fn for_record_matches_every_real_record() {
    let mut total_checked = 0usize;

    for &(name, expected_total, _, _) in WORLD_COUNTS {
        let (_tmp, _world_dir, db) = open_world(name);
        let records = actorprefix_records(&db);

        for record in &records {
            assert_eq!(
                storage_key_for_record(&record.value),
                Some(record.storage_key),
                "{name}: actorprefix {:02x?} did not derive back to its own key",
                record.storage_key
            );
        }
        assert_eq!(
            records.len(),
            expected_total,
            "{name}: unexpected record count"
        );
        total_checked += records.len();
    }

    assert_eq!(
        total_checked, 7712,
        "total real actorprefix records checked"
    );
}

/// Per world, exactly the pinned number of records carry `internalComponents` (the embedded-key
/// branch) and exactly the pinned number lack it, not merely "some records have it".
#[test]
fn embedded_key_branch_counts_match_the_corpus() {
    for &(name, _, expected_present, expected_absent) in WORLD_COUNTS {
        let (_tmp, _world_dir, db) = open_world(name);
        let records = actorprefix_records(&db);

        let present = records
            .iter()
            .filter(|record| has_internal_components(&record.value))
            .count();
        let absent = records.len() - present;

        assert_eq!(
            present, expected_present,
            "{name}: internalComponents-present count"
        );
        assert_eq!(
            absent, expected_absent,
            "{name}: internalComponents-absent count"
        );
    }
}

/// `derive_storage_key` against one real formula-A record: `v1_18_30`'s first
/// `minecraft:spider` with `internalComponents`, `UniqueID = -8_589_934_587` (session `-2`, low
/// word `5`), whose real on-disk key is `[0, 0, 0, 2, 0, 0, 0, 5]`.
#[test]
fn derive_storage_key_matches_a_real_formula_a_record() {
    let (_tmp, _world_dir, db) = open_world("v1_18_30");
    let records = actorprefix_records(&db);

    let record = records
        .iter()
        .find(|r| has_identifier(&r.value, "minecraft:spider") && has_internal_components(&r.value))
        .expect("v1_18_30 has at least one minecraft:spider record with internalComponents");
    let uid = unique_id(&record.value).expect("record has a Long UniqueID");

    assert_eq!(uid, -8_589_934_587);
    assert_eq!(record.storage_key, [0, 0, 0, 2, 0, 0, 0, 5]);
    assert_eq!(derive_storage_key(uid, true), record.storage_key);
}

/// `derive_storage_key` against one real formula-A record whose session is `0`, the case the
/// negative-session example above does not cover and the corpus's only source of a real `0`
/// session: the 1.26 seed world's first `actorprefix` record with `UniqueID >> 32 == 0`,
/// `UniqueID = 1` (session `0`, low word `1`), whose real on-disk key is
/// `[0, 0, 0, 0, 0, 0, 0, 1]`.
#[test]
fn derive_storage_key_matches_a_real_zero_session_record() {
    let (_tmp, _world_dir, db) = open_world(SEED_WORLD);
    let records = actorprefix_records(&db);

    let record = records
        .iter()
        .find(|r| matches!(unique_id(&r.value), Some(uid) if uid >> 32 == 0))
        .expect("the 1.26 seed world has at least one actorprefix record with a zero session");
    let uid = unique_id(&record.value).expect("record has a Long UniqueID");

    assert_eq!(uid, 1);
    assert!(has_internal_components(&record.value));
    assert_eq!(record.storage_key, [0, 0, 0, 0, 0, 0, 0, 1]);
    assert_eq!(derive_storage_key(uid, true), record.storage_key);
}

/// `derive_storage_key` against one real formula-B record: `v1_18_30`'s first
/// `minecraft:painting` lacking `internalComponents`, `UniqueID = -4_294_967_295` (low word
/// `1`), whose real on-disk key is `[1, 0, 0, 0, 0, 0, 0, 0]`.
#[test]
fn derive_storage_key_matches_a_real_formula_b_record() {
    let (_tmp, _world_dir, db) = open_world("v1_18_30");
    let records = actorprefix_records(&db);

    let record = records
        .iter()
        .find(|r| {
            has_identifier(&r.value, "minecraft:painting") && !has_internal_components(&r.value)
        })
        .expect("v1_18_30 has at least one minecraft:painting record without internalComponents");
    let uid = unique_id(&record.value).expect("record has a Long UniqueID");

    assert_eq!(uid, -4_294_967_295);
    assert_eq!(record.storage_key, [1, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(derive_storage_key(uid, false), record.storage_key);
}

/// The `UniqueID` of the cow, in a session no real record of `v1_18_30` uses.
const COW_UNIQUE_ID: i64 = -4_611_686_018_427_387_899;

/// A cow whose `UniqueID` is in a session no real record of `v1_18_30` uses, so its derived key
/// cannot collide with anything already on disk.
fn cow_with_an_unused_session() -> nbtx::Value {
    let mut root = nbtx::Compound::default();
    root.insert(
        "identifier".into(),
        nbtx::Value::String("minecraft:cow".into()),
    );
    root.insert("UniqueID".into(), nbtx::Value::Long(COW_UNIQUE_ID));
    nbtx::Value::Compound(root)
}

/// `v1_18_30` opened read-write with a real chunk (the first one with a `digp` key) that
/// `cow_with_an_unused_session` has been added to through `add_with_derived_key`.
struct ChunkWithADerivedCow {
    _tmp: tempfile::TempDir,
    world_dir: PathBuf,
    level: Level,
    position: ChunkPosition,
    dimension: Dimension,
    chunk: Chunk,
    derived_key: ActorStorageKey,
}

fn add_a_cow_with_a_derived_key() -> ChunkWithADerivedCow {
    let tmp = support::unpack_fixture(&support::fixture_named("v1_18_30"));
    let world_dir = support::world_dir(&tmp);
    let level = Level::open_rw(&world_dir).unwrap();

    let (position, dimension, _) = scan(level.raw()).digp.swap_remove(0);
    let mut chunk = level.chunk(dimension, position).unwrap().unwrap();
    let derived_key = chunk
        .actors_mut()
        .add_with_derived_key(cow_with_an_unused_session())
        .unwrap();

    ChunkWithADerivedCow {
        _tmp: tmp,
        world_dir,
        level,
        position,
        dimension,
        chunk,
        derived_key,
    }
}

/// `ChunkActors::add_with_derived_key` on a real chunk returns the key
/// `derive_storage_key` gives the record's `UniqueID`, names it in the chunk's digest, and
/// `Chunk::encode_actor_writes` plans exactly one upsert under it.
#[test]
fn add_with_derived_key_plans_one_upsert_under_the_derived_key() {
    let added = add_a_cow_with_a_derived_key();

    assert_eq!(added.derived_key, derive_storage_key(COW_UNIQUE_ID, false));
    assert!(
        added
            .chunk
            .actors()
            .digest_keys()
            .contains(&added.derived_key)
    );

    let writes = added.chunk.encode_actor_writes().unwrap();
    assert_eq!(writes.upserts.len(), 1);
    assert_eq!(writes.upserts[0].0, added.derived_key);
}

/// Once `Level::put_chunk` has applied the write set, a freshly reopened `Level` finds the
/// `actorprefix` record under exactly the derived key, and the reopened chunk's digest names it.
#[test]
fn add_with_derived_key_persists_through_put_chunk_and_reopen() {
    let added = add_a_cow_with_a_derived_key();
    let ChunkWithADerivedCow {
        _tmp,
        world_dir,
        mut level,
        position,
        dimension,
        chunk,
        derived_key,
    } = added;

    let _report = level.put_chunk(dimension, position, &chunk).unwrap();

    // Reopen fresh to confirm the record reached disk under the derived key, not merely this
    // process's in-memory state.
    drop(level);
    let level = Level::open(&world_dir).unwrap();
    let record_bytes = level
        .raw()
        .get(actorprefix_key_bytes(&derived_key))
        .unwrap()
        .expect("the added actor's record must be findable under its derived key");
    let mut cursor = Cursor::new(record_bytes.as_ref());
    let decoded: nbtx::Value = nbtx::from_le_bytes(&mut cursor).unwrap();
    assert_eq!(decoded, cow_with_an_unused_session());

    let reopened_chunk = level.chunk(dimension, position).unwrap().unwrap();
    assert!(reopened_chunk.actors().digest_keys().contains(&derived_key));
}

/// A record with neither an embedded storage key nor a `UniqueID` gives `storage_key_for_record`
/// no way to derive one: `None`, not a made-up key.
#[test]
fn storage_key_for_a_record_with_no_unique_id_is_none() {
    let record = nbtx::Value::Compound(nbtx::Compound::default());
    assert_eq!(storage_key_for_record(&record), None);
}

/// `ChunkActors::add_with_derived_key` propagates that as a typed error, rather than panicking
/// or guessing, and leaves the actors untouched.
#[test]
fn add_with_derived_key_refuses_a_record_with_no_unique_id() {
    let record = nbtx::Value::Compound(nbtx::Compound::default());

    let mut actors = ChunkActors::default();
    let err = actors
        .add_with_derived_key(record)
        .expect_err("a record with no UniqueID and no embedded key must not silently succeed");
    assert!(matches!(err, Error::Invalid(_)));
    assert!(actors.is_empty());
}

/// The corpus totals pinned above are self-consistent: 7,631 formula-A plus 81 formula-B is
/// 7,712, the sum of every per-world total. A `const` assertion, not a `#[test]`: it checks only
/// that the constants agree with each other, not anything about real data.
const _: () = {
    let (mut total, mut formula_a, mut formula_b) = (0, 0, 0);
    let mut i = 0;
    while i < WORLD_COUNTS.len() {
        total += WORLD_COUNTS[i].1;
        formula_a += WORLD_COUNTS[i].2;
        formula_b += WORLD_COUNTS[i].3;
        i += 1;
    }
    assert!(formula_a == 7631);
    assert!(formula_b == 81);
    assert!(total == 7712);
};
