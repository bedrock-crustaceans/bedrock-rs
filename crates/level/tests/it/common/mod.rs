//! Shared support for the integration tests: selecting the imported test-world fixtures by
//! capability instead of hardcoding a single world (`tests/fixtures/index.json` says what each
//! fixture is and where it came from), and one helper per way of opening a world on disk.
//!
//! A directory the helpers return holds the world until the `TempDir` drops, and a `Database`
//! keeps no reference back to it, so the caller must keep the `TempDir` alive for as long as the
//! `Database` or `Level` is in use. A `Level` opens its own `Database` handle on `db/`, which
//! holds an exclusive lock: a test that wants a `Level` must not also hold an open `Database`
//! on the same directory.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use bedrock_addon_json::{Value, from_str_jsonc};
use bedrock_level::chunk::ChunkRecords;
use bedrock_level::db::Database;
use bedrock_level::key::{Key, KeyVariant};
use bedrock_level::level::Level;
use bedrock_level::level_chunk::Chunk;
use bedrock_level::types::ChunkPosition;
use bedrock_shared::world::dimension::Dimension;
use flate2::read::GzDecoder;
use tar::Archive;

/// Shared bit-packing helpers for property tests that build canonical
/// paletted-storage bytes by hand. See the module's own doc comment.
pub mod bit_packing;
/// A shared primitive-typed NBT leaf generator for property tests. See the
/// module's own doc comment.
pub mod nbt;

/// One row of `tests/fixtures/index.json`: what the tests select a fixture by, without opening
/// it.
#[derive(Debug, Clone)]
pub struct Fixture {
    pub name: String,
    pub tarball: String,
    pub header_storage_version: i32,
    /// Dimension names (`"overworld"`, `"nether"`, `"end"`), not
    /// `bedrock_shared::world::dimension::Dimension`: the index is JSON, and
    /// that type has no string conversion to key a map with or print as a
    /// value, so plain strings stay the on-disk representation here too.
    pub dimensions: Vec<String>,
    /// Chunk versions actually present, from scanning `0x2c`/`0x76` records.
    pub chunk_versions: Vec<u8>,
    /// Per-dimension `[min_y, max_y)` block range spanned by the subchunks
    /// actually present, not the dimension's theoretical engine bound.
    pub subchunk_height_range: BTreeMap<String, [i32; 2]>,
    pub capabilities: Capabilities,
}

#[derive(Debug, Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "mirrors the capabilities object of the fixture index"
)]
pub struct Capabilities {
    pub paletted: bool,
    pub negative_y: bool,
    pub biomes_2d: bool,
    pub biomes_3d: bool,
}

fn member<'a>(object: &'a Value, key: &str) -> &'a Value {
    object
        .get(key)
        .unwrap_or_else(|| panic!("fixture index: no member {key:?}"))
}

fn text(value: &Value) -> String {
    let text = value.as_str().expect("fixture index: a string");
    text.to_owned()
}

fn int<T: TryFrom<i64>>(value: &Value) -> T {
    let int = value.as_i64().and_then(|int| T::try_from(int).ok());
    int.unwrap_or_else(|| panic!("fixture index: not an integer in range: {value:?}"))
}

fn flag(object: &Value, key: &str) -> bool {
    let flag = member(object, key).as_bool();
    flag.unwrap_or_else(|| panic!("fixture index: {key:?} is not a boolean"))
}

fn list(value: &Value) -> &[Value] {
    value.as_array().expect("fixture index: an array")
}

