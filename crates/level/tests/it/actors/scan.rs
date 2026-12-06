//! Scans and accessors over the actor records of a world, shared by the actor tests: the `digp`
//! digests, the `actorprefix` records and the legacy inline `0x32` lists, plus the world each
//! test opens them from.

use crate::common as support;

use std::collections::HashSet;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use bedrock_level::actor::{
    ActorStorageKey, decode_actor_digest, decode_actor_record, encode_actor_digest,
    parse_actorprefix_key,
};
use bedrock_level::chunk::ChunkRecords;
use bedrock_level::db::Database;
use bedrock_level::key::{Key, KeyVariant};
use bedrock_level::settings::LevelSettings;
use bedrock_level::types::ChunkPosition;
use bedrock_shared::world::dimension::Dimension;

/// The name [`open_world`] gives the 1.26 seed world (`tests/fixtures/level.tar.gz`), which is
/// not a row of the fixture index.
pub const SEED_WORLD: &str = "1_26_seed";

/// Unpacks the fixture called `name` (or the seed world, for [`SEED_WORLD`]) and opens its
/// database: the `TempDir` that holds it, the world directory (`level.dat` and `db/`) and the
/// database.
pub fn open_world(name: &str) -> (tempfile::TempDir, PathBuf, Database) {
    if name == SEED_WORLD {
        let (tmp, db) = support::open_seed_world();
        let dir = support::seed_world_dir(&tmp);
        (tmp, dir, db)
    } else {
        let (tmp, db) = support::fixture_named(name).open();
        let dir = support::world_dir(&tmp);
        (tmp, dir, db)
    }
}

/// The settings of the `level.dat` in `world_dir`.
pub fn read_settings(world_dir: &Path) -> LevelSettings {
    let level_dat = std::fs::read(world_dir.join("level.dat")).expect("read level.dat");
    LevelSettings::read(level_dat.as_slice()).expect("settings read")
}

/// One per-chunk key: the chunk it belongs to and its raw value.
pub type ChunkValue = (ChunkPosition, Dimension, Vec<u8>);

/// Everything the actor tests need from one pass over a world's `digp`, `actorprefix` and
/// legacy `0x32` keys, in scan order.
pub struct ActorScan {
    /// Every `digp` key, empty or not.
    pub digp: Vec<ChunkValue>,
    /// `(storage key, raw value)` for every `actorprefix` key.
    pub actorprefix: Vec<(ActorStorageKey, Vec<u8>)>,
    /// Every legacy `0x32` (inline entity list) key.
    pub legacy_0x32: Vec<ChunkValue>,
}

impl ActorScan {
    /// The first chunk whose `digp` digest names at least one actor.
    pub fn first_with_actors(&self) -> &ChunkValue {
        self.digp
            .iter()
            .find(|(_, _, bytes)| !bytes.is_empty())
            .expect("the world has at least one chunk with a nonempty digp digest")
    }

    /// The first chunk whose `digp` key is present but empty.
    pub fn first_with_an_empty_digest(&self) -> (ChunkPosition, Dimension) {
        let (position, dimension, _) = self
            .digp
            .iter()
            .find(|(_, _, bytes)| bytes.is_empty())
            .expect("the world has at least one chunk with an empty digp digest");
        (*position, *dimension)
    }

    /// The first chunk with a nonempty legacy `0x32` list.
    pub fn first_with_legacy_entities(&self) -> (ChunkPosition, Dimension) {
        let (position, dimension, _) = self
            .legacy_0x32
            .iter()
            .find(|(_, _, bytes)| !bytes.is_empty())
            .expect("the world has at least one chunk with a nonempty 0x32 record");
        (*position, *dimension)
    }

    /// Every `actorprefix` storage key present, whichever digest names it.
    pub fn actorprefix_keys(&self) -> HashSet<ActorStorageKey> {
        self.actorprefix.iter().map(|(key, _)| *key).collect()
    }
}

pub fn scan(db: &Database) -> ActorScan {
    let mut digp = Vec::new();
    let mut actorprefix = Vec::new();
    let mut legacy_0x32 = Vec::new();

    let mut keys = db.keys().expect("iterate database");
    for kv in &mut keys {
        let key_bytes = kv.key();
        let raw = key_bytes.as_ref();
        let mut cursor = Cursor::new(raw);
        if let Ok(key) = Key::deserialize(&mut cursor) {
            match key.data {
                KeyVariant::ActorDigest => {
                    digp.push((key.chunk, key.dimension, kv.value().as_ref().to_vec()));
                    continue;
                }
                KeyVariant::Entity => {
                    legacy_0x32.push((key.chunk, key.dimension, kv.value().as_ref().to_vec()));
                    continue;
                }
                _ => {}
            }
        }
        if let Some(storage_key) = parse_actorprefix_key(raw) {
            actorprefix.push((storage_key, kv.value().as_ref().to_vec()));
        }
    }

    ActorScan {
        digp,
        actorprefix,
        legacy_0x32,
    }
}

