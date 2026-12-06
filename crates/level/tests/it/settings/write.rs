//! `LevelSettings::write` against every real fixture world plus the 1.26 seed world
//! (`tests/fixtures/level.tar.gz`): fourteen level.dats, all of which parse strictly.
//!
//! The header's length field is right and a decode-write-decode round trip is semantically equal
//! (`PartialEq`) for every one of them. None comes out byte-identical, so the tests pin exactly
//! which field classes account for that: key presence and key value/tag (see
//! `compound_key_diff`), so an improvement or a regression shows up as a failure asking to be
//! looked at.

use crate::common as support;

use std::io::Cursor;

use bedrock_level::settings::LevelSettings;

/// Every field this crate reads under `#[facet(default)]` (a plain, non-`Option` field that
/// tolerates an absent on-disk key by decoding to its type's default) -- the exhaustive set from
/// `settings.rs`, by on-disk path. `LevelSettings::write` re-emits every one of these explicitly
/// (`false` for a bool, `0.0` for `verticalFlySpeed`) whether or not the source world had it, per
/// the fidelity contract on `LevelSettings::write`'s doc comment. This is the only class of key a
/// round trip through `write` may add that the source did not have.
const DEFAULTED_FIELD_PATHS: &[&str] = &[
    "isCreatedInEditor",
    "isExportedFromEditor",
    "isRandomSeedAllowed",
    "recipesunlock",
    "cheatsEnabled",
    "experimentalgameplay",
    "dolimitedcrafting",
    "projectilescanbreakblocks",
    "freezedamage",
    "respawnblocksexplode",
    "showbordereffect",
    "showtags",
    "showdaysplayed",
    "showrecipemessages",
    "locatorbar",
    "tntexplosiondropdecay",
    "isSingleUseWorld",
    "IsHardcore",
    "PlayerHasDied",
    "HasUncompleteWorldFileOnDisk",
    "BiomeOverride",
    "abilities.verticalFlySpeed",
    "experiments.caves_and_cliffs",
    "experiments.caves_and_cliffs_internal",
    "experiments.armadillo",
    "experiments.updateAnnouncedLive2023",
];

/// Fixture-specific exceptions to "no key present in both trees may change value or tag between
/// the original file and a fresh write": `(fixture name, on-disk key path)` pairs where the
/// source file itself holds a value that is not the canonical encoding of what it decodes to.
///
/// The one known member is `v1_16`'s `CenterMapsToOrigin`, a raw on-disk `Byte(15)`, not
/// `Byte(0)`/`Byte(1)`. nbtx decodes a `bool` from a `Byte` tag as `raw_byte == 1` (any other
/// byte, including `15`, decodes to `false`), and `write` always re-encodes `false` as the
/// canonical `Byte(0)`. This is not a `write` or `read` bug: byte-for-byte fidelity for a value
/// like that belongs to the raw layer, not to this typed struct.
const NON_CANONICAL_VALUE_EXCEPTIONS: &[(&str, &str)] = &[("v1_16", "CenterMapsToOrigin")];

/// Every fixture's `level.dat` bytes, plus the 1.26 seed world's, labeled by name. Reads raw
/// bytes without opening a database, since `LevelSettings` has nothing to do with `db/`.
fn all_level_dats() -> Vec<(String, Vec<u8>)> {
    let mut out: Vec<(String, Vec<u8>)> = support::fixtures()
        .into_iter()
        .map(|fixture| {
            let tmp = support::unpack_fixture(&fixture);
            let data = std::fs::read(support::Fixture::level_dat_path(&tmp))
                .unwrap_or_else(|e| panic!("{}: failed to read level.dat: {e}", fixture.name));
            (fixture.name, data)
        })
        .collect();

    let seed = support::unpack_seed_world();
    let data = std::fs::read(support::seed_world_dir(&seed).join("level.dat"))
        .expect("read seed level.dat");
    out.push(("level.tar.gz (1.26)".to_string(), data));

    out
}

