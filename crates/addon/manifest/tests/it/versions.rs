//! `format_version`, which picks the reader, and `min_engine_version`, its floor, cap and
//! default, and the members it gates.

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Kind, Severity};
use bedrock_addon_core::pack_identity::PackType;
use bedrock_addon_core::version::{FormatVersion, MinEngineVersion, SemVersion};
use bedrock_addon_manifest::ManifestFormat;

use crate::common::{
    count, fixture, format_2, format_3, format_3_at, has, legacy_with_format, loads, parse,
    rejected, settings_loaded,
};

/// A number below 3 is read as its text by the input (1.9 is 1.9.0, the legacy slice) and
/// then by the legacy parser's integer read, truncated.
#[test]
fn a_real_format_version_below_3_is_truncated_to_its_integer() {
    let format = |text: &str| loads(&legacy_with_format(text)).original_format;
    assert_eq!(format("1.9"), ManifestFormat::V1);
    assert_eq!(format("1"), ManifestFormat::V1);
}

/// A string version below 3.0.0 reaches the legacy parser, which reads a string as 0: the
/// deprecated layout, which this manifest does not have.
#[test]
fn a_string_format_version_below_3_is_read_as_format_0() {
    let diagnostics = rejected(&legacy_with_format("\"2\""));
    assert!(has(
        &diagnostics,
        Severity::Error,
        "header/pack_id",
        |c| matches!(c.id(), "core/missing_property")
    ));
}

#[test]
fn a_format_3_manifest_loads_with_version_strings() {
    let document = loads(&format_3("", ""));
    assert_eq!(document.format, ManifestFormat::V3);
    assert_eq!(document.header.version, SemVersion::new(1, 0, 0));
    assert_eq!(
        document.header.min_engine_version,
        Some(MinEngineVersion::new(1, 26, 20))
    );
    assert_eq!(document.pack_type(), PackType::Resource);
    assert_eq!(
        document.version().written,
        Some(FormatVersion::new(3, 0, 0))
    );
    assert!(document.version().upgraded.eq(&false));
}

/// The game reads the manifest through a `MinecraftDocumentInput`,
/// which reads a number `format_version` as its text:
/// the integer 3 is version 3.0.0, the comprehensive slice, whose bound member is a `u8`;
/// the embedded `ScriptPackSettingsTests` manifests use it and load.
#[test]
fn an_integer_format_version_3_selects_the_comprehensive_reader() {
    let document = loads(&format_3("", ""));
    assert_eq!(document.format, ManifestFormat::V3);
    assert_eq!(document.original_format, ManifestFormat::V3);
    // A number whose text is a version below 3.0.0 stays with the legacy reader.
    let document = loads(&legacy_with_format("2"));
    assert_eq!(document.original_format, ManifestFormat::V2);
}

/// The game reads the manifest through a `MinecraftDocumentInput`, which picks the first
/// textual `format_version`; a value that gives no version is `0x10` "Malformed format
/// version" in the input's log, and the loader returns
/// an invalid result without running a slice: no legacy or comprehensive
/// reader sees the manifest.
#[test]
fn a_format_version_that_gives_no_version_is_malformed_on_both_paths() {
    for (value, builder) in [
        ("true", 2),
        ("false", 2),
        ("null", 2),
        ("{}", 2),
        ("\"abc\"", 2),
        ("\"*\"", 2),
        ("\"03\"", 2),
        ("\"3.0.0.0\"", 3),
        ("[3, 0]", 3),
        ("[2]", 2),
        ("[-1, 0, 0]", 2),
        ("-1", 2),
        ("-255", 2),
    ] {
        let text = if builder == 2 {
            legacy_with_format(value)
        } else {
            format_3_at(value)
        };
        let diagnostics = rejected(&text);
        assert!(
            has(
                &diagnostics,
                Severity::Error,
                "format_version",
                |c| matches!(c.id(), "core/malformed_format_version")
            ),
            "{value}: {diagnostics:#?}"
        );
        assert_eq!(
            diagnostics
                .iter()
                .filter(|d| d.severity == Severity::Error)
                .count(),
            1,
            "{value}: nothing else is read"
        );
    }
}

/// The comprehensive slice ends at 3.0.0: the game's loader
/// keeps `VERSION < currGameVers ? currGameVers : VERSION`, i.e.
/// max(3.0.0, 1.26.60) = 3.0.0, so the slice is [3.0.0, 3.0.0] and no parser takes a later
/// version: "unsupported version: no parser available for version <v>" (the loader),
/// the manifest refused. `"beta"` has no Beta slice either.
#[test]
fn a_format_version_above_3_has_no_parser() {
    let three = format_3("", "");
    assert_eq!(loads(&three).format, ManifestFormat::V3);
    for (value, shown) in [
        ("4", "4.0.0"),
        ("\"3.0.1\"", "3.0.1"),
        ("3.1", "3.1.0"),
        ("258", "258.0.0"),
        ("\"beta\"", "beta"),
    ] {
        let diagnostics = rejected(&three.replacen(
            "\"format_version\": 3",
            &format!("\"format_version\": {value}"),
            1,
        ));
        let expected = core_codes::NO_PARSER_FOR_VERSION.with([shown.to_owned()]);
        assert!(
            diagnostics.iter().any(|d| d.severity == Severity::Error
                && d.location.json_path.to_string() == "format_version"
                && d.code == expected),
            "{value}: {diagnostics:#?}"
        );
        assert_eq!(
            diagnostics
                .iter()
                .filter(|d| d.severity == Severity::Error)
                .count(),
            1,
            "{value}"
        );
    }
}

