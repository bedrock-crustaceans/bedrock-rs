//! The version chain and the struct a `format_version` selects: the chain's structs, the
//! floor and the ceiling, a missing, prerelease or in-payload version.

use bedrock_addon_core::diagnostic::{Code, Severity};
use bedrock_addon_core::version::{FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{
    Loaded, Selection, VersionChain, check_chain, parse_as_written, select,
};
use bedrock_addon_family_entity_server::{Entity, history};
use bedrock_addon_json::JsonSlice;

use crate::common::{COW, codes, cx, doc, outcome, parse, with_code};

const MINIMAL: &str = r#"{ "description": { "identifier": "demo:x" }, "components": {} }"#;

fn v(text: &str) -> FormatVersion {
    FormatVersionInput::parse(text).unwrap().version.unwrap()
}

#[test]
fn the_chain_is_42_contiguous_structs_from_1_8_0_to_1_26_60() {
    check_chain::<Entity>().expect("a well-formed chain");
    let versions = <history::EntityHistory as VersionChain<Entity>>::VERSIONS;
    let expected = [
        "1.8.0", "1.10.0", "1.11.0", "1.12.0", "1.13.0", "1.15.0", "1.16.0", "1.16.100",
        "1.16.200", "1.17.10", "1.17.20", "1.18.0", "1.18.10", "1.18.20", "1.18.30", "1.19.0",
        "1.19.50", "1.19.60", "1.20.0", "1.20.60", "1.20.70", "1.20.80", "1.21.0", "1.21.10",
        "1.21.20", "1.21.40", "1.21.60", "1.21.70", "1.21.80", "1.21.89", "1.21.90", "1.21.100",
        "1.21.110", "1.21.120", "1.21.130", "1.26.0", "1.26.10", "1.26.20", "1.26.30", "1.26.40",
        "1.26.50", "1.26.60",
    ];
    assert_eq!(versions.len(), 42);
    assert_eq!(versions, expected.map(v).as_slice());
}

#[test]
fn the_chain_has_a_beta_struct() {
    const { assert!(<history::EntityHistory as VersionChain<Entity>>::HAS_BETA) };
}

#[test]
fn a_version_selects_the_struct_whose_range_holds_it() {
    let pick = |text: &str| select::<Entity>(&FormatVersionInput::parse(text).unwrap());
    let versions = <history::EntityHistory as VersionChain<Entity>>::VERSIONS;
    let index = |text: &str| versions.iter().position(|x| *x == v(text)).unwrap();
    assert_eq!(pick("1.8.0"), Selection::Struct(index("1.8.0")));
    assert_eq!(pick("1.9.5"), Selection::Struct(index("1.8.0")));
    assert_eq!(pick("1.14.0"), Selection::Struct(index("1.13.0")));
    assert_eq!(pick("1.21.85"), Selection::Struct(index("1.21.80")));
    assert_eq!(pick("1.21.89"), Selection::Struct(index("1.21.89")));
    assert_eq!(pick("1.26.45"), Selection::Struct(index("1.26.40")));
    assert_eq!(pick("1.26.50"), Selection::Struct(index("1.26.50")));
    assert_eq!(pick("1.7.9"), Selection::BelowFloor);
    assert_eq!(pick("1.26.55"), Selection::Struct(index("1.26.50")));
    assert_eq!(pick("1.26.60"), Selection::Struct(index("1.26.60")));
    assert_eq!(pick("1.26.61"), Selection::Unsupported);
}

#[test]
fn a_document_read_as_written_keeps_the_struct_of_its_version() {
    let text = doc("1.16.0", MINIMAL);
    let parsed = parse_as_written::<Entity>(JsonSlice::new(&text), &cx());
    assert!(matches!(
        parsed.value,
        Some(history::EntityHistory::V1_16_0(_))
    ));
    assert_eq!(parsed.version.parsed_as, v("1.16.0"));
}

/// 1.26.50 is a slice of its own below the newest, 1.26.60 (the `upgrade_v1_26_60` step): a
/// 1.26.50 document is that slice's struct and upgrades to the newest, a 1.26.60 document is
/// the newest itself.
#[test]
fn a_1_26_50_document_is_read_by_its_own_struct_below_1_26_60() {
    let text = doc("1.26.50", MINIMAL);
    let parsed = parse_as_written::<Entity>(JsonSlice::new(&text), &cx());
    assert!(matches!(
        parsed.value,
        Some(history::EntityHistory::V1_26_50(_))
    ));
    assert_eq!(parsed.version.parsed_as, v("1.26.50"));
    let text = doc("1.26.60", MINIMAL);
    let parsed = parse_as_written::<Entity>(JsonSlice::new(&text), &cx());
    assert!(matches!(
        parsed.value,
        Some(history::EntityHistory::V1_26_60(_))
    ));
    assert_eq!(parsed.version.parsed_as, v("1.26.60"));
    for version in ["1.26.50", "1.26.60"] {
        let loaded = outcome(&doc(version, MINIMAL), &cx());
        assert!(
            matches!(loaded.value, Some(Loaded::Stable(_))),
            "{version}: {:?}",
            loaded.diagnostics
        );
    }
}

#[test]
fn a_version_below_1_8_0_is_refused_with_the_floor_text() {
    let outcome = outcome(&doc("1.7.0", MINIMAL), &cx());
    assert!(outcome.value.is_none());
    let found = with_code(&outcome.diagnostics, "core/use_format_version");
    assert_eq!(found.len(), 1);
    assert_eq!(
        found[0].code,
        bedrock_addon_core::diagnostic::codes::USE_FORMAT_VERSION
            .with(["entity", "demo:x", "1.8.0"])
    );
}

#[test]
fn a_version_above_1_26_60_is_refused_with_vanilla_s_resource_pack_text() {
    let document = parse(&doc("1.26.61", MINIMAL)).unwrap_err();
    let found = with_code(&document.diagnostics, "entity_server/actor_above_engine");
    assert!(
        found[0].is(&bedrock_addon_family_entity_server::codes::ACTOR_ABOVE_ENGINE)
            && bedrock_addon_core::diagnostic::testing::same_line(
                &found[0].code,
                "entity_server/actor_above_engine",
                "Error: actor resource file has format version: 1.26.61 exceeds game version: 1.26.60. Skipping."
            ),
        "{:?}",
        found[0].code
    );
}

#[test]
fn a_document_without_a_format_version_is_read_at_1_8_0() {
    let text = format!(r#"{{"minecraft:entity": {MINIMAL}}}"#);
    let outcome = outcome(&text, &cx());
    assert!(matches!(outcome.value, Some(Loaded::Stable(_))));
    assert_eq!(outcome.version.parsed_as, v("1.8.0"));
}

/// The game reads a missing version as 0.0.0 silently; the crate tells it, with a text of its
/// own, so the finding is an information.
#[test]
fn a_missing_format_version_is_an_information() {
    let text = format!(r#"{{"minecraft:entity": {MINIMAL}}}"#);
    let outcome = outcome(&text, &cx());
    let found = with_code(&outcome.diagnostics, "core/no_format_version_field");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].severity, Severity::Info);
    assert_eq!(
        found[0].code,
        Code::from(&bedrock_addon_core::diagnostic::codes::NO_FORMAT_VERSION_FIELD)
    );
}

/// A 1.2-era file with its version in the payload gets the floor text, not the
/// missing-version finding.
#[test]
fn an_in_payload_version_below_1_8_0_is_refused_with_the_floor_text() {
    let text = r#"{"minecraft:entity": {"format_version": "1.2.0", "description": {"identifier": "demo:old"}, "components": {}}}"#;
    let outcome = outcome(text, &cx());
    assert!(outcome.value.is_none());
    assert_eq!(
        codes(&outcome.diagnostics, Severity::Info),
        ["core/use_format_version"]
    );
}

/// An in-payload version the chain covers stands in for the missing root one: it is read, and
/// not kept as a member to write back.
#[test]
fn an_in_payload_version_the_chain_covers_is_read_and_not_kept() {
    let text = r#"{"minecraft:entity": {"format_version": "1.26.50", "description": {"identifier": "demo:new"}, "components": {}}}"#;
    let outcome = outcome(text, &cx());
    assert_eq!(
        codes(&outcome.diagnostics, Severity::Info),
        Vec::<&str>::new()
    );
    let Some(Loaded::Stable(_)) = outcome.value else {
        panic!("{:?}", outcome.diagnostics)
    };
    let payload = bedrock_addon_json::JsonPath::of_keys(["minecraft:entity"]);
    assert!(
        outcome
            .diagnostics
            .unknown()
            .get(&payload, "format_version")
            .is_none()
    );
}

#[test]
fn a_prerelease_version_selects_the_struct_below_its_release() {
    let outcome = outcome(&doc("1.21.90-beta.3", MINIMAL), &cx());
    assert!(matches!(outcome.value, Some(Loaded::Stable(_))));
    assert_eq!(outcome.version.parsed_as, v("1.21.89"));
}

#[test]
fn a_prerelease_version_is_an_information() {
    let outcome = outcome(&doc("1.21.90-beta.3", MINIMAL), &cx());
    assert_eq!(
        codes(&outcome.diagnostics, Severity::Info),
        ["core/prerelease_format_version"]
    );
}

#[test]
fn a_1_26_60_document_is_read_as_written_and_not_upgraded() {
    let document = parse(&doc("1.26.60", COW)).expect("loads");
    assert_eq!(document.description.identifier.as_str(), "demo:cow");
    assert_eq!(document.version().parsed_as.to_string(), "1.26.60");
    assert!(!document.version().upgraded);
}