/// Recursively diffs two compounds, dot-joined by path (e.g. `experiments.armadillo`), into three
/// buckets: keys added (present in `after` but not `before`), keys removed (present in `before`
/// but not `after`), and keys present on both sides whose value differs -- an ordinary content
/// change or a tag change on an otherwise-present key (e.g. `List` vs `IntArray`), which key
/// presence alone cannot see. `Value`'s own `PartialEq` decides "differs"; a differing pair
/// recurses only when both sides are still compounds, otherwise it is reported as changed.
fn compound_key_diff(
    before: &nbtx::Value,
    after: &nbtx::Value,
) -> (Vec<String>, Vec<String>, Vec<String>) {
    fn walk(
        prefix: &str,
        before: &nbtx::Value,
        after: &nbtx::Value,
        added: &mut Vec<String>,
        removed: &mut Vec<String>,
        changed: &mut Vec<String>,
    ) {
        let (nbtx::Value::Compound(b), nbtx::Value::Compound(a)) = (before, after) else {
            // Reached via a key present on both sides whose values differ
            // (the caller only recurses on inequality) but where at least
            // one side is no longer a compound -- a tag or leaf-value
            // change, not a shape change.
            changed.push(prefix.trim_end_matches('.').to_string());
            return;
        };
        for key in a.keys() {
            if !b.contains_key(key) {
                added.push(format!("{prefix}{key}"));
            }
        }
        for key in b.keys() {
            if !a.contains_key(key) {
                removed.push(format!("{prefix}{key}"));
            }
        }
        for (key, before_child) in b {
            if let Some(after_child) = a.get(key)
                && before_child != after_child
            {
                walk(
                    &format!("{prefix}{key}."),
                    before_child,
                    after_child,
                    added,
                    removed,
                    changed,
                );
            }
        }
    }

    let mut added = Vec::new();
    let mut removed = Vec::new();
    let mut changed = Vec::new();
    walk("", before, after, &mut added, &mut removed, &mut changed);
    (added, removed, changed)
}

/// Decodes the NBT payload of a level.dat buffer (skipping the 8-byte header), for the
/// key-diffing tests, which want the dynamic `Value` tree rather than the typed struct.
fn decode_payload(data: &[u8]) -> nbtx::Value {
    let mut cursor = Cursor::new(&data[8..]);
    nbtx::from_le_bytes(&mut cursor).expect("payload decodes as NBT")
}

/// Reads `data` as a `level.dat` and writes it back out.
fn rewrite(name: &str, data: &[u8]) -> Vec<u8> {
    let settings = LevelSettings::read(data).unwrap_or_else(|e| panic!("{name}: read: {e}"));
    let mut out = Vec::new();
    settings
        .write(&mut out)
        .unwrap_or_else(|e| panic!("{name}: write: {e}"));
    out
}

/// What a rewrite of one level.dat did to its NBT keys.
struct RewriteDiff {
    name: String,
    byte_identical: bool,
    added: Vec<String>,
    removed: Vec<String>,
    changed: Vec<String>,
}

/// Rewrites every level.dat and diffs the original NBT against the written one.
fn rewrite_diffs() -> Vec<RewriteDiff> {
    all_level_dats()
        .into_iter()
        .map(|(name, data)| {
            let out = rewrite(&name, &data);
            let byte_identical = data == out;
            let (added, removed, changed) = if byte_identical {
                Default::default()
            } else {
                compound_key_diff(&decode_payload(&data), &decode_payload(&out))
            };
            RewriteDiff {
                name,
                byte_identical,
                added,
                removed,
                changed,
            }
        })
        .collect()
}

/// The header's `i32` payload-length field matches the actual NBT byte count
/// `LevelSettings::write` produced, for every fixture.
#[test]
fn header_length_field_matches_payload_for_every_fixture() {
    for (name, data) in all_level_dats() {
        let out = rewrite(&name, &data);

        assert!(
            out.len() >= 8,
            "{name}: written file shorter than the header"
        );
        let declared_len = i32::from_le_bytes(out[4..8].try_into().unwrap());
        assert_eq!(
            usize::try_from(declared_len).unwrap(),
            out.len() - 8,
            "{name}: header payload-length field does not match the actual NBT byte count"
        );
    }
}

/// Decode -> write -> decode reproduces a semantically equal [`LevelSettings`] (`PartialEq`),
/// under strict (`deny-unknown-fields`) decode both times, for every one of the fourteen real
/// level.dats. Strict decode is the crate's default feature set, so it is what every ordinary
/// caller gets, and it makes this also the check that a fresh write decodes at all. This is the
/// round-trip fidelity `LevelSettings::write`'s doc comment commits to; byte identity is not part
/// of that contract (see `no_real_level_dat_round_trips_byte_identical`).
#[test]
fn round_trip_is_semantically_equal_for_every_fixture() {
    let mut checked = 0usize;
    for (name, data) in all_level_dats() {
        let settings =
            LevelSettings::read(data.as_slice()).unwrap_or_else(|e| panic!("{name}: read: {e}"));
        let out = rewrite(&name, &data);

        let round_tripped = LevelSettings::read(out.as_slice())
            .unwrap_or_else(|e| panic!("{name}: strict re-decode of the fresh write failed: {e}"));

        assert_eq!(
            settings, round_tripped,
            "{name}: decode -> write -> decode is not semantically equal"
        );
        checked += 1;
    }
    assert_eq!(
        checked, 14,
        "expected fourteen level.dats (13 fixtures + the 1.26 seed)"
    );
}