/// One real `actorprefix` record: its storage key (the key's 8-byte suffix) and its decoded NBT.
pub struct RealRecord {
    pub storage_key: ActorStorageKey,
    pub value: nbtx::Value,
}

/// Every `actorprefix` record in `db`, decoded; none is skipped, so a record that does not
/// decode fails the calling test.
pub fn actorprefix_records(db: &Database) -> Vec<RealRecord> {
    scan(db)
        .actorprefix
        .into_iter()
        .map(|(storage_key, bytes)| RealRecord {
            storage_key,
            value: decode_actor_record(&bytes).expect("every real actorprefix record decodes"),
        })
        .collect()
}

/// The `Long` `UniqueID` of an actor record, if it has one.
pub fn unique_id(value: &nbtx::Value) -> Option<i64> {
    let nbtx::Value::Compound(fields) = value else {
        return None;
    };
    match fields.get("UniqueID".as_bytes()) {
        Some(nbtx::Value::Long(id)) => Some(*id),
        _ => None,
    }
}

/// The session a `UniqueID` packs: its high 32 bits.
pub fn session_of(unique_id: i64) -> i32 {
    // Shifting right by 32 leaves 32 bits, so the cast loses nothing.
    (unique_id >> 32) as i32
}

/// The low word a `UniqueID` packs: its low 32 bits.
pub fn low_word_of(unique_id: i64) -> i32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the low word is the low 32 bits of the unique id"
    )]
    {
        unique_id as i32
    }
}

/// The bytes of `internalComponents.EntityStorageKeyComponent.StorageKey` of an actor record, if
/// it carries one as a string tag.
pub fn embedded_storage_key(value: &nbtx::Value) -> Option<&[u8]> {
    let nbtx::Value::Compound(root) = value else {
        return None;
    };
    let nbtx::Value::Compound(internal) = root.get("internalComponents".as_bytes())? else {
        return None;
    };
    let nbtx::Value::Compound(component) = internal.get("EntityStorageKeyComponent".as_bytes())?
    else {
        return None;
    };
    match component.get("StorageKey".as_bytes())? {
        nbtx::Value::String(key) => Some(key.as_slice()),
        _ => None,
    }
}

/// A storage key that is not in `existing`, for an actor or digest entry that must name no
/// record already in the world.
pub fn unused_storage_key(existing: &HashSet<ActorStorageKey>) -> ActorStorageKey {
    // `existing` holds thousands of keys out of 2^64 possible ones, so the loop does not iterate
    // more than once; it is written to guarantee absence rather than assume it.
    let mut candidate: ActorStorageKey = [0xEE; 8];
    while existing.contains(&candidate) {
        candidate[7] = candidate[7].wrapping_add(1);
    }
    candidate
}

/// A real chunk's records with one storage key appended to its `digp` digest that names no
/// `actorprefix` record: the dangling digest entry no real fixture contains.
pub struct DanglingChunk {
    pub records: ChunkRecords,
    pub position: ChunkPosition,
    pub dimension: Dimension,
    /// The digest the chunk really has.
    pub real_entries: Vec<ActorStorageKey>,
    /// The entry appended to it.
    pub fake_key: ActorStorageKey,
}

/// Builds a [`DanglingChunk`] from the first chunk of `db` that has actors.
pub fn chunk_with_a_dangling_digest_entry(db: &Database) -> DanglingChunk {
    let scan = scan(db);
    let &(position, dimension, ref digest_bytes) = scan.first_with_actors();
    let real_entries = decode_actor_digest(digest_bytes).unwrap();
    let fake_key = unused_storage_key(&scan.actorprefix_keys());

    let mut entries = real_entries.clone();
    entries.push(fake_key);
    let mut records = ChunkRecords::read(db, position, dimension)
        .expect("read chunk records")
        .expect("a chunk found by the scan is readable");
    records.insert(
        Key {
            chunk: position,
            dimension,
            data: KeyVariant::ActorDigest,
        },
        encode_actor_digest(&entries),
    );

    DanglingChunk {
        records,
        position,
        dimension,
        real_entries,
        fake_key,
    }
}

/// The first chunk of `db` whose `digp` digest names actors, and the storage keys of that
/// digest.
pub fn first_chunk_with_actors(db: &Database) -> (ChunkPosition, Dimension, Vec<ActorStorageKey>) {
    let scan = scan(db);
    let &(position, dimension, ref digest_bytes) = scan.first_with_actors();
    (
        position,
        dimension,
        decode_actor_digest(digest_bytes).unwrap(),
    )
}
