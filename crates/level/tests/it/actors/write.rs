//! Write-side actor maintenance (`Chunk::actors_mut`, `Chunk::encode_actor_writes`,
//! `Chunk::migrate_legacy_entities`) against real fixture chunks, and the byte-identity an
//! unmodified chunk's `digp` record must keep even though it is recomputed on every encode
//! rather than passed through (the policy documented on `Chunk::encode_at`).

use crate::common as support;

use super::scan::{
    chunk_with_a_dangling_digest_entry, first_chunk_with_actors, scan, unused_storage_key,
};

use std::collections::HashSet;

use bedrock_level::actor::{
    ActorStorageKey, actorprefix_key_bytes, decode_actor_digest, decode_actor_record,
};
use bedrock_level::chunk::ChunkRecords;
use bedrock_level::db::Database;
use bedrock_level::key::KeyVariant;
use bedrock_level::level::Level;
use bedrock_level::level_chunk::Chunk;
use bedrock_level::types::ChunkPosition;
use bedrock_shared::world::dimension::Dimension;

fn decode_chunk(db: &Database, position: ChunkPosition, dimension: Dimension) -> Chunk {
    let records = ChunkRecords::read(db, position, dimension)
        .expect("read chunk records")
        .expect("chunk present");
    Chunk::decode(records, db).expect("chunk decodes")
}

/// The first chunk of `db` whose `digp` digest names at least one actor, decoded, and its
/// digest keys.
fn first_decoded_chunk_with_actors(db: &Database) -> (Chunk, Vec<ActorStorageKey>) {
    let (position, dimension, keys) = first_chunk_with_actors(db);
    (decode_chunk(db, position, dimension), keys)
}

/// The decoded digest of an encoded chunk; empty if its `digp` key is absent.
fn encoded_digest(chunk: &Chunk) -> Vec<ActorStorageKey> {
    let encoded = chunk.encode().unwrap();
    match encoded.get(KeyVariant::ActorDigest) {
        Some(bytes) => decode_actor_digest(bytes).unwrap(),
        None => Vec::new(),
    }
}

/// Removing one resolved actor from a real chunk shrinks the recomputed `digp` digest by exactly
/// that actor's entry.
#[test]
fn removing_an_actor_shrinks_the_recomputed_digest() {
    let (_tmp, db) = support::fixture_named("v1_18_30").open();
    let (mut chunk, original_keys) = first_decoded_chunk_with_actors(&db);
    assert_eq!(chunk.actors().digest_keys(), original_keys);

    let removed_key = original_keys[0];
    assert!(chunk.actors_mut().remove(&removed_key).is_some());

    let new_keys = encoded_digest(&chunk);
    assert_eq!(new_keys.len(), original_keys.len() - 1);
    assert!(!new_keys.contains(&removed_key));
    assert_eq!(
        new_keys,
        original_keys
            .iter()
            .copied()
            .filter(|k| *k != removed_key)
            .collect::<Vec<_>>()
    );
}

/// The deletions of the write plan cover exactly what this chunk's own digest used to name and
/// no longer does, never a pre-existing `actorprefix` orphan the database carries that this
/// chunk's digest never referenced. Removing an actor lists only its key for deletion, with no
/// upserts.
#[test]
fn removal_does_not_sweep_up_pre_existing_unrelated_orphans() {
    let (_tmp, db) = support::fixture_named("v1_18_30").open();

    // The premise: this fixture carries `actorprefix` orphans unrelated to any chunk's current
    // digest, so "the deletion list doesn't include them" is not vacuously true.
    let scan = scan(&db);
    let referenced_keys: HashSet<ActorStorageKey> = scan
        .digp
        .iter()
        .flat_map(|(_, _, bytes)| decode_actor_digest(bytes).unwrap())
        .collect();
    let orphans: HashSet<ActorStorageKey> = scan
        .actorprefix_keys()
        .difference(&referenced_keys)
        .copied()
        .collect();
    assert!(
        !orphans.is_empty(),
        "fixture has no pre-existing orphans -- premise of this test does not hold"
    );

    let (mut chunk, original_keys) = first_decoded_chunk_with_actors(&db);
    let removed_key = original_keys[0];
    chunk.actors_mut().remove(&removed_key);

    let writes = chunk.encode_actor_writes().unwrap();
    assert_eq!(writes.deletions, vec![removed_key]);
    assert!(writes.upserts.is_empty());
    for orphan in &orphans {
        assert!(
            !writes.deletions.contains(orphan),
            "deletion list swept up unrelated orphan {orphan:02x?}, which this chunk's own \
             digest never named"
        );
    }
}

