//! Shared support for selecting imported test-world fixtures by capability
//! instead of hardcoding a single world. Parses `tests/fixtures/index.json`;
//! see `tests/fixtures/README.md` for what each fixture is and where it
//! came from.
//!
//! Every test file declares this module `pub mod support;`: no binary uses
//! all of it, and a public module keeps the helpers one binary leaves unused
//! from counting as dead code there.

use std::collections::BTreeMap;
use std::fs::File;
use std::path::PathBuf;

use bedrock_addon_json::{Value, from_str_jsonc};
use bedrock_level::db::Database;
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
    /// Extracts this fixture's tarball into a fresh `TempDir` and opens its
    /// database, mirroring `open_test_db()` in `test.rs`: the `TempDir`
    /// unlinks its contents on drop and `Database` keeps no reference back
    /// to it, so the caller must hold onto the `TempDir` for as long as the
    /// `Database` is in use -- dropping it early silently truncates whatever
    /// the database can still see to leftover file-descriptor state.
    ///
    /// # Panics
    ///
    /// Panics if the temporary directory cannot be created, the tarball
    /// cannot be read or unpacked, or the database in it cannot be opened.
    pub fn open(&self) -> (tempfile::TempDir, Database) {
        let tmp = tempfile::tempdir().expect("failed to create temp dir");
        let tar_gz_path = format!("tests/fixtures/{}", self.tarball);
        let tar_gz = File::open(&tar_gz_path).unwrap_or_else(|e| panic!("{tar_gz_path}: {e}"));
        let tar = GzDecoder::new(tar_gz);
        Archive::new(tar)
            .unpack(tmp.path())
            .unwrap_or_else(|e| panic!("{tar_gz_path}: failed to unpack: {e}"));

        let db_path = tmp.path().join("world/db");
        let db = Database::open(db_path.to_str().unwrap())
            .unwrap_or_else(|e| panic!("{}: failed to open database: {e}", self.name));
        (tmp, db)
    }

    /// Path to this fixture's `level.dat`, given the `TempDir` an earlier
    /// call to [`Self::open`] extracted it into.
    pub fn level_dat_path(&self, tmp: &tempfile::TempDir) -> PathBuf {
        tmp.path().join("world/level.dat")
    }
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
