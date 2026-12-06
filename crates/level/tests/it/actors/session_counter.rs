//! `LevelSettings::{next_actor_session_id, reserve_actor_session_id}` and
//! `Level::reserve_actor_session_id`: the actor counter kept in `level.dat`.
//!
//! - The corpus fact the counter is built on: in every real world that has actors with a
//!   decodable `UniqueID`, `next_actor_session_id()` is one below the lowest `UniqueID >> 32`
//!   in use. It holds for the worlds with `actorprefix` records (the three fixtures and the 1.26
//!   seed world) and, checked separately, for the ten legacy worlds whose entities are inline
//!   `0x32` records.
//! - The plumbing: reserving a session id advances the counter, persists immediately (not
//!   deferred to `Level::save`) and is seen by a fresh reopen of the same `db/`; a reservation
//!   is refused, not wrapped, once the counter is exhausted at `i32::MIN`, and on a read-only
//!   handle.

use crate::common as support;

use super::scan::{
    SEED_WORLD, actorprefix_records, open_world, read_settings, scan, session_of, unique_id,
};

use std::collections::HashSet;
use std::path::Path;

use bedrock_level::actor::decode_legacy_entities;
use bedrock_level::db::Database;
use bedrock_level::error::Error;
use bedrock_level::level::Level;
use bedrock_level::settings::LevelSettings;

/// The lowest (most negative) `UniqueID >> 32` session id among the `actorprefix` records of
/// `db`. `None` if no record has a `Long` `UniqueID`.
fn min_session_id_in_use(db: &Database) -> Option<i32> {
    actorprefix_records(db)
        .iter()
        .filter_map(|record| unique_id(&record.value))
        .map(session_of)
        .min()
}

/// The lowest `UniqueID >> 32` session id among the legacy inline `0x32` entities of every chunk
/// in `db`. `None` if no entity has a `Long` `UniqueID`. The counterpart of
/// [`min_session_id_in_use`] for the ten fixtures that predate the `digp`/`actorprefix` scheme.
fn min_session_id_in_use_legacy(db: &Database) -> Option<i32> {
    scan(db)
        .legacy_0x32
        .iter()
        .filter_map(|(_, _, bytes)| decode_legacy_entities(bytes).ok())
        .flatten()
        .filter_map(|entity| unique_id(&entity))
        .map(session_of)
        .min()
}

/// The settings of `v1_18_30`, in memory only.
fn v1_18_30_settings() -> LevelSettings {
    let tmp = support::unpack_fixture(&support::fixture_named("v1_18_30"));
    read_settings(&support::world_dir(&tmp))
}

/// Per-world corpus pin for the worlds with `actorprefix` records: `(world name, expected next
/// session id, expected minimum session id actually used by an actor)`. The 1.26 seed world is
/// the least trivial row: it has five distinct, non-contiguous sessions including a `0`
/// session, where the other worlds' sessions are a contiguous run down from -1.
const WORLDS_WITH_ACTOR_SESSIONS: &[(&str, i32, i32)] = &[
    ("v1_18_30", -5, -4),
    ("v1_19_30", -14, -13),
    ("v1_20_81", -4, -3),
    (SEED_WORLD, -10, -9),
];

/// Per-world corpus pin for the ten legacy `0x32`-only fixtures, which carry no `digp` or
/// `actorprefix` records: `(world name, expected next session id, expected minimum session id
/// actually used by a legacy inline entity)`. Exhaustive over the legacy worlds of the corpus.
const LEGACY_WORLDS_WITH_ACTOR_SESSIONS: &[(&str, i32, i32)] = &[
    ("v1_12", -16, -15),
    ("v1_16", -2, -1),
    ("v1_17_20", -2, -1),
    ("v1_17_20_caves_and_cliffs", -2, -1),
    ("v1_17_40", -2, -1),
    ("v1_17_40_caves_and_cliffs", -2, -1),
    ("v1_17_40_superflat", -2, -1),
    ("v1_18", -13, -12),
    ("v1_18_superflat", -2, -1),
    ("v1_18_updated_superflat", -3, -2),
];

