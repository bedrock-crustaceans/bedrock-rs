//! `format_version` handling: the chain of structs, what each version selects, the floor and
//! the ceiling, the beta document, malformed versions, and the components and members a
//! version does not have yet.

use bedrock_addon_core::diagnostic::{Code, Disposition, Kind, Phase, Severity};
use bedrock_addon_core::version::{ENGINE_VERSION, FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{
    EnvelopeCheck, Family, MissingVersion, RangeModel, Selection, VersionChain, check_chain, select,
};
use bedrock_addon_family_biome_client::BiomeClient;
use bedrock_addon_family_biome_client::history::{self, BiomeClientFamily, BiomeClientHistory};

use crate::common::{
    BETA, PATH, base_game, beta_apis, biome, context, count, document, fixture, fixtures, has,
    has_at, load, load_beta, loads, no_parser, path, rejected, texts,
};

/// The chain's versions, in order.
const VERSIONS: [(u16, u16, u16); 7] = [
    (1, 21, 40),
    (1, 21, 70),
    (1, 21, 90),
    (1, 21, 100),
    (1, 21, 110),
    (1, 21, 120),
    (1, 21, 130),
];

/// What `version` selects.
fn selects(version: &str) -> Selection {
    select::<BiomeClientFamily>(&FormatVersionInput::parse(version).expect("a version"))
}

/// The version one patch above the engine's.
fn above_the_engine() -> String {
    format!(
        "{}.{}.{}",
        ENGINE_VERSION.major,
        ENGINE_VERSION.minor,
        ENGINE_VERSION.patch + 1
    )
}

/// The chain is well formed, holds seven structs from the floor 1.21.40 to 1.21.130, and its
/// last range is closed at the engine version.
#[test]
fn the_chain_runs_from_1_21_40_to_1_21_130() {
    check_chain::<BiomeClientFamily>().expect("the chain is well formed");
    let versions: Vec<_> = VERSIONS
        .iter()
        .map(|&(a, b, c)| FormatVersion::new(a, b, c))
        .collect();
    assert_eq!(
        <BiomeClientHistory as VersionChain<BiomeClientFamily>>::VERSIONS,
        versions.as_slice()
    );
    assert_eq!(
        <BiomeClientFamily as Family>::RANGE_MODEL,
        RangeModel::ClosedToEngine
    );
    assert_eq!(
        <BiomeClientFamily as Family>::FLOOR,
        FormatVersion::new(1, 21, 40)
    );
}

#[test]
fn the_chain_has_a_beta_struct() {
    const HAS_BETA: bool = <BiomeClientHistory as VersionChain<BiomeClientFamily>>::HAS_BETA;
    let has_beta = HAS_BETA;
    assert!(has_beta);
}

/// A document without a version is refused, and from 1.21.130 the document is checked as a
/// Minecraft document.
#[test]
fn the_envelope_needs_a_version_and_is_checked_from_1_21_130() {
    assert!(matches!(
        <BiomeClientFamily as Family>::ENVELOPE.missing,
        MissingVersion::Reject { .. }
    ));
    assert_eq!(
        <BiomeClientFamily as Family>::ENVELOPE.check,
        EnvelopeCheck::From(FormatVersion::new(1, 21, 130))
    );
}

#[test]
fn each_version_selects_the_struct_whose_range_holds_it() {
    for (index, &(a, b, c)) in VERSIONS.iter().enumerate() {
        assert_eq!(selects(&format!("{a}.{b}.{c}")), Selection::Struct(index));
        if index > 0 {
            // The version just below a struct's belongs to the struct before it.
            assert_eq!(
                selects(&format!("{a}.{b}.{}", c - 1)),
                Selection::Struct(index - 1)
            );
        }
    }
    // Vanilla's 1.26.0 and 1.26.30 stamps, up to the engine, are 1.21.130 documents.
    assert_eq!(selects("1.26.0"), Selection::Struct(6));
    assert_eq!(selects(&ENGINE_VERSION.to_string()), Selection::Struct(6));
    assert_eq!(selects(&above_the_engine()), Selection::Unsupported);
    assert_eq!(selects("1.21.39"), Selection::BelowFloor);
    assert_eq!(selects("1.21.40-beta.1"), Selection::BelowFloor);
}

/// A version and the test of the struct it selects.
type Case = (&'static str, fn(&BiomeClientHistory) -> bool);

/// The struct of each version of the chain.
const CASES: [Case; 7] = [
    ("1.21.40", |any| {
        matches!(any, BiomeClientHistory::V1_21_40(_))
    }),
    ("1.21.70", |any| {
        matches!(any, BiomeClientHistory::V1_21_70(_))
    }),
    ("1.21.90", |any| {
        matches!(any, BiomeClientHistory::V1_21_90(_))
    }),
    ("1.21.100", |any| {
        matches!(any, BiomeClientHistory::V1_21_100(_))
    }),
    ("1.21.110", |any| {
        matches!(any, BiomeClientHistory::V1_21_110(_))
    }),
    ("1.21.120", |any| {
        matches!(any, BiomeClientHistory::V1_21_120(_))
    }),
    ("1.21.130", |any| {
        matches!(any, BiomeClientHistory::V1_21_130(_))
    }),
];

/// `parse_as_written` gives the struct the version selects.
#[test]
fn parsing_as_written_gives_the_struct_the_version_selects() {
    let cx = context();
    for (version, is_variant) in CASES {
        let text = crate::common::as_written_document(version);
        let as_written = BiomeClient::parse_as_written(&path(), text.as_bytes(), &cx)
            .unwrap_or_else(|r| panic!("{version}: {r}"));
        assert!(is_variant(as_written.value()), "{version}");
        assert_eq!(
            as_written.value().parsed_version(),
            FormatVersion::new(1, 21, version[5..].parse().unwrap())
        );
    }
}

/// A document below 1.21.130 keeps its `format_version` and identifier as written.
#[test]
fn a_legacy_struct_keeps_its_format_version_as_written() {
    let as_written = BiomeClient::parse_as_written(
        &path(),
        crate::common::LEGACY_1_21_45.as_bytes(),
        &context(),
    )
    .unwrap();
    let BiomeClientHistory::V1_21_40(biome) = as_written.value() else {
        panic!("a 1.21.40 struct");
    };
    assert_eq!(biome.format_version, "1.21.45");
    assert_eq!(biome.description.identifier.as_str(), "plains");
}

/// An unknown member of a legacy document's root or payload is an error of its strict legacy
/// loader (0xfffc) and refuses it.
#[test]
fn an_unknown_member_refuses_a_legacy_document_parsed_as_written() {
    let unknown = r#"{"format_version": "1.21.45", "minecraft:client_biome": {"description": {"identifier": "plains"}, "components": {}, "tag": 1}, "note": [1]}"#;
    let refused = BiomeClient::parse_as_written(&path(), unknown.as_bytes(), &context())
        .expect_err("refused");
    for at in ["/minecraft:client_biome/tag", "/note"] {
        assert!(
            has_at(
                &refused.diagnostics,
                |c| matches!(c.id(), "core/unrecognized_field"),
                Severity::Error,
                at,
            ),
            "{at}: {:?}",
            texts(&refused.diagnostics)
        );
    }
}

/// A beta document with no components and no attributes.
fn empty_beta() -> String {
    document(
        "beta",
        r#"{"description": {"identifier": "myns:glade"}, "components": {}, "environment_attributes": {}}"#,
    )
}

#[test]
fn a_beta_document_parses_as_written_as_the_beta_struct() {
    let text = empty_beta();
    for cx in [beta_apis(), base_game()] {
        let as_written = BiomeClient::parse_as_written(&path(), text.as_bytes(), &cx).unwrap();
        assert!(matches!(as_written.value(), BiomeClientHistory::Beta(_)));
    }
}

/// The stable document has no parser for a beta document, so the beta struct is never
/// upgraded into one.
#[test]
fn a_beta_document_cannot_be_upgraded_to_a_stable_document() {
    let text = empty_beta();
    for cx in [beta_apis(), base_game()] {
        let as_written = BiomeClient::parse_as_written(&path(), text.as_bytes(), &cx).unwrap();
        let refused = history::upgrade(as_written, &cx).expect_err("refused");
        assert!(
            has(
                &refused.diagnostics,
                no_parser,
                Severity::Error,
                "unsupported version: no parser available for version beta",
            ),
            "{:?}",
            texts(&refused.diagnostics)
        );
    }
}

#[test]
fn a_beta_document_parsed_as_written_needs_a_base_game_pack_or_the_beta_apis() {
    let text = empty_beta();
    let refused =
        BiomeClient::parse_as_written(&path(), text.as_bytes(), &context()).expect_err("refused");
    assert!(
        has_at(
            &refused.diagnostics,
            |c| matches!(c.id(), "core/beta_format_version"),
            Severity::Error,
            "/format_version",
        ),
        "{:?}",
        texts(&refused.diagnostics)
    );
}

/// The beta document follows retail 1.26.45; vanilla 1.26.20 has no beta parser. Outside a
/// base-game pack it needs the Beta APIs toggle.
#[test]
fn a_beta_document_needs_a_base_game_pack_or_the_beta_apis() {
    let text = document("beta", BETA);
    let refused = load_beta(&text, &context()).unwrap_err().diagnostics;
    assert!(
        has(
            &refused,
            |c| matches!(c.id(), "core/beta_format_version"),
            Severity::Error,
            "Using a beta format_version is only allowed for base packs or when the BetaApis toggle is enabled.",
        ),
        "{:?}",
        texts(&refused)
    );
}

#[test]
fn a_beta_document_is_not_marked_upgraded() {
    let text = document("beta", BETA);
    for cx in [beta_apis(), base_game()] {
        let loaded = load_beta(&text, &cx).unwrap_or_else(|r| panic!("{r}"));
        assert!(!loaded.version().upgraded);
    }
}

/// The stable document's parser has no parser for the `beta` version.
#[test]
fn the_stable_parser_has_none_for_a_beta_document() {
    let text = document("beta", BETA);
    for cx in [beta_apis(), base_game()] {
        let stable = rejected(&text, &cx);
        assert!(has(
            &stable,
            no_parser,
            Severity::Error,
            "unsupported version: no parser available for version beta",
        ));
    }
}

#[test]
fn a_stable_document_is_no_beta_document() {
    let refused =
        load_beta(&biome("1.21.130", "myns:glade", ""), &beta_apis()).expect_err("refused");
    assert!(
        has(
            &refused.diagnostics,
            no_parser,
            Severity::Error,
            "unsupported version: no parser available for version 1.21.130",
        ),
        "{:?}",
        texts(&refused.diagnostics)
    );
}

/// The game's document input takes the first textual `format_version`, a number read as its
/// text: `1.26` is 1.26.0, read by the 1.21.130 struct.
#[test]
fn a_numeric_format_version_1_26_is_read_as_1_26_0() {
    let text = biome("X", "myns:glade", "").replace(r#""X""#, "1.26");
    let document = loads(&text, &context());
    assert_eq!(
        document.version().written,
        Some(FormatVersion::new(1, 26, 0))
    );
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 21, 130));
}

/// The number `1.21` is read as its text, 1.21.0: below the floor, the legacy parser's
/// `Cannot load client_biome with format_version 1.21.0`.
#[test]
fn a_numeric_format_version_1_21_is_below_the_floor() {
    let numeric = rejected(
        r#"{"format_version": 1.21, "minecraft:client_biome": {"description": {"identifier": "a:b"}, "components": {}}}"#,
        &context(),
    );
    assert!(
        has(
            &numeric,
            |c| matches!(c.id(), "biome_client/cannot_load"),
            Severity::Error,
            "biomes/demo.client_biome.json: Cannot load client_biome with format_version 1.21.0",
        ),
        "{:?}",
        texts(&numeric)
    );
}

#[test]
fn a_format_version_that_is_no_version_is_refused() {
    for version in [r#""1.21.x""#, "true", r#""""#] {
        let text = format!(
            r#"{{"format_version": {version}, "minecraft:client_biome": {{"description": {{"identifier": "a:b"}}, "components": {{}}}}}}"#
        );
        let found = rejected(&text, &context());
        assert!(
            has(
                &found,
                |c| matches!(c.id(), "biome_client/no_valid_version"),
                Severity::Error,
                "no valid version passed by the caller or found in the input",
            ),
            "{version}: {:?}",
            texts(&found)
        );
    }
}

#[test]
fn a_document_without_a_format_version_is_refused() {
    let found = rejected(
        r#"{"minecraft:client_biome": {"description": {"identifier": "a:b"}, "components": {}}}"#,
        &context(),
    );
    assert!(
        has(
            &found,
            |c| matches!(c.id(), "core/no_valid_version"),
            Severity::Error,
            "no valid version passed by the caller or found in the input",
        ),
        "{:?}",
        texts(&found)
    );
}

/// From 1.0.0 to the floor the legacy parser refuses a document in its own words; the floor
/// itself loads.
#[test]
fn a_version_below_the_1_21_40_floor_cannot_load() {
    for version in ["1.21.30", "1.0.0", "1.21.39"] {
        let found = rejected(&biome(version, "minecraft:plains", ""), &context());
        assert!(
            has(
                &found,
                |c| matches!(c.id(), "biome_client/cannot_load"),
                Severity::Error,
                &format!("{PATH}: Cannot load client_biome with format_version {version}"),
            ),
            "{:?}",
            texts(&found)
        );
    }
    loads(&biome("1.21.40", "minecraft:plains", ""), &context());
}

/// Below the legacy slice no parser covers the version.
#[test]
fn a_version_below_1_0_0_has_no_parser() {
    for version in ["0.9.0", "0.99.99"] {
        let found = rejected(&biome(version, "minecraft:plains", ""), &context());
        assert!(
            has(
                &found,
                no_parser,
                Severity::Error,
                &format!("unsupported version: no parser available for version {version}"),
            ),
            "{:?}",
            texts(&found)
        );
    }
}

/// The last range ends at the engine version, inclusive.
#[test]
fn the_last_range_ends_at_the_engine_version() {
    loads(
        &biome(&ENGINE_VERSION.to_string(), "minecraft:plains", ""),
        &context(),
    );
    let above = above_the_engine();
    let found = rejected(&biome(&above, "minecraft:plains", ""), &context());
    assert!(has(
        &found,
        no_parser,
        Severity::Error,
        &format!("unsupported version: no parser available for version {above}"),
    ));
}

/// Vanilla's 1.26 stamps load because the last range ends at the engine version.
/// `ENGINE_VERSION` is a constant of core, so a stamp above it is shown from the other side:
/// vanilla's `dappled_forest` is stamped 1.26.50 and loads, restamped with the engine version
/// itself it loads, and one patch above it has no parser.
#[test]
fn a_vanilla_sample_restamped_above_the_engine_version_has_no_parser() {
    let sample = fixture("vanilla_samples_1_26_50/dappled_forest.client_biome.json");
    assert!(sample.contains(r#""format_version": "1.26.50""#));
    loads(&sample, &base_game());
    let engine = ENGINE_VERSION.to_string();
    let text = sample.replace("1.26.50", &engine);
    loads(&text, &base_game());
    let above = above_the_engine();
    let found = rejected(&text.replace(&engine, &above), &base_game());
    let hits: Vec<_> = found.iter().filter(|d| no_parser(&d.code)).collect();
    assert_eq!(hits.len(), 1, "{:?}", texts(&found));
    assert_eq!(hits[0].severity, Severity::Error);
    assert_eq!(hits[0].location.json_path.to_string(), "format_version");
    assert_eq!(
        hits[0].code.to_string(),
        format!("unsupported version: no parser available for version {above}")
    );
}

/// Retail's 1.26.0 and 1.26.30 stamps are below the engine version.
#[test]
fn retail_s_1_26_stamps_are_below_the_engine_version() {
    for (_, text) in fixtures("retail_1_26_stamps") {
        let version = loads(&text, &base_game()).version().written.unwrap();
        assert!(version <= ENGINE_VERSION && version.minor == 26);
    }
}

/// Of the game's 1.26.50 sample packs two client biomes are stamped 1.26.
#[test]
fn two_vanilla_samples_are_stamped_1_26() {
    let mut stamps = Vec::new();
    for (name, text) in fixtures("vanilla_samples_1_26_50") {
        let loaded = load(&text, &base_game()).unwrap_or_else(|r| panic!("{name}: {r}"));
        if loaded.version().written.is_some_and(|v| v.minor == 26) {
            stamps.push(name);
        }
    }
    assert_eq!(
        stamps,
        [
            "dappled_forest.client_biome.json",
            "sulfur_caves.client_biome.json"
        ]
    );
}

/// Retail's 1.26.0 and 1.26.30 files are read by the 1.21.130 struct, not upgraded. (Their
/// fogs and the server's biome list are the linking pass's.)
#[test]
fn retail_s_1_26_files_are_read_by_the_1_21_130_struct() {
    for (name, text) in fixtures("retail_1_26_stamps") {
        let loaded = load(&text, &base_game()).unwrap_or_else(|r| panic!("{name}: {r}"));
        assert_eq!(
            loaded.version().parsed_as,
            FormatVersion::new(1, 21, 130),
            "{name}"
        );
        assert!(!loaded.version().upgraded, "{name}");
    }
}

/// The drop-4 ice caves is a 1.26.0 document, read by the 1.21.130 struct without an upgrade.
#[test]
fn the_drop_4_ice_caves_is_not_upgraded() {
    let document = loads(&fixture("drop4/ice_caves.client_biome.json"), &base_game());
    assert!(!document.version().upgraded);
}

/// A version between two structs' is read by the older one, with an information that the
/// version is unusual.
#[test]
fn a_version_between_1_21_120_and_1_21_130_is_read_by_the_1_21_120_struct() {
    for version in ["1.21.125", "1.21.121", "1.21.129"] {
        let loaded = loads(
            &biome(
                version,
                "myns:glade",
                r#""minecraft:ambient_sounds": {"addition": {"asset": "a", "chance": 0.5}}"#,
            ),
            &context(),
        );
        assert_eq!(loaded.version().parsed_as, FormatVersion::new(1, 21, 120));
        assert!(has_at(
            loaded.diagnostics(),
            |c| matches!(c.id(), "core/unusual_format_version"),
            Severity::Info,
            "/format_version",
        ));
    }
}

#[test]
fn a_struct_s_own_version_is_not_unusual() {
    for version in ["1.21.120", "1.21.130", "1.21.110"] {
        let loaded = loads(&biome(version, "myns:glade", ""), &context());
        assert_eq!(
            count(loaded.diagnostics(), |c| matches!(
                c.id(),
                "core/unusual_format_version"
            )),
            0,
            "{version}"
        );
    }
}

/// A pre-release orders before its release: `1.21.130-beta.1` is a legacy document.
#[test]
fn a_prerelease_is_read_by_the_struct_before_its_release() {
    let loaded = loads(&biome("1.21.130-beta.1", "myns:glade", ""), &context());
    assert_eq!(loaded.version().parsed_as, FormatVersion::new(1, 21, 120));
    assert_eq!(
        count(loaded.diagnostics(), |c| matches!(
            c.id(),
            "core/prerelease_format_version"
        )),
        1
    );
}

/// The finding of a component or member a version does not have yet.
fn unsupported(code: &Code) -> bool {
    code.kind() == Kind::UnsupportedVersion
}

/// A component written below its first version is refused with the version it needs, a finding
/// of the parse, and loads from that version. The game's strict load calls the component
/// unknown instead; we name the version, and the document is not loaded either way.
#[test]
fn a_component_before_its_first_version_is_refused() {
    for (version, component, body, since) in [
        (
            "1.21.100",
            "minecraft:precipitation",
            r#"{"ash": 1.0}"#,
            "1.21.110",
        ),
        (
            "1.21.109",
            "minecraft:precipitation",
            r#"{"ash": 1.0}"#,
            "1.21.110",
        ),
        (
            "1.21.69",
            "minecraft:atmosphere_identifier",
            r#"{"atmosphere_identifier": "a"}"#,
            "1.21.70",
        ),
        (
            "1.21.40",
            "minecraft:color_grading_identifier",
            r#"{"color_grading_identifier": "a"}"#,
            "1.21.70",
        ),
        (
            "1.21.40",
            "minecraft:dry_foliage_color",
            r##"{"color": "#102030"}"##,
            "1.21.70",
        ),
        (
            "1.21.40",
            "minecraft:lighting_identifier",
            r#"{"lighting_identifier": "a"}"#,
            "1.21.70",
        ),
        (
            "1.21.40",
            "minecraft:water_identifier",
            r#"{"water_identifier": "a"}"#,
            "1.21.70",
        ),
        (
            "1.21.120",
            "minecraft:cubemap_identifier",
            r#"{"cubemap_identifier": "a"}"#,
            "1.21.130",
        ),
    ] {
        let found = rejected(
            &biome(version, "myns:glade", &format!(r#""{component}": {body}"#)),
            &context(),
        );
        assert!(
            has(
                &found,
                unsupported,
                Severity::Error,
                &format!(
                    "To use component '{component}', use json format version {since} or higher"
                ),
            ),
            "{version} {component}: {:?}",
            texts(&found)
        );
        assert!(
            found
                .iter()
                .filter(|f| unsupported(&f.code))
                .all(|f| f.phase == Phase::Parse),
            "{version} {component}"
        );
    }
    loads(
        &biome(
            "1.21.110",
            "myns:glade",
            r#""minecraft:precipitation": {"ash": 1.0}"#,
        ),
        &context(),
    );
    loads(
        &biome(
            "1.21.70",
            "myns:glade",
            r##""minecraft:atmosphere_identifier": {"atmosphere_identifier": "a"},
               "minecraft:color_grading_identifier": {"color_grading_identifier": "a"},
               "minecraft:dry_foliage_color": {"color": "#102030"},
               "minecraft:lighting_identifier": {"lighting_identifier": "a"},
               "minecraft:water_identifier": {"water_identifier": "a"}"##,
        ),
        &context(),
    );
}

/// The finding of a component below its first version is the one error of its kind, at the
/// component.
#[test]
fn a_component_before_its_first_version_is_one_error_at_the_component() {
    let found = rejected(
        &biome(
            "1.21.100",
            "myns:glade",
            r#""minecraft:precipitation": {"ash": 1.0}"#,
        ),
        &context(),
    );
    crate::common::one_error(
        &found,
        |c| matches!(c.id(), "core/use_format_version"),
        "minecraft:client_biome/components/minecraft:precipitation",
    );
}

/// A member a later struct added is, in an older document, the error vanilla's strict loader
/// raises, a finding of the parse and no unknown member besides; from its version it is read.
#[test]
fn a_member_before_its_first_version_is_refused() {
    for (below, since, component, member, value) in [
        (
            "1.21.69",
            "1.21.70",
            "biome_music",
            "music_definition",
            r#""m""#,
        ),
        (
            "1.21.109",
            "1.21.110",
            "biome_music",
            "underwater_music",
            "true",
        ),
        (
            "1.21.99",
            "1.21.100",
            "grass_appearance",
            "grass_is_shaded",
            "true",
        ),
        (
            "1.21.119",
            "1.21.120",
            "ambient_sounds",
            "underwater_addition",
            r#"{"asset": "a", "chance": 0.5}"#,
        ),
        (
            "1.21.119",
            "1.21.120",
            "ambient_sounds",
            "underwater_loop",
            r#""l""#,
        ),
        (
            "1.21.119",
            "1.21.120",
            "ambient_sounds",
            "underwater_mood",
            r#""m""#,
        ),
    ] {
        let body = format!(r#""minecraft:{component}": {{"{member}": {value}}}"#);
        let found = rejected(&biome(below, "myns:glade", &body), &context());
        assert!(
            has_at(
                &found,
                |c| matches!(c.id(), "core/use_format_version"),
                Severity::Error,
                &format!("/minecraft:client_biome/components/minecraft:{component}/{member}"),
            ) && has(
                &found,
                |_| true,
                Severity::Error,
                &format!(
                    "To use field '{component}.{member}', use json format version {since} or higher"
                ),
            ),
            "{below} {member}: {:?}",
            texts(&found)
        );
        // One finding for the member: it is not also an unknown member.
        assert_eq!(
            count(&found, |c| {
                matches!(c.kind(), Kind::UnknownMember(Disposition::Kept))
            }),
            0
        );
        assert!(
            found
                .iter()
                .filter(|f| matches!(f.code.id(), "core/use_format_version"))
                .all(|f| f.phase == Phase::Parse),
            "{below} {member}"
        );
        let loaded = loads(&biome(since, "myns:glade", &body), &context());
        assert!(
            loaded
                .diagnostics()
                .iter()
                .all(|d| d.severity < Severity::Warning),
            "{since} {member}: {:?}",
            texts(loaded.diagnostics())
        );
    }
}

/// The `dry_foliage` colour map is a value of the 1.21.70 enum: below it, an enum error.
#[test]
fn the_dry_foliage_colour_map_is_refused_below_1_21_70() {
    let body = r#""minecraft:foliage_appearance": {"color": {"color_map": "dry_foliage"}}"#;
    let found = rejected(&biome("1.21.69", "myns:glade", body), &context());
    assert!(
        has_at(
            &found,
            |c| matches!(c.id(), "core/invalid_enum_value"),
            Severity::Error,
            "/minecraft:client_biome/components/minecraft:foliage_appearance/color/color_map",
        ),
        "{:?}",
        texts(&found)
    );
}

/// The game's document input takes the first `"format_version"` key of the text, here the
/// payload's 1.21.40, so the legacy parser reads the document and finds no version at its root:
/// "{}: No `format_version` string found" (the legacy parser's version check), and the document
/// is refused.
#[test]
fn a_nested_format_version_selects_the_legacy_parser_which_finds_none_at_the_root() {
    let text = r#"{"minecraft:client_biome": {"format_version": "1.21.40", "description": {"identifier": "a:b"}, "components": {}}}"#;
    let found = rejected(text, &context());
    assert!(
        found
            .iter()
            .any(|f| matches!(f.code.id(), "biome_client/no_version_string")
                && f.severity == Severity::Error
                && f.location.json_path.to_string() == "format_version"
                && f.code.to_string()
                    == "biomes/demo.client_biome.json: No format_version string found"),
        "{:?}",
        texts(&found)
    );
}
