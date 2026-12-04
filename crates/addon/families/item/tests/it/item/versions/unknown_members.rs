//! The severity of an unknown member or component of an item by format version. A
//! component-based document from 1.16.100 on is read by the modern (cereal) slices, where an
//! unknown member is an error; an older one, or one the route sends to the legacy format, by
//! the legacy slice, where it is a warning. Each finding is graded where it is raised; the
//! tables pin what that gives.

use std::fmt::Write as _;

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Content;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_item::Item;
use bedrock_addon_family_item::component::Fuel;

use crate::item::common::*;

/// The versions, oldest first: the legacy format, the first modern ones, the 1.26.30 struct,
/// the newest, and beta.
const VERSIONS: [&str; 6] = [
    "1.10.0", "1.16.100", "1.21.60", "1.26.30", "1.26.60", "beta",
];

/// What each version tells of `payload`: `version loaded|refused` then one line per finding
/// at information or above, `severity code path`. The beta document is read with the Beta APIs
/// toggle on, which its envelope needs.
fn told(payload: &str) -> String {
    let mut out = String::new();
    for version in VERSIONS {
        let mut context = LoadContext::detached();
        context.beta_apis = version == "beta";
        let path = PackPath::new("items/test.json").unwrap();
        let text = format!(r#"{{"format_version": "{version}", "minecraft:item": {payload}}}"#);
        let (found, loaded) = match Item::parse(&path, text.as_bytes(), &context) {
            Ok(document) => (document.diagnostics().clone(), true),
            Err(rejected) => (rejected.diagnostics, false),
        };
        out.push_str(version);
        out.push_str(if loaded { " loaded\n" } else { " refused\n" });
        for finding in found.iter().filter(|f| f.severity >= Severity::Info) {
            let _ = writeln!(
                out,
                "  {:?} {} {}",
                finding.severity,
                finding.code.id(),
                finding.location.json_path
            );
        }
    }
    out
}

#[test]
fn an_unknown_root_member_is_graded_by_the_version() {
    let found = told(
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:max_stack_size": 16}, "made_up": {}}"#,
    );
    assert_eq!(
        found,
        r"1.10.0 loaded
  Info core/legacy_item_format minecraft:item
1.16.100 refused
  Warning core/unrecognized_field minecraft:item/made_up
  Error core/toggle_use_format_version 
1.21.60 loaded
  Warning core/unrecognized_field minecraft:item/made_up
  Info core/value_rewritten minecraft:item/description/menu_category
  Info core/invalid_value minecraft:item/made_up
1.26.30 refused
  Error core/unrecognized_field minecraft:item/made_up
1.26.60 refused
  Error core/unrecognized_field minecraft:item/made_up
beta refused
  Error core/unrecognized_field minecraft:item/made_up
",
        "\n{found}"
    );
}

#[test]
fn an_unknown_description_member_is_graded_by_the_version() {
    let found = told(
        r#"{"description": {"identifier": "demo:x", "note": 1}, "components": {"minecraft:max_stack_size": 16}}"#,
    );
    assert_eq!(
        found,
        r"1.10.0 loaded
  Info core/legacy_item_format minecraft:item
1.16.100 refused
  Warning core/unrecognized_field minecraft:item/description/note
  Error core/toggle_use_format_version 
1.21.60 loaded
  Warning core/unrecognized_field minecraft:item/description/note
  Info core/value_rewritten minecraft:item/description/menu_category
  Info core/invalid_value minecraft:item/description/note
1.26.30 refused
  Error core/unrecognized_field minecraft:item/description/note
1.26.60 refused
  Error core/unrecognized_field minecraft:item/description/note
beta refused
  Error core/unrecognized_field minecraft:item/description/note
",
        "\n{found}"
    );
}

#[test]
fn an_unknown_component_is_graded_by_the_version() {
    let found = told(
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:max_stack_size": 16, "demo:made_up": {}}}"#,
    );
    assert_eq!(
        found,
        r"1.10.0 loaded
  Info core/legacy_item_format minecraft:item
1.16.100 refused
  Error core/toggle_use_format_version 
1.21.60 loaded
  Info core/unrecognized_component minecraft:item/components/demo:made_up
  Info core/value_rewritten minecraft:item/description/menu_category
1.26.30 loaded
1.26.60 loaded
beta refused
  Error core/no_parser_for_version 
",
        "\n{found}"
    );
}

#[test]
fn an_unknown_member_of_a_component_is_graded_by_the_version() {
    let found = told(
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:tags": {"tags": [], "note": 1}}}"#,
    );
    assert_eq!(
        found,
        r"1.10.0 loaded
  Info core/legacy_item_format minecraft:item
1.16.100 refused
  Error core/toggle_use_format_version 
1.21.60 loaded
  Warning core/unrecognized_field minecraft:item/components/minecraft:tags/note
  Info core/value_rewritten minecraft:item/description/menu_category
  Info core/invalid_value minecraft:item/components/minecraft:tags/note
1.26.30 refused
  Error core/unrecognized_field minecraft:item/components/minecraft:tags/note
1.26.60 refused
  Error core/unrecognized_field minecraft:item/components/minecraft:tags/note
beta refused
  Error core/unrecognized_field minecraft:item/components/minecraft:tags/note
",
        "\n{found}"
    );
}

/// `events` is a member of the legacy format only.
#[test]
fn a_legacy_only_member_is_graded_by_the_version() {
    let found = told(
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:max_stack_size": 16}, "events": {}}"#,
    );
    assert_eq!(
        found,
        r"1.10.0 loaded
  Info core/legacy_item_format minecraft:item
1.16.100 refused
  Error core/toggle_use_format_version 
1.21.60 loaded
  Info core/value_rewritten minecraft:item/description/menu_category
  Info core/invalid_value minecraft:item/events
1.26.30 refused
  Error core/unrecognized_field minecraft:item/events
1.26.60 refused
  Error core/unrecognized_field minecraft:item/events
beta refused
  Error core/unrecognized_field minecraft:item/events
",
        "\n{found}"
    );
}

/// A fuel with an unknown member beside a component no format ever had.
fn unknown_fuel_member(version: &str) -> String {
    item(
        version,
        "demo:x",
        r#""minecraft:fuel": {"duration": 1.0, "smoke": true}, "minecraft:mystery": {}"#,
    )
}

/// Below 1.20.60 an unknown member is quiet but for the load's note that the newest format
/// refuses it, so the item is not written in it.
#[test]
fn below_1_20_60_an_unknown_member_is_told_only_by_the_load_s_note() {
    let quiet = loads(&unknown_fuel_member("1.20.50"), &third_party());
    let told: Vec<String> = quiet
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() == "core/invalid_value")
        .map(|f| format!("{} {:?} {}", f.code.id(), f.phase, f.location.json_path))
        .collect();
    assert_eq!(
        told,
        ["core/invalid_value Validate minecraft:item/components/minecraft:fuel/smoke"],
        "{:#?}",
        quiet.diagnostics()
    );
}