/// Every compound in the written output -- the root and every nested one (`abilities`,
/// `experiments`, `world_policies`) -- has its keys in ascending byte order, matching what all
/// fourteen real level.dats use at every nesting depth (see `settings::sort_compound_keys`).
#[test]
fn written_output_is_globally_key_sorted() {
    fn assert_sorted(name: &str, path: &str, value: &nbtx::Value) {
        if let nbtx::Value::Compound(entries) = value {
            let keys: Vec<&[u8]> = entries.keys().map(|k| k.as_slice()).collect();
            let mut sorted = keys.clone();
            sorted.sort_unstable();
            assert_eq!(
                keys, sorted,
                "{name}: compound at {path:?} is not key-sorted in the written output"
            );
            for (key, child) in entries {
                assert_sorted(name, &format!("{path}{key}."), child);
            }
        }
    }

    for (name, data) in all_level_dats() {
        let value = decode_payload(&rewrite(&name, &data));
        assert_sorted(&name, "", &value);
    }
}

/// `Option` fields round-trip absence faithfully (see `LevelSettings::write`'s doc comment), so a
/// write never drops a key the original file had.
#[test]
fn a_write_never_drops_a_key_the_source_had() {
    for diff in rewrite_diffs() {
        assert!(
            diff.removed.is_empty(),
            "{}: write dropped key(s) present in the original: {:?}",
            diff.name,
            diff.removed
        );
    }
}

/// Every key present on both sides whose value or tag differs is one of
/// [`NON_CANONICAL_VALUE_EXCEPTIONS`]. This is the check that caught
/// `lastOpenedWithVersion`/`MinimumCompatibleClientVersion` round-tripping through the wrong NBT
/// tag (`write` emitted `IntArray`, every real level.dat uses `List<Int>`) while the key was
/// present on both sides the whole time; see `pack_game_versions` in `settings.rs`.
#[test]
fn a_write_only_changes_documented_non_canonical_values() {
    for diff in rewrite_diffs() {
        for key in &diff.changed {
            assert!(
                NON_CANONICAL_VALUE_EXCEPTIONS.contains(&(diff.name.as_str(), key.as_str())),
                "{}: write changed key {key:?}'s value/tag, which is not a documented \
                 non-canonical-source exception -- either add ({:?}, {key:?}) to \
                 NON_CANONICAL_VALUE_EXCEPTIONS (if the source file's own bytes are a \
                 non-canonical encoding of the decoded type) or investigate why it diverged",
                diff.name,
                diff.name
            );
        }
    }
}

/// Every key a write adds that the original file lacked is one of [`DEFAULTED_FIELD_PATHS`].
#[test]
fn a_write_only_adds_documented_defaulted_fields() {
    for diff in rewrite_diffs() {
        for key in &diff.added {
            assert!(
                DEFAULTED_FIELD_PATHS.contains(&key.as_str()),
                "{}: write added key {key:?}, which is not in the documented defaulted-field \
                 allowlist -- either extend DEFAULTED_FIELD_PATHS (if this is a genuine new \
                 defaulted field) or investigate why it diverged",
                diff.name
            );
        }
    }
}

/// None of the fourteen real level.dats round-trips byte-identically: every one omits at least
/// one defaulted field that `write` re-emits explicitly, and `v1_16` also carries the one
/// non-canonical byte (see [`NON_CANONICAL_VALUE_EXCEPTIONS`]). Not field reordering
/// (`written_output_is_globally_key_sorted` and the added/removed/changed tests rule that out).
/// If presence tracking for the defaulted fields is added, this fails and the pinned count
/// should be raised instead of the change reverted.
#[test]
fn no_real_level_dat_round_trips_byte_identical() {
    let diffs = rewrite_diffs();
    let byte_identical = diffs.iter().filter(|diff| diff.byte_identical).count();
    assert_eq!(
        byte_identical,
        0,
        "byte-identity rate changed ({byte_identical}/{}) -- update this pinned count rather than \
         leaving it stale",
        diffs.len()
    );
}