impl Fixture {
    fn of(row: &Value) -> Self {
        let capabilities = member(row, "capabilities");
        let ranges = member(row, "subchunk_height_range");
        Self {
            name: text(member(row, "name")),
            tarball: text(member(row, "tarball")),
            header_storage_version: int(member(row, "header_storage_version")),
            dimensions: list(member(row, "dimensions")).iter().map(text).collect(),
            chunk_versions: list(member(row, "chunk_versions"))
                .iter()
                .map(int)
                .collect(),
            subchunk_height_range: ranges
                .as_object()
                .expect("fixture index: an object")
                .iter()
                .map(|(dimension, range)| {
                    let range = list(range);
                    (dimension.clone(), [int(&range[0]), int(&range[1])])
                })
                .collect(),
            capabilities: Capabilities {
                paletted: flag(capabilities, "paletted"),
                negative_y: flag(capabilities, "negative_y"),
                biomes_2d: flag(capabilities, "biomes_2d"),
                biomes_3d: flag(capabilities, "biomes_3d"),
            },
        }
    }
}

impl Fixture {
    /// Extracts this fixture's tarball into a fresh `TempDir` and opens its database; the
    /// caller must hold onto the `TempDir` for as long as the `Database` is in use.
    ///
    /// # Panics
    ///
    /// Panics if the temporary directory cannot be created, the tarball
    /// cannot be read or unpacked, or the database in it cannot be opened.
    pub fn open(&self) -> (tempfile::TempDir, Database) {
        let tmp = unpack_fixture(self);
        let db_path = world_dir(&tmp).join("db");
        let db = Database::open(db_path.to_str().unwrap())
            .unwrap_or_else(|e| panic!("{}: failed to open database: {e}", self.name));
        (tmp, db)
    }

    /// Path to this fixture's `level.dat`, given the `TempDir` an earlier
    /// call to [`Self::open`] extracted it into.
    pub fn level_dat_path(tmp: &tempfile::TempDir) -> PathBuf {
        world_dir(tmp).join("level.dat")
    }
}

/// The checked-in fixture called `name` in `index.json`.
///
/// # Panics
///
/// Panics if the index has no such fixture.
pub fn fixture_named(name: &str) -> Fixture {
    fixtures()
        .into_iter()
        .find(|f| f.name == name)
        .unwrap_or_else(|| panic!("{name} fixture is part of the checked-in fixture set"))
}

fn unpack_tarball(tarball: &Path, into: &Path) {
    let tar_gz = File::open(tarball).unwrap_or_else(|e| panic!("{}: {e}", tarball.display()));
    Archive::new(GzDecoder::new(tar_gz))
        .unpack(into)
        .unwrap_or_else(|e| panic!("{}: failed to unpack: {e}", tarball.display()));
}

/// Unpacks `fixture`'s tarball into a fresh `TempDir` without opening anything on it: the world
/// is `world_dir(&tmp)`, for a test that hands the directory to [`Level::open`].
///
/// # Panics
///
/// Panics if the temporary directory cannot be created or the tarball cannot be unpacked.
pub fn unpack_fixture(fixture: &Fixture) -> tempfile::TempDir {
    let tmp = tempfile::tempdir().expect("failed to create temp dir");
    unpack_tarball(
        &Path::new("tests/fixtures").join(&fixture.tarball),
        tmp.path(),
    );
    tmp
}

/// The world directory (`level.dat` and `db/`) inside what [`unpack_fixture`] returned.
pub fn world_dir(unpacked: &tempfile::TempDir) -> PathBuf {
    unpacked.path().join("world")
}

/// Unpacks `fixture` and opens a [`Level`] on its world.
///
/// # Panics
///
/// Panics if the fixture cannot be unpacked or the level cannot be opened.
pub fn open_fixture_level(fixture: &Fixture) -> (tempfile::TempDir, Level) {
    let tmp = unpack_fixture(fixture);
    let level = Level::open(world_dir(&tmp))
        .unwrap_or_else(|e| panic!("{}: Level::open failed: {e}", fixture.name));
    (tmp, level)
}

/// Unpacks the 1.26 seed world (`tests/fixtures/level.tar.gz`, not in `index.json`) into a fresh
/// `TempDir`: the world is `seed_world_dir(&tmp)`.
///
/// # Panics
///
/// Panics if the temporary directory cannot be created or the tarball cannot be unpacked.
pub fn unpack_seed_world() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().expect("failed to create temp dir");
    unpack_tarball(Path::new("tests/fixtures/level.tar.gz"), tmp.path());
    tmp
}