/// A dangling digest entry (one naming no `actorprefix` record) is dropped by an otherwise
/// unmodified encode: recomputing the digest from the resolved set never re-includes something
/// that resolved to nothing.
#[test]
fn a_dangling_digest_entry_is_dropped_from_an_unmodified_encode() {
    let (_tmp, db) = support::fixture_named("v1_18_30").open();
    let dangling = chunk_with_a_dangling_digest_entry(&db);
    let chunk = Chunk::decode(dangling.records, &db).unwrap();
    assert_eq!(chunk.actors().dangling, vec![dangling.fake_key]);
    assert_eq!(chunk.actors().digest_keys(), dangling.real_entries);

    // No mutation through `actors_mut` at all: the digest is only recomputed on encode.
    assert_eq!(
        encoded_digest(&chunk),
        dangling.real_entries,
        "the dangling entry must not survive being recomputed"
    );
}

/// The same unmodified encode reports exactly the dangling key as a deletion, the automatic
/// garbage collection of the always-recomputed digest policy, end to end rather than at the
/// `ChunkActors::write_plan` unit level.
#[test]
fn a_dangling_digest_entry_is_listed_for_deletion_on_an_unmodified_encode() {
    let (_tmp, db) = support::fixture_named("v1_18_30").open();
    let dangling = chunk_with_a_dangling_digest_entry(&db);
    let chunk = Chunk::decode(dangling.records, &db).unwrap();

    let writes = chunk.encode_actor_writes().unwrap();
    assert_eq!(writes.deletions, vec![dangling.fake_key]);
    assert!(writes.upserts.is_empty());
}

/// A chunk of `v1_18_30` with a synthetic actor added under an explicit storage key: the chunk,
/// the digest length before the add, the key and the value.
fn chunk_with_an_added_actor(db: &Database) -> (Chunk, usize, ActorStorageKey, nbtx::Value) {
    let scan = scan(db);
    let &(position, dimension, ref digest_bytes) = &scan.digp[0];
    let original_len = decode_actor_digest(digest_bytes).unwrap().len();
    let new_key = unused_storage_key(&scan.actorprefix_keys());
    let value = nbtx::Value::Byte(42);

    let mut chunk = decode_chunk(db, position, dimension);
    chunk.actors_mut().add(new_key, value.clone());
    (chunk, original_len, new_key, value)
}

/// Adding a synthetic actor with an explicit storage key puts the key in the recomputed `digp`
/// digest.
#[test]
fn adding_an_actor_adds_its_key_to_the_recomputed_digest() {
    let (_tmp, db) = support::fixture_named("v1_18_30").open();
    let (chunk, original_len, new_key, _value) = chunk_with_an_added_actor(&db);

    let new_digest = encoded_digest(&chunk);
    assert_eq!(new_digest.len(), original_len + 1);
    assert!(new_digest.contains(&new_key));
}

/// Adding a synthetic actor puts its NBT record in the `actorprefix` upsert list, ready to be
/// applied to a database, with no deletions.
#[test]
fn adding_an_actor_lists_its_record_as_an_upsert() {
    let (_tmp, db) = support::fixture_named("v1_18_30").open();
    let (chunk, _original_len, new_key, value) = chunk_with_an_added_actor(&db);

    let writes = chunk.encode_actor_writes().unwrap();
    assert_eq!(writes.upserts.len(), 1);
    assert_eq!(writes.upserts[0].0, new_key);
    let decoded_value = decode_actor_record(&writes.upserts[0].1).unwrap();
    assert_eq!(decoded_value, value);
    assert!(writes.deletions.is_empty());
}

