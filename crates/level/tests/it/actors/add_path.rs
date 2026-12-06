//! The full actor-add path: `Level::begin_actor_session` reserves a session and
//! `ChunkActors::add_new` allocates low words under it and derives the key.
//!
//! # Survey backing `ActorSession::FIRST_LOW`
//!
//! In the newest session of each of the four real worlds that carry `actorprefix` data (the
//! least negative one; `0` in the 1.26 seed world), the lowest low word any real actor uses is 1
//! and the low words used are contiguous from there:
//!
//! | World | newest session | low-word min | low-word max | distinct count |
//! | --- | --- | --- | --- | --- |
//! | `v1_18_30` | -1 | 1 | 28 | 28 |
//! | `v1_19_30` | -1 | 1 | 28 | 28 |
//! | `v1_20_81` | -1 | 1 | 25 | 25 |
//! | 1.26 seed | 0 | 1 | 12 | 12 |
//!
//! The newest session of `v1_18_30` and `v1_19_30` holds only `minecraft:painting` records, each
//! low word twice (once formula-A-keyed, once formula-B-keyed, see `actors::storage_key`), so a
//! raw count would read 56; the distinct low words are what is contiguous. Low word 0 never
//! appears in any session of any of the four worlds, nor on the `~local_player` record of the
//! three fixtures that have one with a `UniqueID`: all three store `UniqueID = -8589934591`
//! (session -2, low word 1). That is why `ActorSession` starts its low-word counter at 1, a
//! match to the corpus rather than a correctness requirement.
//!
//! Every session `Level::begin_actor_session` hands out is reserved fresh (the persisted counter
//! is decremented past it), so no real actor can occupy a low word under a session this crate
//! reserves: the session half alone rules out collisions, whatever the low word starts at.

use crate::common as support;

use super::scan::{
    SEED_WORLD, actorprefix_records, embedded_storage_key, low_word_of, open_world, read_settings,
    scan, session_of, unique_id,
};

use std::collections::BTreeSet;
use std::io::Cursor;
use std::path::PathBuf;

use bedrock_level::actor::{
    ActorStorageKey, ChunkActors, actorprefix_key_bytes, derive_storage_key,
};
use bedrock_level::error::Error;
use bedrock_level::level::Level;
use bedrock_level::level_chunk::Chunk;
use bedrock_level::types::ChunkPosition;
use bedrock_shared::world::dimension::Dimension;

/// Per-world corpus pin: `(world, newest session, min low word, max low word, distinct low-word
/// count)`, the survey tabulated in this file's module docs. The 1.26 seed world is not in the
/// fixture index, and its newest session is `0` rather than negative.
const NEWEST_SESSION_LOW_WORDS: &[(&str, i32, i32, i32, usize)] = &[
    ("v1_18_30", -1, 1, 28, 28),
    ("v1_19_30", -1, 1, 28, 28),
    ("v1_20_81", -1, 1, 25, 25),
    (SEED_WORLD, 0, 1, 12, 12),
];

/// Pins the survey table in this file's module docs: the newest session's low words are
/// contiguous from 1, never 0.
#[test]
fn newest_session_low_words_start_at_one_and_are_contiguous() {
    for &(name, expected_session, expected_min, expected_max, expected_distinct) in
        NEWEST_SESSION_LOW_WORDS
    {
        let (_tmp, _world_dir, db) = open_world(name);
        let ids: Vec<i64> = actorprefix_records(&db)
            .iter()
            .filter_map(|record| unique_id(&record.value))
            .collect();

        let newest_session = ids
            .iter()
            .copied()
            .map(session_of)
            .max()
            .unwrap_or_else(|| panic!("{name}: no actor sessions"));
        assert_eq!(newest_session, expected_session, "{name}: newest session");

        let distinct: BTreeSet<i32> = ids
            .iter()
            .copied()
            .filter(|&id| session_of(id) == newest_session)
            .map(low_word_of)
            .collect();
        let min = *distinct.iter().next().unwrap();
        let max = *distinct.iter().next_back().unwrap();
        assert_eq!(min, expected_min, "{name}: newest-session low-word min");
        assert_eq!(max, expected_max, "{name}: newest-session low-word max");
        assert_eq!(
            distinct.len(),
            expected_distinct,
            "{name}: newest-session distinct low-word count"
        );
        assert_eq!(
            usize::try_from(max - min + 1).unwrap(),
            distinct.len(),
            "{name}: newest-session low words are not contiguous"
        );
        assert!(!distinct.contains(&0), "{name}: low word 0 must not appear");
    }
}