/// `PackManifestDocument::format_version` is a `u8`, read by
/// the game's strict schema reader: only an unsigned integer below 256 binds; a string, an
/// array or a real that the input read as 3.0.0 fails the bind, a type error under 0xfffc.
#[test]
fn a_format_3_manifest_s_format_version_is_the_integer_3() {
    assert_eq!(loads(&format_3("", "")).format, ManifestFormat::V3);
    for value in ["\"3.0.0\"", "\"3\"", "\"3.0.0+build\"", "[3, 0, 0]", "3.0"] {
        let diagnostics = rejected(&format_3_at(value));
        assert!(
            has(
                &diagnostics,
                Severity::Error,
                "format_version",
                |c| matches!(c.id(), "core/invalid_type")
            ),
            "{value}: {diagnostics:#?}"
        );
    }
}

/// A format-0 manifest logs "Pack Manifest version 0 is deprecated, please
/// include `format_version` 2 in your manifest.json." at content-log level 2.
#[test]
fn a_format_0_manifest_is_told_deprecated_at_level_2() {
    let document = parse(&fixture("malformed/name_empty_fv0.json")).unwrap();
    let found: Vec<_> = document
        .diagnostics()
        .iter()
        .filter(|d| d.code.id() == "core/deprecated_member_worded")
        .collect();
    assert_eq!(found.len(), 1, "{:#?}", document.diagnostics());
    assert_eq!(found[0].severity, Severity::Warning);
    assert_eq!(
        found[0].code,
        core_codes::DEPRECATED_MEMBER_WORDED.with([
            "Pack Manifest version 0 is deprecated, please include format_version 2 in your manifest.json."
        ])
    );
    // a format-1 and a format-2 manifest are not
    for format in ["1", "2"] {
        let text = format_2("", "").replacen(
            "\"format_version\": 2",
            &format!("\"format_version\": {format}"),
            1,
        );
        let document = parse(text.as_bytes()).unwrap_or_else(|r| panic!("{:#?}", r.diagnostics));
        assert!(
            document
                .diagnostics()
                .iter()
                .all(|d| d.code.kind() != Kind::Deprecated),
            "format {format}"
        );
    }
}

#[test]
fn a_format_1_min_engine_version_is_capped_to_1_12_0() {
    let text = legacy_with_format("1").replace("[1, 26, 20]", "[1, 13, 0]");
    let document = loads(&text);
    assert_eq!(
        document.header.min_engine_version,
        Some(MinEngineVersion::FORMAT_1_CAP)
    );
    assert!(has(
        document.diagnostics(),
        Severity::Warning,
        "header/min_engine_version",
        |c| matches!(c.id(), "core/min_engine_version_cap_format_version1")
    ));
    // Below the cap: kept.
    let low = loads(&legacy_with_format("1").replace("[1, 26, 20]", "[1, 12, 0]"));
    assert_eq!(
        low.header.min_engine_version,
        Some(MinEngineVersion::new(1, 12, 0))
    );
}

/// Format 2 has no cap but a floor of 1.13.0.
#[test]
fn a_format_2_min_engine_version_below_1_13_0_is_refused() {
    let diagnostics = rejected(&format_2("", "").replace("[1, 26, 20]", "[1, 12, 0]"));
    assert!(has(
        &diagnostics,
        Severity::Error,
        "header/min_engine_version",
        |c| matches!(c.id(), "core/version_too_low")
    ));
}

#[test]
fn a_format_1_pack_without_min_engine_version_gets_1_2_5() {
    let text = legacy_with_format("1").replace(",\n    \"min_engine_version\": [1, 26, 20]", "");
    let document = loads(&text);
    assert_eq!(
        document.header.min_engine_version,
        Some(MinEngineVersion::FORMAT_1_DEFAULT)
    );
    assert!(document.diagnostics().is_empty());
}

/// Format 2 requires `min_engine_version` from behaviour and resource packs.
#[test]
fn a_format_2_behavior_pack_without_min_engine_version_is_refused() {
    let diagnostics =
        rejected(&format_2("", "").replace(",\n    \"min_engine_version\": [1, 26, 20]", ""));
    assert!(has(
        &diagnostics,
        Severity::Error,
        "header/min_engine_version",
        |c| matches!(c.id(), "core/missing_property")
    ));
}

#[test]
fn a_format_3_min_engine_version_written_as_an_array_is_refused() {
    let legacy_engine = rejected(&format_3("", "").replace("\"1.26.20\"", "[1, 26, 20]"));
    assert!(has(
        &legacy_engine,
        Severity::Error,
        "header/min_engine_version",
        |c| matches!(c.id(), "core/invalid_type")
    ));
}

/// A multiselect needs 1.26.50; this pack declares 1.26.20. The game says nothing of it: an
/// information of ours.
#[test]
fn a_multiselect_in_a_pack_below_1_26_50_is_an_information() {
    let document = settings_loaded("multiselect");
    assert_eq!(
        count(document.diagnostics(), Severity::Info, "settings/0", |c| c
            .id()
            == "core/field_since_engine"),
        1
    );
}