/// The world directory (`level.dat` and `db/`) inside what [`unpack_seed_world`] returned.
pub fn seed_world_dir(unpacked: &tempfile::TempDir) -> PathBuf {
    unpacked.path().join("debug")
}

/// Unpacks the 1.26 seed world and opens its database.
///
/// # Panics
///
/// Panics if the seed world cannot be unpacked or its database cannot be opened.
pub fn open_seed_world() -> (tempfile::TempDir, Database) {
    let tmp = unpack_seed_world();
    let db_path = seed_world_dir(&tmp).join("db");
    let db = Database::open(db_path.to_str().unwrap()).expect("failed to open the seed database");
    (tmp, db)
}

/// A fresh, empty database in its own temp directory, to write into and read straight back.
///
/// # Panics
///
/// Panics if the temporary directory or the database cannot be created.
pub fn open_fresh_db() -> (tempfile::TempDir, Database) {
    let tmp = tempfile::tempdir().expect("failed to create temp dir");
    let db_path = tmp.path().join("db");
    let db = Database::open(db_path.to_str().unwrap()).expect("failed to create fresh database");
    (tmp, db)
}

/// Every `(name, tmp, db)` the corpus offers: the thirteen imported fixtures, then the
/// separately-shipped 1.26 seed world as `"1_26_seed"`.
///
/// # Panics
///
/// Panics if a fixture cannot be unpacked or opened.
pub fn open_all_worlds() -> Vec<(String, tempfile::TempDir, Database)> {
    let mut worlds = Vec::new();
    for fixture in fixtures() {
        let (tmp, db) = fixture.open();
        worlds.push((fixture.name.clone(), tmp, db));
    }
    let (tmp, db) = open_seed_world();
    worlds.push(("1_26_seed".to_string(), tmp, db));
    worlds
}

/// The value of every record under a key of kind `variant` in `db`, in scan order.
///
/// # Panics
///
/// Panics if the database cannot be iterated.
pub fn scan_values(db: &Database, variant: KeyVariant) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let mut keys = db.keys().expect("iterate database");
    for kv in &mut keys {
        let key_bytes = kv.key();
        let mut cursor = Cursor::new(key_bytes.as_ref());
        let Ok(key) = Key::deserialize(&mut cursor) else {
            continue;
        };
        if key.data == variant {
            out.push(kv.value().as_ref().to_vec());
        }
    }
    out
}

/// Writes `records` into a fresh database and decodes the chunk straight back, to check what an
/// encoding actually round-trips to.
///
/// # Panics
///
/// Panics if the records cannot be written, read back or decoded.
pub fn round_trip_through_fresh_db(
    records: &ChunkRecords,
    position: ChunkPosition,
    dimension: Dimension,
) -> Chunk {
    let (_dir, db) = open_fresh_db();
    records.write(&db).expect("write encoded records");
    let read_back = ChunkRecords::read(&db, position, dimension)
        .expect("read back")
        .expect("round-tripped chunk is missing entirely");
    Chunk::decode(read_back, &db).expect("decode round-tripped chunk")
}

/// Parses `tests/fixtures/index.json`. Panics on any parse failure -- the
/// index is checked-in data generated alongside the fixtures, not user
/// input -- and panics if it parses to zero fixtures, since an empty
/// checked-in fixture set is always a bug and every caller here assumes at
/// least one fixture exists.
///
/// # Panics
///
/// Panics if the index cannot be read or parsed, or holds no fixtures.
pub fn fixtures() -> Vec<Fixture> {
    let path = "tests/fixtures/index.json";
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let index = from_str_jsonc(&text).unwrap_or_else(|e| panic!("{path}: failed to parse: {e}"));
    let fixtures: Vec<Fixture> = list(member(&index, "fixtures"))
        .iter()
        .map(Fixture::of)
        .collect();
    assert!(!fixtures.is_empty(), "{path}: parsed to zero fixtures");
    fixtures
}
