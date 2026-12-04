//! The document around the components: the payload member and its required members, the root's
//! members, strict reading of unknown members and `null`, and where a finding is located.

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_family_biome_server::Biome;
use bedrock_addon_test_support::{assert_located, read_alone};

use super::super::common::{
    base_game, biome, context, document, engine, error_paths, errors, has, load, load_beta, loads,
    only, payload, rejected, with,
};

/// The payload member is `minecraft:biome`.
#[test]
fn a_payload_under_another_key_is_refused() {
    let wrong = r#"{"format_version": "1.26.0", "minecraft:block": {"description": {"identifier": "test:x"}, "components": {}}}"#;
    let found = rejected(wrong, &context());
    assert_eq!(
        error_paths(&found, "core/payload_under_other_key"),
        [""],
        "{found:#?}"
    );
}

/// `description` and `components` are required members of the payload.
#[test]
fn a_payload_without_description_or_components_is_refused() {
    for (payload, missing) in [
        (
            r#"{"description": {"identifier": "test:x"}}"#,
            "minecraft:biome/components",
        ),
        (r#"{"components": {}}"#, "minecraft:biome/description"),
    ] {
        let found = rejected(&document("1.26.30", payload), &context());
        assert_eq!(
            error_paths(&found, "core/missing_required_field"),
            [missing],
            "{payload}: {found:#?}"
        );
    }
}

/// On the raw path of the legacy struct a payload under another key is a missing member.
#[test]
fn the_legacy_struct_misses_a_payload_under_another_key() {
    let legacy = r#"{"format_version": "1.21.110", "minecraft:block": {"description": {"identifier": "test:x"}, "components": {}}}"#;
    let found = rejected(legacy, &context());
    assert_eq!(
        error_paths(&found, "core/missing_required_field"),
        ["minecraft:biome"],
        "{found:#?}"
    );
}

/// A third root member at 1.21.120 or later.
#[test]
fn a_third_root_member_refuses_the_biome() {
    let extra = biome("1.26.0", "test:arrayed", "").replacen('{', r#"{"extra": 1, "#, 1);
    let found = rejected(&extra, &context());
    assert!(has(
        &found,
        |c| matches!(c.id(), "core/document_member_count"),
        Severity::Error,
        "A Minecraft Document must have exactly two members: \"format_version\" and a payload member"
    ));
}

/// A biome with a third root member `"x"`, at `version`.
fn three_members(version: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:biome": {}, "x": 1}}"#,
        payload("test:x", "")
    )
}

/// Below the 1.21.120 release (a pre-release of it included) the third root member is no
/// envelope finding but an unknown member of the legacy struct, which its strict loader refuses
/// (0xfffc); the release itself is the checked envelope.
#[test]
fn a_third_root_member_below_1_21_120_is_an_unknown_member_of_the_legacy_struct() {
    let d = rejected(&three_members("1.21.120-beta.1"), &context());
    assert!(
        d.iter()
            .any(|f| matches!(f.code.id(), "core/unrecognized_field")
                && f.severity == Severity::Error
                && f.location.json_path.to_string() == "x"),
        "{d:#?}"
    );
    assert!(
        !d.iter()
            .any(|f| matches!(f.code.id(), "core/document_member_count"))
    );
    let d = rejected(&three_members("1.21.120"), &context());
    assert!(
        d.iter()
            .any(|f| matches!(f.code.id(), "core/document_member_count"))
    );
}

/// An object given to an identifier would trip a debug assertion if it were `Unsupported`; it
/// is a wrong type at the member.
#[test]
fn an_identifier_that_is_an_object_is_a_type_error_and_no_panic() {
    let d = rejected(
        &document(
            "1.26.30",
            r#"{"description": {"identifier": {}}, "components": {}}"#,
        ),
        &context(),
    );
    let found: Vec<_> = d
        .iter()
        .filter(|f| matches!(f.code.id(), "core/invalid_type"))
        .collect();
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!(
        found[0].location.json_path.to_string(),
        "minecraft:biome/description/identifier"
    );
}

/// In `[1.21.110, 1.21.120)` a strict-load failure closes with "Invalid Biome file".
#[test]
fn a_strict_failure_below_1_21_120_closes_with_invalid_biome_file() {
    let arrayed = biome("1.21.110", "test:x", "").replacen(r#""1.21.110""#, "[1, 21, 110]", 1);
    let found = rejected(&arrayed, &context());
    assert_eq!(
        error_paths(&found, "core/invalid_type"),
        ["format_version"],
        "{found:#?}"
    );
    assert!(has(
        &found,
        |c| matches!(c.id(), "biome_server/invalid_biome_file"),
        Severity::Error,
        "Invalid Biome file"
    ));
    let humidity = r#""minecraft:humidity": {}"#;
    let found = rejected(&biome("1.21.110", "test:x", humidity), &context());
    let texts: Vec<String> = errors(&found).iter().map(|d| d.code.to_string()).collect();
    assert_eq!(texts.last().map(String::as_str), Some("Invalid Biome file"));
}

/// From 1.21.120 the deserialiser's finding stands alone.
#[test]
fn a_strict_failure_from_1_21_120_stands_alone() {
    let humidity = r#""minecraft:humidity": {}"#;
    let found = rejected(&biome("1.21.120", "test:x", humidity), &context());
    let errors_found = errors(&found);
    assert_eq!(errors_found.len(), 1);
    assert!(matches!(
        errors_found[0].code.id(),
        "core/missing_required_field"
    ));
    assert_eq!(
        errors_found[0].location.json_path.to_string(),
        "minecraft:biome/components/minecraft:humidity/is_humid"
    );
}

/// Every biome slice reads the document through the game's document input
/// with a JSON reader that has no null test for a member (the strict reader for the cereal
/// slices; the legacy parser's reader is the same code), so a member written `null`, an
/// optional one included, is present, fails its type (`0x8`) and refuses the biome. The member is not read as
/// the defaults.
#[test]
fn a_null_member_refuses_the_biome_on_every_slice() {
    for (version, components, at) in [
        (
            "1.21.110",
            r#""minecraft:climate": null"#,
            "minecraft:biome/components/minecraft:climate",
        ),
        (
            "1.21.110",
            r#""minecraft:surface_material_adjustments": {"adjustments": [{"materials": null}]}"#,
            "minecraft:biome/components/minecraft:surface_material_adjustments/adjustments/0/materials",
        ),
        (
            "1.21.120",
            r#""minecraft:climate": {"temperature": null}"#,
            "minecraft:biome/components/minecraft:climate/temperature",
        ),
        (
            "1.26.0",
            r#""minecraft:overworld_height": null"#,
            "minecraft:biome/components/minecraft:overworld_height",
        ),
        (
            "1.26.30",
            r#""minecraft:climate": {"downfall": null}"#,
            "minecraft:biome/components/minecraft:climate/downfall",
        ),
    ] {
        let found = match load(&biome(version, "test:null", components), &context()) {
            Ok(document) => panic!(
                "{version} {components}: loaded, {:#?}",
                document.diagnostics()
            ),
            Err(refused) => refused.diagnostics,
        };
        let typed: Vec<_> = with(&found, |c| matches!(c.id(), "core/invalid_type"));
        assert_eq!(typed.len(), 1, "{version} {components}: {found:#?}");
        assert_eq!(typed[0].severity, Severity::Error);
        assert_eq!(typed[0].location.json_path.to_string(), at, "{version}");
    }
    // The beta slice too.
    let beta = load_beta(
        &biome(
            "beta",
            "test:null",
            r#""minecraft:climate": {"temperature": null}"#,
        ),
        &base_game(),
    )
    .expect_err("refused");
    assert!(
        beta.diagnostics
            .iter()
            .any(|d| matches!(d.code.id(), "core/invalid_type")
                && d.severity == Severity::Error
                && d.location.json_path.to_string()
                    == "minecraft:biome/components/minecraft:climate/temperature"),
        "{:#?}",
        beta.diagnostics
    );
    // A well-formed component says nothing.
    let document = loads(
        &biome(
            "1.21.110",
            "test:null",
            r#""minecraft:climate": {"temperature": 0.8}"#,
        ),
        &context(),
    );
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
}

/// A later struct's component and a 1.20.60-era component in a
/// 1.21.110 biome are unknown components. The legacy parser's `StrictJsonLoader` is built with
/// 0xfffc, so each is an error and the biome is refused, as from 1.21.120.
#[test]
fn an_unknown_component_refuses_a_1_21_110_biome() {
    let text = biome(
        "1.21.110",
        "test:unknown",
        r#""minecraft:village_type": {"type": "desert"}, "minecraft:surface_parameters": {"sea_floor_depth": 7}"#,
    );
    let found = rejected(&text, &context());
    let unrecognized = with(&found, |c| matches!(c.id(), "core/unrecognized_component"));
    let paths: Vec<String> = unrecognized
        .iter()
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(
        paths,
        [
            "minecraft:biome/components/minecraft:village_type",
            "minecraft:biome/components/minecraft:surface_parameters"
        ]
    );
    assert!(unrecognized.iter().all(|d| d.severity == Severity::Error));
}

/// The 1.21.120, 1.26.0 and 1.26.30 slices are registered with
/// `StrictErrorCodes` (0xfffc), so an unknown component (`0x400`) or member (`0x4`) is an
/// error and the document is refused. The legacy slice below 1.21.120 refuses too: its
/// `StrictJsonLoader` is built with 0xfffc.
#[test]
fn an_unknown_component_or_member_refuses_a_biome_from_1_21_120() {
    for version in ["1.21.120", "1.26.0", "1.26.30"] {
        let found = rejected(
            &biome(
                version,
                "test:x",
                r#""demo:mystery": {}, "minecraft:climate": {"temperature": 0.5, "ash": 2.0}"#,
            ),
            &context(),
        );
        let components = with(&found, |c| matches!(c.id(), "core/unrecognized_component"));
        let fields = with(&found, |c| matches!(c.id(), "core/unrecognized_field"));
        assert_eq!(components.len(), 1, "{version}: {found:#?}");
        assert_eq!(
            components[0].location.json_path.to_string(),
            "minecraft:biome/components/demo:mystery"
        );
        assert_eq!(fields.len(), 1, "{version}: {found:#?}");
        assert_eq!(
            fields[0].location.json_path.to_string(),
            "minecraft:biome/components/minecraft:climate/ash"
        );
        assert!(
            components
                .iter()
                .chain(&fields)
                .all(|d| d.severity == Severity::Error),
            "{version}: {found:#?}"
        );
    }
}

/// The beta slice too is the strict beta slice (mask 0xfffc): an unknown component of a
/// `"beta"` biome refuses it, from a base-game pack as from any other.
#[test]
fn an_unknown_component_refuses_a_beta_biome() {
    let text = biome("beta", "test:x", r#""demo:mystery": {}"#);
    let found = load_beta(&text, &base_game()).expect_err("refused");
    let components = with(&found.diagnostics, |c| {
        matches!(c.id(), "core/unrecognized_component")
    });
    assert_eq!(components.len(), 1, "{:#?}", found.diagnostics);
    assert_eq!(components[0].severity, Severity::Error);
    assert_eq!(
        components[0].location.json_path.to_string(),
        "minecraft:biome/components/demo:mystery"
    );
}

/// `environment_attributes` is a member of the beta struct only: in the 1.26.0 slice, read with
/// `StrictErrorCodes` (0xfffc), the engine's input that has it is refused for the unknown member.
#[test]
fn the_engine_s_attributes_outside_the_beta_struct_refuse_the_biome() {
    let found =
        load(&engine("environment_attributes_1_26_0.json"), &context()).expect_err("refused");
    only(
        &found.diagnostics,
        |c| matches!(c.id(), "core/unrecognized_field"),
        "minecraft:biome/environment_attributes",
    );
}

const PATH: &str = "biomes/demo.biome.json";

/// Whether `text` loaded, and its findings, read alone from [`PATH`].
fn read(text: &str) -> (bool, Vec<Diagnostic>) {
    read_alone::<Biome>(PATH, text)
}

#[test]
fn an_unknown_member_s_finding_carries_the_file_and_pack() {
    // Loaded or refused, as the family grades an unknown member.
    let (_, findings) = read(
        r#"{"format_version": "1.21.110", "minecraft:biome": {"description": {"identifier": "demo:a"}, "components": {}}, "extra": 1}"#,
    );
    assert_located(&findings, PATH);
}

#[test]
fn a_refused_biome_s_findings_carry_the_file_and_pack() {
    let (loaded, findings) = read("{");
    assert!(!loaded);
    assert_located(&findings, PATH);
}