/// From 1.20.60 the unknown member is told once, and kept beside the component that is read.
#[test]
fn from_1_20_60_an_unknown_member_is_told_and_kept() {
    let loud = loads(&unknown_fuel_member("1.20.60"), &third_party());
    assert_eq!(
        with_code(loud.diagnostics(), "core/unrecognized_field").len(),
        1
    );
    assert!(loud.components.get::<Fuel>().is_some());
    let at =
        bedrock_addon_json::JsonPath::of_keys(["minecraft:item", "components", "minecraft:fuel"]);
    assert!(loud.unknown().get(&at, "smoke").is_some());
}

/// A name no component ever had is removed by the game's component validation without a line:
/// an information.
#[test]
fn a_component_name_no_format_ever_had_is_an_information() {
    let loud = loads(&unknown_fuel_member("1.20.60"), &third_party());
    let unknown: Vec<Severity> = with_code(loud.diagnostics(), "core/unrecognized_component")
        .iter()
        .map(|f| f.severity)
        .collect();
    assert_eq!(unknown, [Severity::Info], "{:#?}", loud.diagnostics());
}

/// A name of a later format stays in the document and the slice does not bind it: cereal's
/// 0x4, a level-2 line under 0xfbf8: a warning.
#[test]
fn a_component_of_a_later_format_is_a_warning() {
    let later = loads(
        &item(
            "1.20.60",
            "demo:x",
            r#""minecraft:icon": "x", "minecraft:compostable": {"composting_chance": 50}"#,
        ),
        &third_party(),
    );
    let told: Vec<(Severity, String)> =
        with_code(later.diagnostics(), "core/unrecognized_component")
            .iter()
            .map(|f| (f.severity, f.location.json_path.to_string()))
            .collect();
    assert_eq!(
        told,
        [(
            Severity::Warning,
            "minecraft:item/components/minecraft:compostable".to_owned()
        )],
        "{:#?}",
        later.diagnostics()
    );
}