/// Runs `check(fixture name, position, dimension, original digest bytes, chunk)` for every
/// `digp`-bearing chunk, empty or not, in each of the three digest-era fixtures. Exhaustive
/// rather than a sample, like the raw-layer round trips of `actors::read`;
/// `ChunkRecords::read_many` keeps it to one linear scan per fixture.
fn for_each_digest_bearing_chunk(
    mut check: impl FnMut(&str, ChunkPosition, Dimension, &[u8], &Chunk),
) {
    let mut total_checked = 0usize;

    for fixture_name in ["v1_18_30", "v1_19_30", "v1_20_81"] {
        let (_tmp, db) = support::fixture_named(fixture_name).open();

        let chunks = scan(&db).digp;
        assert!(
            !chunks.is_empty(),
            "{fixture_name}: no digp-bearing chunks found"
        );

        let wanted = chunks
            .iter()
            .map(|(position, dimension, _)| (*position, *dimension));
        let mut groups = ChunkRecords::read_many(&db, wanted).unwrap();

        for (position, dimension, digest_bytes) in &chunks {
            let records = groups.remove(&(*position, *dimension)).unwrap_or_else(|| {
                panic!("{fixture_name}: {position:?}/{dimension:?} missing from read_many")
            });
            let chunk = Chunk::decode(records, &db).unwrap_or_else(|e| {
                panic!("{fixture_name}: {position:?}/{dimension:?}: decode failed: {e}")
            });
            check(fixture_name, *position, *dimension, digest_bytes, &chunk);
            total_checked += 1;
        }
    }

    assert!(total_checked > 0, "the check ran against zero chunks");
}

/// A chunk decoded and re-encoded with no actor edits reproduces its `digp` value
/// byte-for-byte: the always-recomputed digest policy must not by itself disturb a chunk
/// nothing touched.
#[test]
fn an_unmodified_chunk_reproduces_its_digest_byte_identically() {
    for_each_digest_bearing_chunk(|fixture_name, position, dimension, digest_bytes, chunk| {
        let encoded = chunk.encode().unwrap();
        match encoded.get(KeyVariant::ActorDigest) {
            Some(new_bytes) => assert_eq!(
                new_bytes, digest_bytes,
                "{fixture_name}: {position:?}/{dimension:?}: unmodified digp did not \
                 round-trip byte-identically"
            ),
            None => assert!(
                digest_bytes.is_empty(),
                "{fixture_name}: {position:?}/{dimension:?}: digp key vanished though its \
                 original value was nonempty"
            ),
        }
    });
}

/// An unmodified chunk reports an empty actor write plan.
#[test]
fn an_unmodified_chunk_has_an_empty_actor_write_plan() {
    for_each_digest_bearing_chunk(|fixture_name, position, dimension, _digest_bytes, chunk| {
        let writes = chunk.encode_actor_writes().unwrap();
        assert!(
            writes.is_empty(),
            "{fixture_name}: {position:?}/{dimension:?}: unmodified chunk produced a nonempty \
             write plan"
        );
    });
}

/// A chunk whose `digp` key is present but already empty on disk keeps that key present (and
/// empty) through an unmodified encode rather than having it deleted: deletion is for a digest
/// that shrank to nothing because actors were removed (see `Chunk::encode_at`), not for a chunk
/// that never had any.
#[test]
fn an_unmodified_chunk_with_an_already_empty_digest_key_keeps_it_present() {
    let (_tmp, db) = support::fixture_named("v1_18_30").open();
    let (position, dimension) = scan(&db).first_with_an_empty_digest();

    let chunk = decode_chunk(&db, position, dimension);
    assert!(chunk.actors().digest_keys().is_empty());

    let encoded = chunk.encode().unwrap();
    assert!(
        encoded.contains(KeyVariant::ActorDigest),
        "an already-empty digp key must not be deleted on an unmodified encode"
    );
    assert!(encoded.get(KeyVariant::ActorDigest).unwrap().is_empty());
}