/// What `begin_actor_session` did to a fresh copy of `v1_18_30`: the session the counter
/// advertised before the call, the one the call claimed, and the counter `level.dat` holds
/// afterwards.
struct BegunSession {
    advertised: i32,
    claimed: i32,
    persisted_next: i32,
}

fn begin_a_session_on_v1_18_30() -> BegunSession {
    let tmp = support::unpack_fixture(&support::fixture_named("v1_18_30"));
    let world_dir = support::world_dir(&tmp);

    let advertised = read_settings(&world_dir).next_actor_session_id();
    let claimed = {
        let mut level = Level::open_rw(&world_dir).unwrap();
        level.begin_actor_session().unwrap().session()
    };
    let persisted_next = read_settings(&world_dir).next_actor_session_id();

    BegunSession {
        advertised,
        claimed,
        persisted_next,
    }
}

/// `Level::begin_actor_session`'s session is exactly what
/// `LevelSettings::next_actor_session_id` reported before the call.
#[test]
fn begin_actor_session_claims_the_advertised_next_session() {
    let begun = begin_a_session_on_v1_18_30();

    assert_eq!(begun.claimed, begun.advertised);
}

/// `level.dat` on disk shows the counter decremented past the claimed session, as
/// `Level::reserve_actor_session_id` does (`begin_actor_session` is built on it and must not
/// weaken that guarantee).
#[test]
fn begin_actor_session_persists_the_decrement() {
    let begun = begin_a_session_on_v1_18_30();

    assert_eq!(begun.persisted_next, begun.advertised - 1);
}

/// Two `ActorSession::next_unique_id` calls on one session give distinct ids that share the
/// session's high 32 bits and whose low words are sequential, starting at
/// `ActorSession::FIRST_LOW` (1).
#[test]
fn allocating_two_ids_gives_the_same_session_and_sequential_low_words() {
    let tmp = support::unpack_fixture(&support::fixture_named("v1_18_30"));
    let mut level = Level::open_rw(support::world_dir(&tmp)).unwrap();

    let mut session = level.begin_actor_session().unwrap();
    let first = session.next_unique_id().unwrap();
    let second = session.next_unique_id().unwrap();

    assert_ne!(first, second);
    assert_eq!(first >> 32, i64::from(session.session()));
    assert_eq!(second >> 32, i64::from(session.session()));
    assert_eq!(
        low_word_of(first),
        1,
        "first allocated low word must be 1, not 0"
    );
    assert_eq!(low_word_of(second), 2);
}

/// A cow added to a real chunk of `v1_18_30` through `ChunkActors::add_new`, the level it is
/// held in, and what the add allocated.
struct AddedCow {
    _tmp: tempfile::TempDir,
    world_dir: PathBuf,
    level: Level,
    position: ChunkPosition,
    dimension: Dimension,
    chunk: Chunk,
    storage_key: ActorStorageKey,
    /// The session's first allocated `UniqueID`: its session in the high word, low word 1.
    expected_unique_id: i64,
}

/// Opens `v1_18_30` read-write, takes the first chunk with a `digp` key and adds a
/// `minecraft:cow` to it under a freshly begun actor session.
fn add_a_cow_to_a_real_chunk() -> AddedCow {
    let tmp = support::unpack_fixture(&support::fixture_named("v1_18_30"));
    let world_dir = support::world_dir(&tmp);
    let mut level = Level::open_rw(&world_dir).unwrap();

    let (position, dimension, _) = scan(level.raw()).digp.swap_remove(0);
    let mut chunk = level.chunk(dimension, position).unwrap().unwrap();
    let mut session = level.begin_actor_session().unwrap();
    let claimed_session = session.session();

    let mut root = nbtx::Compound::default();
    root.insert(
        "identifier".into(),
        nbtx::Value::String("minecraft:cow".into()),
    );
    let storage_key = chunk
        .actors_mut()
        .add_new(&mut session, nbtx::Value::Compound(root))
        .unwrap();

    AddedCow {
        _tmp: tmp,
        world_dir,
        level,
        position,
        dimension,
        chunk,
        storage_key,
        expected_unique_id: (i64::from(claimed_session) << 32) | 1,
    }
}

