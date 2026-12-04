//! The namespaces an item's names need: its identifier, its menu group and its custom
//! components, which may not use `minecraft`.

use bedrock_addon_core::diagnostic::Severity;

use crate::item::common::*;

#[test]
fn an_identifier_without_a_namespace_refuses_the_item() {
    for identifier in ["ruby", ":ruby", "demo:"] {
        let d = rejects(
            &item("1.26.30", identifier, r#""minecraft:max_stack_size": 1"#),
            &third_party(),
        );
        assert!(
            d.iter().any(|f| matches!(f.code.id(), "item/identifier")
                && f.severity == Severity::Error
                && f.code.to_string().contains("must include a namespace")),
            "{identifier}: {d:#?}"
        );
    }
    let legacy = rejects(&item("1.10", "ruby", ""), &third_party());
    assert!(has(&legacy, |c| matches!(c.id(), "item/identifier")));
}

#[test]
fn a_menu_group_without_a_namespace_refuses_the_item() {
    let text = r#"{"format_version": "1.21.60", "minecraft:item": {"description": {"identifier": "demo:x", "menu_category": {"group": "bundles"}}, "components": {"minecraft:hand_equipped": true}}}"#;
    let d = rejects(text, &third_party());
    finding(
        &d,
        "item/group_namespace",
        "minecraft:item/description/menu_category/group",
        "menu_category -> group: string must be prefixed with a namespace (eg. namespace:value)",
    );
}

/// The namespace constraint disallowing "minecraft" (1.20.80, 1.21.60) fails as cereal's 0x40
/// ("string has invalid namespace"): an error under both masks, and the item is refused.
#[test]
fn a_custom_component_of_the_minecraft_namespace_refuses_the_item() {
    for version in ["1.21.10", "1.21.60"] {
        let d = rejects(
            &item(
                version,
                "demo:x",
                r#""minecraft:custom_components": ["minecraft:shake", "demo:shake"]"#,
            ),
            &third_party(),
        );
        assert!(
            has_text(
                &d,
                "custom component names must not use the minecraft namespace"
            ) && error_at(
                &d,
                "item/custom_component_namespace",
                "minecraft:item/components/minecraft:custom_components/0"
            ),
            "{version}: {d:#?}"
        );
    }
}

/// A custom component of the `minecraft` namespace behind entries the reader of the list
/// leaves out (one that is neither a name nor an object with one) is told at the index the
/// file has it at.
#[test]
fn a_refused_custom_component_behind_dropped_entries_is_at_the_index_of_the_file() {
    // Each entry of another shape (0x8) and each `minecraft` name (0x40) refuses the item;
    // every error is at the index the file has the entry at.
    let list = r#""minecraft:custom_components": [7, "minecraft:mine", {"data": 1}, "demo:shake", {"name": "minecraft:too"}]"#;
    let mut beta = third_party();
    beta.beta_apis = true;
    for version in ["1.21.60", "1.21.80"] {
        let d = rejects(&item(version, "demo:x", list), &beta);
        let at = "minecraft:item/components/minecraft:custom_components/";
        let mut told: Vec<(String, &'static str)> = d
            .iter()
            .filter_map(|finding| {
                let path = finding.location.json_path.to_string();
                Some((path.strip_prefix(at)?.to_owned(), finding.code.id()))
            })
            .collect();
        told.sort();
        assert_eq!(
            told,
            [
                ("0".to_owned(), "core/invalid_type"),
                ("1".to_owned(), "item/custom_component_namespace"),
                ("2".to_owned(), "core/invalid_type"),
                ("4".to_owned(), "item/custom_component_namespace"),
            ],
            "{version}: {:#?}",
            d.iter().map(ToString::to_string).collect::<Vec<_>>()
        );
        assert!(
            d.iter()
                .filter(|f| f.location.json_path.to_string().starts_with(at))
                .all(|f| f.severity == Severity::Error),
            "{version}: {d:#?}"
        );
    }
}