/// A chunk of `v1_18_30` with every actor removed, and the digest keys it had.
fn chunk_with_every_actor_removed(db: &Database) -> (Chunk, Vec<ActorStorageKey>) {
    let (mut chunk, original_keys) = first_decoded_chunk_with_actors(db);
    for key in &original_keys {
        chunk.actors_mut().remove(key);
    }
    assert!(chunk.actors().digest_keys().is_empty());
    (chunk, original_keys)
}

/// Removing every actor a chunk has (rather than one of several) deletes the `digp` key entirely
/// on encode, unlike the always-empty chunk of the previous test, which keeps its key.
#[test]
fn removing_every_actor_deletes_the_digest_key_entirely() {
    let (_tmp, db) = support::fixture_named("v1_18_30").open();
    let (chunk, _original_keys) = chunk_with_every_actor_removed(&db);

    let encoded = chunk.encode().unwrap();
    assert!(
        !encoded.contains(KeyVariant::ActorDigest),
        "digp key should have been deleted once every actor was removed"
    );
}

/// Removing every actor lists every one of their records for deletion.
#[test]
fn removing_every_actor_lists_all_their_records_for_deletion() {
    let (_tmp, db) = support::fixture_named("v1_18_30").open();
    let (chunk, original_keys) = chunk_with_every_actor_removed(&db);

    let writes = chunk.encode_actor_writes().unwrap();
    let mut deletions = writes.deletions.clone();
    deletions.sort_unstable();
    let mut expected = original_keys;
    expected.sort_unstable();
    assert_eq!(deletions, expected);
}

/// A real `v1_18` chunk with a nonempty legacy `0x32` list, with its legacy entities migrated
/// under the keys `0..n` (big-endian): the chunk, the keys and the migrated count.
fn chunk_with_migrated_legacy_entities(db: &Database) -> (Chunk, Vec<ActorStorageKey>, usize) {
    let (position, dimension) = scan(db).first_with_legacy_entities();

    let mut chunk = decode_chunk(db, position, dimension);
    let legacy_count = chunk.actors().legacy.len();
    assert!(legacy_count > 0);
    assert!(chunk.actors().digest_keys().is_empty());

    let keys: Vec<ActorStorageKey> = (0..legacy_count as u64).map(u64::to_be_bytes).collect();
    let migrated = chunk.migrate_legacy_entities(keys.clone()).unwrap();
    (chunk, keys, migrated)
}

/// `Chunk::migrate_legacy_entities` gives each of a real chunk's legacy inline `0x32` entities
/// the caller-supplied key, in order, and empties the legacy list.
#[test]
fn migrating_legacy_entities_gives_each_the_supplied_key_in_order() {
    let (_tmp, db) = support::fixture_named("v1_18").open();
    let (chunk, keys, migrated) = chunk_with_migrated_legacy_entities(&db);

    assert_eq!(migrated, keys.len());
    assert!(chunk.actors().legacy.is_empty());
    assert_eq!(chunk.actors().digest_keys(), keys);
}

/// After a migration the encoded chunk no longer has its legacy `0x32` record, and has a `digp`
/// record.
#[test]
fn migrating_legacy_entities_clears_the_0x32_record_on_encode() {
    let (_tmp, db) = support::fixture_named("v1_18").open();
    let (chunk, _keys, _migrated) = chunk_with_migrated_legacy_entities(&db);

    let encoded = chunk.encode().unwrap();
    assert!(
        !encoded.contains(KeyVariant::Entity),
        "the legacy 0x32 record must be cleared after migration"
    );
    assert!(encoded.contains(KeyVariant::ActorDigest));
}

/// Every migrated entity shows up as an `actorprefix` upsert, with no deletions.
#[test]
fn migrating_legacy_entities_plans_an_upsert_for_each() {
    let (_tmp, db) = support::fixture_named("v1_18").open();
    let (chunk, keys, _migrated) = chunk_with_migrated_legacy_entities(&db);

    let writes = chunk.encode_actor_writes().unwrap();
    assert_eq!(writes.upserts.len(), keys.len());
    assert!(writes.deletions.is_empty());
}