/// A member the version's struct does not bind stays 0x4's warning.
#[test]
fn a_member_the_version_s_struct_does_not_bind_is_a_warning() {
    let unbound = item(
        "1.21.30",
        "demo:y",
        r#""minecraft:block_placer": {"block": "demo:b", "replace_block_item": true}"#,
    );
    let loaded = loads(&unbound, &third_party());
    assert!(
        loaded
            .diagnostics()
            .iter()
            .any(|f| matches!(f.code.id(), "core/unrecognized_field")
                && f.severity == Severity::Warning
                && f.location.json_path.to_string()
                    == "minecraft:item/components/minecraft:block_placer/replace_block_item"),
        "{:#?}",
        loaded.diagnostics()
    );
}

/// An unknown member of a component, and an unknown component.
const UNKNOWN_IN_THE_PAYLOAD: [(&str, &str, &str); 2] = [
    (
        r#""minecraft:tags": {"tags": ["demo:a"], "note": 1}"#,
        "minecraft:item/components/minecraft:tags/note",
        "core/unrecognized_field",
    ),
    (
        r#""minecraft:icon": "stick", "minecraft:sparkle": {}"#,
        "minecraft:item/components/minecraft:sparkle",
        "core/unrecognized_component",
    ),
];

/// The modern slices are registered with the strict error codes 0xfffc, so an unknown member
/// or component of the payload is an error that rejects the item.
#[test]
fn an_unknown_member_or_component_refuses_a_modern_item() {
    for (components, path, name) in UNKNOWN_IN_THE_PAYLOAD {
        for version in ["1.26.30", "1.26.50"] {
            let d = rejects(&item(version, "demo:x", components), &third_party());
            assert!(error_at(&d, name, path), "{version} {path}: {d:#?}");
        }
    }
}

/// The legacy slice reads them as before: a component name no format ever had is removed
/// without a game line, an information; an unknown member is cereal's 0x4, a level-2 line, a
/// warning.
#[test]
fn an_unknown_member_of_a_legacy_item_is_a_warning_and_an_unknown_component_an_information() {
    for (components, path, name) in UNKNOWN_IN_THE_PAYLOAD {
        let document = loads(&item("1.21.90", "demo:x", components), &third_party());
        let legacy = if name == "core/unrecognized_component" {
            Severity::Info
        } else {
            Severity::Warning
        };
        assert!(
            document.diagnostics().iter().any(|f| f.severity == legacy
                && f.code.id() == name
                && f.location.json_path.to_string() == path),
            "{path}: {:#?}",
            document.diagnostics()
        );
    }
}

/// An item whose payload holds `events`, at `version`.
fn with_events(version: &str) -> String {
    item(version, "demo:x", r#""minecraft:icon": "x""#).replacen(
        r#""components""#,
        r#""events": {"demo:e": {}}, "components""#,
        1,
    )
}

/// `events` is no member of the modern documents: an unknown member the strict slice refuses,
/// at 1.26.30 and at 1.26.50.
#[test]
fn events_is_an_unknown_member_of_the_modern_documents() {
    for version in ["1.26.30", "1.26.50"] {
        let d = rejects(&with_events(version), &third_party());
        assert!(
            error_at(&d, "core/unrecognized_field", "minecraft:item/events"),
            "{version}: {d:#?}"
        );
    }
}

/// At 1.26.0 the legacy chain reads `events` with no parse finding; the one word is the load's
/// note that the newest format does not hold it.
#[test]
fn the_events_of_a_1_26_0_item_are_read_and_noted_as_not_in_the_newest_format() {
    let legacy = loads(&with_events("1.26.0"), &third_party());
    let told: Vec<String> = legacy
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() == "core/invalid_value")
        .map(|f| {
            format!(
                "{} {:?} {:?} {}",
                f.code.id(),
                f.severity,
                f.phase,
                f.location.json_path
            )
        })
        .collect();
    assert_eq!(
        told,
        ["core/invalid_value Info Validate minecraft:item/events"]
    );
    assert!(legacy.events.is_some());
}