/// `ChunkActors::add_new` stamps the added actor with the session's first `UniqueID` and an
/// embedded `StorageKey` equal to the derived key, and names the key in the chunk's digest.
#[test]
fn add_new_stamps_the_unique_id_and_embedded_storage_key() {
    let added = add_a_cow_to_a_real_chunk();

    assert_eq!(
        added.storage_key,
        derive_storage_key(added.expected_unique_id, true)
    );
    assert!(
        added
            .chunk
            .actors()
            .digest_keys()
            .contains(&added.storage_key)
    );

    let resolved = added
        .chunk
        .actors()
        .resolved
        .iter()
        .find(|r| r.storage_key == added.storage_key)
        .expect("newly added actor must be resolved in this chunk's actor set");
    assert_eq!(unique_id(&resolved.value), Some(added.expected_unique_id));
    assert_eq!(
        embedded_storage_key(&resolved.value),
        Some(added.storage_key.as_slice())
    );
}

/// After `Level::put_chunk` and a reopen, the record is found under the derived key with the
/// `UniqueID` and the embedded `StorageKey` still equal to that key, and the reopened chunk's
/// digest names it.
#[test]
fn add_new_persists_through_put_chunk_and_reopen() {
    let AddedCow {
        _tmp,
        world_dir,
        mut level,
        position,
        dimension,
        chunk,
        storage_key,
        expected_unique_id,
    } = add_a_cow_to_a_real_chunk();

    let _report = level.put_chunk(dimension, position, &chunk).unwrap();

    drop(level);
    let level = Level::open(&world_dir).unwrap();

    let record_bytes = level
        .raw()
        .get(actorprefix_key_bytes(&storage_key))
        .unwrap()
        .expect("the added actor's record must be findable under its derived key after reopen");
    let mut cursor = Cursor::new(record_bytes.as_ref());
    let decoded: nbtx::Value = nbtx::from_le_bytes(&mut cursor).unwrap();
    assert_eq!(unique_id(&decoded), Some(expected_unique_id));
    assert_eq!(
        embedded_storage_key(&decoded),
        Some(storage_key.as_slice()),
        "the embedded StorageKey must survive the round trip"
    );

    let reopened_chunk = level.chunk(dimension, position).unwrap().unwrap();
    assert!(
        reopened_chunk.actors().digest_keys().contains(&storage_key),
        "the reopened chunk's digp digest must name the new actor's storage key"
    );
}

/// `ChunkActors::add_new` refuses a record that already has a `UniqueID` and leaves the actors
/// untouched, never silently overwriting an existing id.
#[test]
fn add_new_refuses_a_record_that_already_has_a_unique_id() {
    let tmp = support::unpack_fixture(&support::fixture_named("v1_18_30"));
    let mut level = Level::open_rw(support::world_dir(&tmp)).unwrap();
    let mut session = level.begin_actor_session().unwrap();

    let mut chunk_actors = ChunkActors::default();
    let mut root = nbtx::Compound::default();
    root.insert("UniqueID".into(), nbtx::Value::Long(-42));
    let record = nbtx::Value::Compound(root);

    let err = chunk_actors
        .add_new(&mut session, record)
        .expect_err("a record that already has a UniqueID must be refused");
    assert!(matches!(err, Error::Invalid(_)));
    assert!(chunk_actors.is_empty());
}

/// `Level::begin_actor_session` refuses to reserve (or write) anything on a read-only handle,
/// like `Level::reserve_actor_session_id`, and leaves `level.dat` untouched.
#[test]
fn begin_actor_session_rejects_a_read_only_handle() {
    let tmp = support::unpack_fixture(&support::fixture_named("v1_18_30"));
    let world_dir = support::world_dir(&tmp);

    let before = std::fs::read(world_dir.join("level.dat")).unwrap();

    let mut level = Level::open(&world_dir).unwrap();
    assert!(matches!(
        level.begin_actor_session(),
        Err(Error::Invalid(_))
    ));

    let after = std::fs::read(world_dir.join("level.dat")).unwrap();
    assert_eq!(
        before, after,
        "a rejected begin_actor_session must not touch level.dat"
    );
}