/// Removes the first actor of the first chunk with actors in `v1_18_30` through
/// `Level::put_chunk`, with no `Chunk::encode_actor_writes` call by the caller. Returns the
/// level (still open), the chunk, the removed key and the digest length before the removal.
fn remove_an_actor_through_put_chunk(
    tmp: &tempfile::TempDir,
) -> (Level, ChunkPosition, Dimension, ActorStorageKey, usize) {
    let mut level = Level::open_rw(support::world_dir(tmp)).unwrap();
    let (position, dimension, original_keys) = first_chunk_with_actors(level.raw());
    let removed_key = original_keys[0];

    assert!(
        level
            .raw()
            .get(actorprefix_key_bytes(&removed_key))
            .unwrap()
            .is_some(),
        "the actorprefix record must exist before the edit"
    );

    let mut chunk = level.chunk(dimension, position).unwrap().unwrap();
    chunk.actors_mut().remove(&removed_key);
    let _report = level.put_chunk(dimension, position, &chunk).unwrap();

    (level, position, dimension, removed_key, original_keys.len())
}

/// Removing an actor and calling `Level::put_chunk` deletes the removed actor's `actorprefix`
/// record from the database.
#[test]
fn level_put_chunk_deletes_a_removed_actors_record() {
    let tmp = support::unpack_fixture(&support::fixture_named("v1_18_30"));
    let (level, _position, _dimension, removed_key, _original_len) =
        remove_an_actor_through_put_chunk(&tmp);

    assert!(
        level
            .raw()
            .get(actorprefix_key_bytes(&removed_key))
            .unwrap()
            .is_none(),
        "put_chunk must have deleted the removed actor's actorprefix record"
    );
}

/// The removal reached disk, not only the in-memory `Chunk`: a freshly reopened level has the
/// shrunk digest and no record for the removed actor.
#[test]
fn a_removed_actor_stays_removed_after_reopening_the_level() {
    let tmp = support::unpack_fixture(&support::fixture_named("v1_18_30"));
    let (position, dimension, removed_key, original_len) = {
        let (level, position, dimension, removed_key, original_len) =
            remove_an_actor_through_put_chunk(&tmp);
        drop(level);
        (position, dimension, removed_key, original_len)
    };

    let level = Level::open(support::world_dir(&tmp)).unwrap();
    let reopened = level.chunk(dimension, position).unwrap().unwrap();
    let new_keys = reopened.actors().digest_keys();
    assert_eq!(new_keys.len(), original_len - 1);
    assert!(!new_keys.contains(&removed_key));
    assert!(
        level
            .raw()
            .get(actorprefix_key_bytes(&removed_key))
            .unwrap()
            .is_none(),
        "the deletion must have survived a reopen"
    );
}

/// `Level::remove_chunk` deletes the removed chunk's own `actorprefix` records along with the
/// rest of its `ChunkRecords` group: every storage key its `digp` named, not merely the group.
#[test]
fn level_remove_chunk_deletes_its_own_actor_records_too() {
    let tmp = support::unpack_fixture(&support::fixture_named("v1_18_30"));
    let mut level = Level::open_rw(support::world_dir(&tmp)).unwrap();

    let (position, dimension, original_keys) = first_chunk_with_actors(level.raw());
    assert!(!original_keys.is_empty());

    for storage_key in &original_keys {
        assert!(
            level
                .raw()
                .get(actorprefix_key_bytes(storage_key))
                .unwrap()
                .is_some(),
            "actorprefix {storage_key:02x?} must exist before remove_chunk"
        );
    }

    level.remove_chunk(dimension, position).unwrap();

    assert!(level.chunk(dimension, position).unwrap().is_none());
    for storage_key in &original_keys {
        assert!(
            level
                .raw()
                .get(actorprefix_key_bytes(storage_key))
                .unwrap()
                .is_none(),
            "actorprefix {storage_key:02x?} survived remove_chunk"
        );
    }
}
