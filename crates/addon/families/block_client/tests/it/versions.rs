//! What the client makes of
//! `format_version`. Each file has the keys `stone` (gate 1.20.50) and `wool` (gate 1.21.30),
//! so the effective version shows in how they are read.

use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_block_client::{
    BLOCKS_JSON_DEFAULT_VERSION, BLOCKS_JSON_MAX_FORMAT_VERSION, BlocksClient,
};
use std::fmt::Write as _;

use crate::common::{E, Found, I, W, file_at, load_one, ours, six, vanilla};

const NOT_GIVEN: &str = "Warning: The blocks.json \"format_version\" field was not given. \"format_version\" 1.1.0 will be used.";
const INVALID: &str = "Warning: The blocks.json \"format_version\" field is invalid. \"format_version\" 1.1.0 will be used.";

/// The invalid-version warning at `format_version`.
fn invalid() -> Found {
    vanilla("block_client/version_invalid", W, "format_version", INVALID)
}

/// The above-the-ceiling warning for the version text `written`.
fn above(written: &str) -> Found {
    vanilla(
        "block_client/version_above_ceiling",
        W,
        "format_version",
        &format!(
            "Warning: The blocks.json \"format_version\": {written} exceeds largest currently supported version: 1.21.40.\"format_version\" 1.1.0 will be used.\n"
        ),
    )
}

/// The split information at the legacy key `key`.
fn split_warning(key: &str) -> Found {
    ours("core/deprecated_member", I, key)
}

/// The old-name error for `wool`.
fn wool_is_an_old_name() -> Found {
    let names: String = [
        "white",
        "orange",
        "magenta",
        "light_blue",
        "yellow",
        "lime",
        "pink",
        "gray",
        "light_gray",
        "cyan",
        "purple",
        "blue",
        "brown",
        "green",
        "red",
        "black",
    ]
    .iter()
    .fold(String::new(), |mut out, colour| {
        write!(out, "\n - minecraft:{colour}_wool").unwrap();
        out
    });
    vanilla(
        "block_client/old_name",
        E,
        "wool",
        &format!(
            "blocks.json file contains a block using an old name that was used for multiple blocks: minecraft:wool. \nPlease use their new names instead: {names}"
        ),
    )
}

const STONE_AND_WOOL: &str = r#""stone": {"textures": "s"}, "wool": {"textures": "w"}"#;

/// How a file with [`STONE_AND_WOOL`] at `version` read its two keys.
#[derive(Debug, PartialEq, Eq)]
enum Read {
    /// Split onto the post-split blocks with `name:<variant>`.
    Split,
    /// Applied to the block of that name.
    Direct,
    /// Skipped.
    Skipped,
}

/// `(stone, wool)` of a file at the JSON `version`, and its findings at warning level or above.
fn read(version: Option<&str>) -> ((Read, Read), Vec<Found>) {
    let text = match version {
        Some(version) => file_at(version, STONE_AND_WOOL),
        None => format!("{{{STONE_AND_WOOL}}}"),
    };
    let loaded = load_one(&text);
    let stone = match (loaded.get("stone"), loaded.get("granite")) {
        (Some(stone), Some(granite)) => {
            assert_eq!(stone.face_textures(), ["s:0"; 6]);
            assert_eq!(granite.face_textures(), ["s:1"; 6]);
            assert_eq!(loaded.textures("polished_andesite"), six("s:6"));
            Read::Split
        }
        (Some(stone), None) => {
            assert_eq!(stone.face_textures(), ["s"; 6]);
            Read::Direct
        }
        (None, _) => Read::Skipped,
    };
    let wool = match (loaded.get("white_wool"), loaded.get("wool")) {
        (Some(white), None) => {
            assert_eq!(white.face_textures(), ["w:0"; 6]);
            assert_eq!(loaded.textures("black_wool"), six("w:15"));
            Read::Split
        }
        (None, Some(_)) => Read::Direct,
        (None, None) => Read::Skipped,
        (Some(_), Some(_)) => panic!("both"),
    };
    ((stone, wool), loaded.found())
}