/// For every real world that has actors under the `digp`/`actorprefix` scheme, the
/// settings-derived next session id is exactly one more negative than the most negative session
/// id any of that world's actors uses.
#[test]
fn next_actor_session_id_is_one_below_the_lowest_session_actually_used() {
    for &(name, expected_next, expected_min) in WORLDS_WITH_ACTOR_SESSIONS {
        let (_tmp, world_dir, db) = open_world(name);
        let settings = read_settings(&world_dir);

        let next = settings.next_actor_session_id();
        let min_used =
            min_session_id_in_use(&db).unwrap_or_else(|| panic!("{name}: no actor sessions"));

        assert_eq!(next, expected_next, "{name}: next_actor_session_id");
        assert_eq!(min_used, expected_min, "{name}: min session id in use");
        assert_eq!(
            next,
            min_used - 1,
            "{name}: next_actor_session_id must be exactly one below the lowest session in use"
        );
    }
}

/// The same relationship holds on the legacy `0x32` side of the format, over all ten real
/// fixtures that carry a legacy inline entity with a `UniqueID`: a session id allocated for an
/// inline entity comes from the same `worldStartCount` field, checked here rather than inferred
/// from the modern scheme.
#[test]
fn next_actor_session_id_holds_for_every_legacy_0x32_world() {
    for &(name, expected_next, expected_min) in LEGACY_WORLDS_WITH_ACTOR_SESSIONS {
        let (_tmp, world_dir, db) = open_world(name);
        let settings = read_settings(&world_dir);

        let next = settings.next_actor_session_id();
        let min_used = min_session_id_in_use_legacy(&db)
            .unwrap_or_else(|| panic!("{name}: no legacy actor sessions"));

        assert_eq!(next, expected_next, "{name}: next_actor_session_id");
        assert_eq!(
            min_used, expected_min,
            "{name}: min legacy session id in use"
        );
        assert_eq!(
            next,
            min_used - 1,
            "{name}: next_actor_session_id must be exactly one below the lowest legacy session \
             in use"
        );
    }
}

/// `LevelSettings::reserve_actor_session_id` claims the current `next_actor_session_id` and
/// leaves the counter one further negative, so the next call shows the advanced value rather
/// than handing out the same session twice.
#[test]
fn reserve_actor_session_id_advances_the_in_memory_counter() {
    let mut settings = v1_18_30_settings();

    let before = settings.next_actor_session_id();
    let claimed = settings.reserve_actor_session_id().unwrap();
    let after = settings.next_actor_session_id();

    assert_eq!(claimed, before);
    assert_eq!(after, before - 1);

    let claimed_again = settings.reserve_actor_session_id().unwrap();
    assert_eq!(claimed_again, after);
    assert_eq!(settings.next_actor_session_id(), before - 2);
}

/// Reserves 300 session ids from `settings`, enough to cross a couple of `i32` byte boundaries
/// rather than the single decrement the corpus worlds show.
fn reserve_300(settings: &mut LevelSettings) -> Vec<i32> {
    (0..300)
        .map(|_| settings.reserve_actor_session_id().unwrap())
        .collect()
}

/// Successive reservations are strictly decreasing by exactly one and never repeat, the property
/// that makes the sessions collision-safe.
#[test]
fn successive_session_reservations_decrease_by_one_and_never_repeat() {
    let claimed_ids = reserve_300(&mut v1_18_30_settings());

    for pair in claimed_ids.windows(2) {
        assert_eq!(pair[1], pair[0] - 1);
    }
    assert_eq!(
        claimed_ids.iter().collect::<HashSet<_>>().len(),
        claimed_ids.len()
    );
}

