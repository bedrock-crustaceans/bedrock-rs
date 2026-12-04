//! The rules a catalogue's names follow, with vanilla's texts, what is deliberately no rule,
//! and where a finding is located.

use bedrock_addon_core::diagnostic::Diagnostic;
use bedrock_addon_family_crafting_catalog::CraftingCatalog;
use bedrock_addon_test_support::{assert_located, read_alone};

use super::common::*;

const GROUP_NAME_TEXT: &str = "string must be prefixed with a namespace (eg. namespace:value)";

const ITEM_NAME_TEXT: &str = "expected string to match the \"^(?:.)+:(?:.)+$\" regex";

/// Whether `text` loaded, and its findings.
fn read(text: &str) -> (bool, Vec<Diagnostic>) {
    read_alone::<CraftingCatalog>(PATH, text)
}

#[test]
fn a_group_name_without_a_namespace_is_refused_with_vanilla_s_text() {
    let found = rejects(&fixture("group_name_without_namespace.json"));
    assert_eq!(
        listed(&found),
        expected_list("group_name_without_namespace.expected.json")
    );
    let error = one_error(&found);
    assert!(matches!(error.code.id(), "crafting_catalog/group_name"));
    assert_eq!(
        error.location.json_path.to_string(),
        "minecraft:crafting_items_catalog/categories/0/groups/0/group_identifier/name"
    );
}

#[test]
fn a_group_name_needs_a_namespace() {
    for name in [
        "a:b",
        ":::",
        "a:b:c",
        "MINECRAFT:Group",
        "minecraft:itemGroup.name.planks",
        "a b:c d",
    ] {
        loads(&with_identifier(&format!(r#"{{"name": "{name}"}}"#)));
    }
    for name in ["group", "", ":", "::", ":b", "a:", "a:b\\nc", "a\\r:b"] {
        let (code, at, text) = error(&with_identifier(&format!(r#"{{"name": "{name}"}}"#)));
        assert_eq!(code, "crafting_catalog/group_name", "{name:?}");
        assert_eq!(
            at,
            format!("{ROOT}/categories/0/groups/0/group_identifier/name")
        );
        assert_eq!(text, GROUP_NAME_TEXT);
    }
}

#[test]
fn an_item_name_without_a_namespace_is_refused_with_vanilla_s_text() {
    let found = rejects(&fixture("item_name_without_namespace.json"));
    assert_eq!(
        listed(&found),
        expected_list("item_name_without_namespace.expected.json")
    );
    let error = one_error(&found);
    assert!(matches!(error.code.id(), "core/string_mismatch"));
    assert_eq!(
        error.location.json_path.to_string(),
        "minecraft:crafting_items_catalog/categories/0/groups/0/items/0"
    );
}

#[test]
fn an_item_name_needs_a_namespace_in_both_forms_and_as_an_icon() {
    for name in ["a:b", ":::", "a:b:1", "Custom:Item", "a:b:c:d"] {
        loads(&with_item(&format!(r#""{name}""#)));
        loads(&with_item(&format!(r#"{{"name": "{name}"}}"#)));
        loads(&with_identifier(&format!(
            r#"{{"name": "g:g", "icon": "{name}"}}"#
        )));
    }
    for name in ["item", "", ":", "::", ":b", "a:", "a:b\\nc", "a\\r:b"] {
        let items = format!("{ROOT}/categories/0/groups/0/items/0");
        let (code, at, text) = error(&with_item(&format!(r#""{name}""#)));
        assert_eq!(
            (code, at.as_str(), text.as_str()),
            ("core/string_mismatch", items.as_str(), ITEM_NAME_TEXT),
            "{name:?}"
        );
        let (code, at, text) = error(&with_item(&format!(r#"{{"name": "{name}"}}"#)));
        assert_eq!(
            (code, at, text.as_str()),
            (
                "core/string_mismatch",
                format!("{items}/name"),
                ITEM_NAME_TEXT
            ),
            "{name:?}"
        );
        let (code, at, text) = error(&with_identifier(&format!(
            r#"{{"name": "g:g", "icon": "{name}"}}"#
        )));
        assert_eq!(
            (code, at, text.as_str()),
            (
                "core/string_mismatch",
                format!("{ROOT}/categories/0/groups/0/group_identifier/icon"),
                ITEM_NAME_TEXT
            ),
            "{name:?}"
        );
    }
}

#[test]
fn a_colon_with_a_character_on_each_side_is_enough() {
    for (case, name) in [("item_double_colon", "::x"), ("item_four_parts", "a:b:c:d")] {
        let document = loads(&fixture(&format!("name_edges/{case}.json")));
        assert_eq!(
            document.categories[0].groups[0].items,
            [item(name)],
            "{case}"
        );
        assert!(document.diagnostics().is_empty(), "{case}");
    }
    let document = loads(&fixture("name_edges/group_name_mixed_case.json"));
    let identifier = document.categories[0].groups[0].group_identifier.as_ref();
    assert_eq!(identifier.unwrap().name, "MyNs:Group");
    assert!(document.diagnostics().is_empty());
}

#[test]
fn an_empty_side_of_the_colon_fails_the_item_regex() {
    for case in ["item_empty_namespace", "item_empty_name"] {
        let found = rejects(&fixture(&format!("name_edges/{case}.json")));
        assert_eq!(
            listed(&found),
            expected_list("item_name_without_namespace.expected.json"),
            "{case}"
        );
    }
}

/// The constraints vanilla does not have: no size limits, no
/// uniqueness at parse time, no rejection of the `minecraft` namespace.
#[test]
fn what_is_not_a_rule_raises_nothing() {
    let document = loads(&document(
        r#"{"categories": [
            {"category_name": "items", "groups": [
                {"group_identifier": {"name": "minecraft:mine"}, "items": ["a:b", "a:b"]},
                {"group_identifier": {"name": "minecraft:mine"}, "items": []}]},
            {"category_name": "items", "groups": []}]}"#,
    ));
    assert!(document.diagnostics().is_empty());
    assert_eq!(document.categories.len(), 2);
    assert_eq!(document.categories[0].groups[0].items.len(), 2);
}

#[test]
fn unknown_member_findings_carry_the_file_and_pack() {
    // Loaded or refused, as the family grades an unknown member.
    let (_, findings) = read(
        r#"{"format_version": "1.26.50", "minecraft:crafting_items_catalog": {"categories": []}, "extra": 1}"#,
    );
    assert_located(&findings, PATH);
}

#[test]
fn rejection_findings_carry_the_file_and_pack() {
    let (loaded, findings) = read("{");
    assert!(!loaded);
    assert_located(&findings, PATH);
}