#[test]
fn a_missing_version_is_1_1_0_with_vanilla_s_warning() {
    let loaded = load_one(r#"{"dirt": {"textures": "x"}}"#);
    // `dirt` is below its 1.21.20 gate: split onto `dirt` and `coarse_dirt`.
    assert_eq!(loaded.textures("dirt"), six("x:0"));
    assert_eq!(loaded.textures("coarse_dirt"), six("x:1"));
    assert_eq!(loaded.registry().len(), 2);
    assert_eq!(
        loaded.found(),
        [
            vanilla("block_client/version_not_given", W, "", NOT_GIVEN),
            split_warning("dirt")
        ]
    );
    let version = loaded.block("dirt").version();
    assert_eq!(version.written, None);
    assert_eq!(version.effective, FormatVersion::new(1, 1, 0));
    // The same for the two test keys.
    let (keys, found) = read(None);
    assert_eq!(keys, (Read::Split, Read::Split));
    assert_eq!(found[0].code, "block_client/version_not_given");
}

#[test]
fn a_version_that_is_not_one_is_1_1_0() {
    for version in [
        "7",
        r#""1.21.40.1""#,
        "[1, 21]",
        "true",
        "{}",
        r#""1.21.40 ""#,
        "[1, 21, 40, 0]",
        "[1, -1, 0]",
        "[1, 65536, 0]",
        r#"["1", "21", "40"]"#,
    ] {
        let (keys, found) = read(Some(version));
        assert_eq!(keys, (Read::Split, Read::Split), "{version}");
        assert_eq!(
            found,
            [invalid(), split_warning("stone"), split_warning("wool")],
            "{version}"
        );
    }
}

#[test]
fn the_any_version_star_is_0_0_0_and_gates_like_1_1_0() {
    let (keys, found) = read(Some(r#""*""#));
    assert_eq!(keys, (Read::Split, Read::Split));
    assert_eq!(
        found,
        [invalid(), split_warning("stone"), split_warning("wool")]
    );
    let loaded = load_one(&file_at(r#""*""#, STONE_AND_WOOL));
    assert_eq!(
        loaded.block("stone").version().effective,
        FormatVersion::new(0, 0, 0)
    );
}

#[test]
fn a_partial_version_is_read_as_the_version_it_spells() {
    // The game's warning says 1.1.0 is used, and the client reads 1.21.0: we add an
    // information that says so.
    let partial = ours("core/unusual_format_version", I, "format_version");
    let (keys, found) = read(Some(r#""1.21""#));
    assert_eq!(
        keys,
        (Read::Direct, Read::Split),
        "1.21.0: only stone's gate is passed"
    );
    assert_eq!(found, [invalid(), partial, split_warning("wool")]);
    let loaded = load_one(&file_at(r#""1.21""#, STONE_AND_WOOL));
    assert_eq!(
        loaded.block("stone").version().effective,
        FormatVersion::new(1, 21, 0)
    );
    assert_eq!(
        loaded.block("stone").version().written,
        None,
        "not a whole version"
    );
}

#[test]
fn a_partial_version_above_the_ceiling_is_kept_without_the_ceiling_warning() {
    // `"2"` is 2.0.0: above the ceiling, yet no ceiling warning and no fallback, so `wool` is an old name.
    let partial = ours("core/unusual_format_version", I, "format_version");
    let (keys, found) = read(Some(r#""2""#));
    assert_eq!(keys, (Read::Direct, Read::Skipped));
    assert_eq!(found, [invalid(), partial, wool_is_an_old_name()]);
}

#[test]
fn a_partial_version_below_every_gate_splits() {
    let partial = ours("core/unusual_format_version", I, "format_version");
    let (keys, found) = read(Some(r#""1""#));
    assert_eq!(keys, (Read::Split, Read::Split));
    assert_eq!(
        found,
        [
            invalid(),
            partial,
            split_warning("stone"),
            split_warning("wool")
        ]
    );
}

#[test]
fn the_beta_literal_is_above_the_ceiling() {
    let (keys, found) = read(Some(r#""beta""#));
    assert_eq!(keys, (Read::Split, Read::Split));
    assert_eq!(
        found,
        [
            above("9999.9999.9999-beta"),
            split_warning("stone"),
            split_warning("wool")
        ]
    );
}

#[test]
fn a_version_above_1_21_40_is_read_as_1_1_0_not_as_1_21_40() {
    let loaded = load_one(&file_at(
        r#""1.26.0""#,
        r#""stone": {"textures": "s"}, "granite": {"textures": "g"}"#,
    ));
    // `granite` resolves directly; `stone`, after it in key order, is split (with the split information), and the
    // split's `s:1` is applied to `granite` last.
    assert_eq!(loaded.textures("stone"), six("s:0"));
    assert_eq!(loaded.textures("granite"), six("s:1"));
    assert_eq!(loaded.found(), [above("1.26.0"), split_warning("stone")]);
    let version = loaded.block("stone").version();
    assert_eq!(version.written, Some(FormatVersion::new(1, 26, 0)));
    assert_eq!(version.effective, FormatVersion::new(1, 1, 0));
    // Without a legacy key the warning is all there is.
    let loaded = load_one(&file_at(r#""1.26.0""#, r#""granite": {"textures": "g"}"#));
    assert_eq!(loaded.textures("granite"), six("g"));
    assert_eq!(loaded.found(), [above("1.26.0")]);
}

#[test]
fn the_ceiling_is_1_21_40_and_the_default_1_1_0() {
    assert_eq!(
        BLOCKS_JSON_MAX_FORMAT_VERSION,
        FormatVersion::new(1, 21, 40)
    );
    assert_eq!(BLOCKS_JSON_DEFAULT_VERSION, FormatVersion::new(1, 1, 0));
}

#[test]
fn at_the_ceiling_every_legacy_name_is_an_old_name() {
    let (keys, found) = read(Some(r#""1.21.40""#));
    assert_eq!(keys, (Read::Direct, Read::Skipped));
    assert_eq!(found, [wool_is_an_old_name()]);
}

#[test]
fn one_patch_above_the_ceiling_is_read_as_1_1_0() {
    let (keys, found) = read(Some(r#""1.21.41""#));
    assert_eq!(keys, (Read::Split, Read::Split));
    assert_eq!(found[0], above("1.21.41"));
}

#[test]
fn a_pre_release_of_the_ceiling_is_below_it() {
    // No ceiling warning: read as written.
    let (keys, found) = read(Some(r#""1.21.40-beta.1""#));
    assert_eq!(keys, (Read::Direct, Read::Skipped));
    assert_eq!(found, [wool_is_an_old_name()]);
}

#[test]
fn a_pre_release_above_the_ceiling_is_above_it_and_printed_with_its_tag() {
    let (_, found) = read(Some(r#""1.21.41-rc.2+build""#));
    assert_eq!(found[0], above("1.21.41-rc.2"));
}

#[test]
fn the_array_form_is_a_whole_version() {
    let (keys, found) = read(Some("[1, 21, 40]"));
    assert_eq!(keys, (Read::Direct, Read::Skipped));
    assert_eq!(found.len(), 1);
    let (_, found) = read(Some("[1, 21, 41]"));
    assert_eq!(found[0], above("1.21.41"));
    let (keys, found) = read(Some("[1, 1, 0]"));
    assert_eq!(keys, (Read::Split, Read::Split));
    assert_eq!(
        found,
        [],
        "vanilla's own old files: no warning, no split information"
    );
}

#[test]
fn an_array_version_reads_its_elements_as_jsoncpp_does() {
    // `isConvertibleTo(uintValue)`: a real in range is truncated, a boolean is 0 or 1, `null` 0.
    for (array, effective) in [
        ("[1.9, 21, 40]", FormatVersion::new(1, 21, 40)),
        ("[true, false, null]", FormatVersion::new(1, 0, 0)),
        ("[0, 0, 65535]", FormatVersion::new(0, 0, 65535)),
        // 65536 does not fit: not a version.
        ("[0, 0, 65536]", FormatVersion::new(1, 1, 0)),
        ("[0, -0.5, 0]", FormatVersion::new(1, 1, 0)),
        (r#"[1, "21", 40]"#, FormatVersion::new(1, 1, 0)),
    ] {
        let file = BlocksClient {
            format_version: Some(bedrock_addon_json::from_str_jsonc(array).unwrap()),
            ..BlocksClient::default()
        };
        assert_eq!(file.effective_version(), effective, "{array}");
    }
}

#[test]
fn the_file_type_tells_its_effective_version() {
    let version = |json: &str| {
        BlocksClient {
            format_version: Some(bedrock_addon_json::from_str_jsonc(json).unwrap()),
            ..BlocksClient::default()
        }
        .effective_version()
    };
    assert_eq!(
        BlocksClient {
            format_version: None,
            ..BlocksClient::default()
        }
        .effective_version(),
        FormatVersion::new(1, 1, 0)
    );
    assert_eq!(version(r#""1.21.40""#), FormatVersion::new(1, 21, 40));
    assert_eq!(version(r#""1.20.50""#), FormatVersion::new(1, 20, 50));
    assert_eq!(version(r#""1.26.0""#), FormatVersion::new(1, 1, 0));
    assert_eq!(version(r#""1.21""#), FormatVersion::new(1, 21, 0));
    assert_eq!(version(r#""2""#), FormatVersion::new(2, 0, 0));
    assert_eq!(version(r#""*""#), FormatVersion::new(0, 0, 0));
    assert_eq!(version(r#""beta""#), FormatVersion::new(1, 1, 0));
    assert_eq!(version("7"), FormatVersion::new(1, 1, 0));
}

#[test]
fn a_new_file_carries_the_one_version_at_which_no_legacy_name_is_split() {
    assert_eq!(
        BlocksClient::new().effective_version(),
        FormatVersion::new(1, 21, 40)
    );
    assert_eq!(BlocksClient::FORMAT_VERSION, FormatVersion::new(1, 21, 40));
}

#[test]
fn the_default_file_is_the_new_file() {
    assert_eq!(BlocksClient::default(), BlocksClient::new());
    assert_eq!(
        BlocksClient::default().effective_version(),
        BLOCKS_JSON_MAX_FORMAT_VERSION
    );
}