/// The advanced counter round-trips through the on-disk zero-extended encoding: reserving
/// sessions, writing the settings and reading them back gives the same next session id.
#[test]
fn reserve_actor_session_id_round_trips_through_write_and_read() {
    let mut settings = v1_18_30_settings();
    let claimed_ids = reserve_300(&mut settings);

    let mut out = Vec::new();
    settings.write(&mut out).unwrap();
    let reread = LevelSettings::read(out.as_slice()).unwrap();
    assert_eq!(
        reread.next_actor_session_id(),
        *claimed_ids.last().unwrap() - 1
    );
}

/// `reserve_actor_session_id` refuses to hand out a session once the counter is `i32::MIN`, the
/// one value [`i32::checked_sub`] cannot decrement, rather than wrapping to `i32::MAX` and
/// handing out a positive high 32 bits. The refusal leaves the counter untouched. The test
/// seeds `world_start_count` at the boundary (`i32::MIN` zero-extended into the on-disk `i64`)
/// instead of looping billions of times to reach it.
#[test]
fn reserve_actor_session_id_refuses_to_wrap_past_i32_min() {
    let mut settings = v1_18_30_settings();

    settings.world_start_count = i64::from(i32::MIN.cast_unsigned());
    assert_eq!(settings.next_actor_session_id(), i32::MIN);

    let result = settings.reserve_actor_session_id();
    assert!(matches!(result, Err(Error::Invalid(_))));

    assert_eq!(settings.next_actor_session_id(), i32::MIN);
}

/// Reserves one session id on a `Level` opened read-write on `world_dir`; the handle is dropped,
/// without a `Level::save`, before this returns.
fn reserve_on_a_fresh_handle(world_dir: &Path) -> i32 {
    let mut level = Level::open_rw(world_dir).unwrap();
    level.reserve_actor_session_id().unwrap()
}

/// `Level::reserve_actor_session_id` persists `level.dat` immediately, not deferred to
/// `Level::save`: with no `save` call, `level.dat` on disk already holds the counter advanced
/// past the claimed session. `Level` does not expose its `LevelSettings`, so the file is read
/// back from disk; no `Level` handle is open on the world at that point.
#[test]
fn level_reserve_actor_session_id_persists_immediately_without_save() {
    let tmp = support::unpack_fixture(&support::fixture_named("v1_18_30"));
    let world_dir = support::world_dir(&tmp);

    let claimed = reserve_on_a_fresh_handle(&world_dir);

    assert_eq!(
        read_settings(&world_dir).next_actor_session_id(),
        claimed - 1
    );
}

/// A second reservation on a reopened handle continues from the first one's persisted counter
/// and never repeats the first claim. Only one `Level` is open on the world at a time: the
/// `Database` holds an exclusive lock on `db/` for as long as a handle is open.
#[test]
fn a_reopened_level_continues_the_session_counter_without_repeating() {
    let tmp = support::unpack_fixture(&support::fixture_named("v1_18_30"));
    let world_dir = support::world_dir(&tmp);

    let claimed = reserve_on_a_fresh_handle(&world_dir);
    let second = reserve_on_a_fresh_handle(&world_dir);

    assert_eq!(second, claimed - 1);
}

/// `Level::reserve_actor_session_id` refuses to reserve (or write) anything on a read-only
/// handle, like `Level::save` and `Level::put_chunk`.
#[test]
fn level_reserve_actor_session_id_rejects_a_read_only_handle() {
    let tmp = support::unpack_fixture(&support::fixture_named("v1_18_30"));
    let world_dir = support::world_dir(&tmp);

    let before = std::fs::read(world_dir.join("level.dat")).unwrap();

    let mut level = Level::open(&world_dir).unwrap();
    assert!(matches!(
        level.reserve_actor_session_id(),
        Err(Error::Invalid(_))
    ));

    let after = std::fs::read(world_dir.join("level.dat")).unwrap();
    assert_eq!(
        before, after,
        "a rejected reservation must not touch level.dat"
    );
}
