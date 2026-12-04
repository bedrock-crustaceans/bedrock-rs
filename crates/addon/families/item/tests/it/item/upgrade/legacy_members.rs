//! What a step or the legacy reader of an allow-listed pack's item reads as another value, or
//! drops, is told at the member the file has; the value stays what the step made.

use bedrock_addon_core::diagnostic::{Kind, Severity};

use crate::item::common::*;

/// the 1.20.20 step moves `description.category` to `menu_category.category`
/// A name that is no creative category gives none, as before, and is told
/// at the member: the value is dropped. A category the set holds says nothing.
#[test]
fn a_legacy_category_that_is_no_creative_category_is_dropped_and_told() {
    use bedrock_addon_core::diagnostic::Phase;
    let with_category = |category: &str| {
        item(
            "1.20.0",
            "demo:x",
            r#""minecraft:icon": {"texture": "stick"}"#,
        )
        .replace(
            r#""identifier": "demo:x""#,
            &format!(r#""identifier": "demo:x", "category": "{category}""#),
        )
    };
    let told = |category: &str| -> Vec<(String, Severity)> {
        loads(
            &with_category(category),
            &bedrock_addon_core::load::LoadContext::detached(),
        )
        .diagnostics()
        .iter()
        .filter(|f| f.phase == Phase::Upgrade && matches!(f.code.id(), "core/invalid_value"))
        .map(|f| (f.location.json_path.to_string(), f.severity))
        .collect()
    };
    for category in ["Items", "tools"] {
        assert_eq!(
            told(category),
            [(
                "minecraft:item/description/category".to_owned(),
                Severity::Info
            )],
            "{category}"
        );
    }
    for category in ["items", "equipment", "nature", "construction"] {
        assert!(told(category).is_empty(), "{category}");
    }
}

/// The legacy members a step drops or reads as another value: the version, the components,
/// the member told and the kind of its code.
const DROPPED_OR_CONVERTED: [(&str, &str, &str, Kind); 8] = [
    (
        "1.20.0",
        r#""minecraft:food": {"nutrition": 4, "saturation_modifier": 1e39}"#,
        "components/minecraft:food/saturation_modifier",
        Kind::InvalidValue,
    ),
    (
        "1.20.0",
        r#""minecraft:food": {"nutrition": 4, "saturation_modifier": true}"#,
        "components/minecraft:food/saturation_modifier",
        Kind::WrongType,
    ),
    (
        "1.16.100",
        r#""minecraft:durability": {"damage_chance": {"min": 10, "max": 50}}"#,
        "components/minecraft:durability",
        Kind::MissingRequired,
    ),
    (
        "1.20.40",
        r#""minecraft:use_duration": 4294967296, "minecraft:icon": {"texture": "stick"}"#,
        "components/minecraft:use_duration",
        Kind::InvalidValue,
    ),
    (
        "1.21.50",
        r#""minecraft:custom_components": ["demo:shake", 7], "minecraft:icon": "stick""#,
        "components/minecraft:custom_components/1",
        Kind::WrongType,
    ),
    (
        "1.20.0",
        r#""minecraft:foil": 7, "minecraft:icon": {"texture": "stick"}"#,
        "components/minecraft:foil",
        Kind::WrongType,
    ),
    (
        "1.20.0",
        r#""minecraft:block": 7, "minecraft:icon": {"texture": "stick"}"#,
        "components/minecraft:block",
        Kind::WrongType,
    ),
    (
        "1.20.0",
        r#""minecraft:mining_speed": 1e39, "minecraft:icon": {"texture": "stick"}"#,
        "components/minecraft:mining_speed",
        Kind::InvalidValue,
    ),
];

#[test]
fn a_legacy_member_a_step_drops_or_reads_as_another_value_is_told() {
    for (version, components, member, code) in DROPPED_OR_CONVERTED {
        let found = findings(&item(version, "demo:x", components), &allowlisted());
        let at = format!("minecraft:item/{member}");
        let told: Vec<Kind> = found
            .iter()
            .filter(|f| f.location.json_path.to_string() == at && f.severity >= Severity::Info)
            .map(|f| f.code.kind())
            .collect();
        assert!(
            told.contains(&code),
            "{version} {components}: {told:?} at {at}; all: {found:#?}"
        );
    }
}

/// Nothing infinite is held: the item is written, or it is left without a component and
/// refused at `components`, or it holds a member the strict 1.26.50 format does not bind and is
/// refused there (the list entry `7`, which no keyed custom component can name, stays in the
/// side-car). A document the game refuses (the 1.18 durability without a maximum) has nothing
/// written.
#[test]
fn a_legacy_member_a_step_drops_or_converts_leaves_nothing_the_writer_cannot_write() {
    for (version, components, _, _) in DROPPED_OR_CONVERTED {
        let Ok(document) = load(&item(version, "demo:x", components), &allowlisted()) else {
            continue;
        };
        if let Err(error) = document.to_json() {
            let at_components = document.components.iter().count() == 0
                && format!("{error:?}").contains(r#"Key("components")] }"#);
            assert!(
                at_components
                    || matches!(&error, bedrock_addon_json::EncodeError::NotRepresentable { at, .. }
                        if at.to_string() == "minecraft:item/__deprecated_components"),
                "{version} {components}: {error:?}"
            );
        }
    }
}

#[test]
fn the_value_of_a_legacy_tag_key_with_members_is_told_as_a_note() {
    // The value of a legacy tag key is not read: an object with members is told as a note.
    let document = loads(
        &item(
            "1.20.40",
            "demo:x",
            r#""tag:demo:blunt": {"a": 1}, "tag:demo:plain": {}, "minecraft:icon": {"texture": "stick"}"#,
        ),
        &allowlisted(),
    );
    let notes: Vec<String> = document
        .diagnostics()
        .iter()
        .filter(|f| f.severity == Severity::Info)
        .map(|f| f.location.json_path.to_string())
        .collect();
    assert_eq!(notes, ["minecraft:item/components/tag:demo:blunt"]);
}
