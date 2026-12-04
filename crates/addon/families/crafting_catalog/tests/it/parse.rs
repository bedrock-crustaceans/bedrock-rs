//! Reading a catalogue into the typed value: the four categories, both item forms, the members
//! each level requires and allows, JSON types, unknown members, and vanilla's own files.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_crafting_catalog::CategoryName;

use super::common::*;

#[track_caller]
fn missing(json: &str, path: &str) {
    let (code, at, _) = error(json);
    assert_eq!(
        (code, at.as_str()),
        ("core/missing_required_field", path),
        "{json}"
    );
}

#[track_caller]
fn wrong_type(json: &str, path: &str) {
    let (code, at, _) = error(json);
    assert_eq!((code, at.as_str()), ("core/syntax", path), "{json}");
}

/// The decoded twin of vanilla's MCB-encoded 1.26.50 catalogue
/// (`behavior_packs/vanilla_1.26.50/item_catalog/crafting_item_catalog.json` of 1.26.60, header
/// `7f 4d 43 42 01 00 1a 00 32 00`; a scratch decode with the bind order), the strict slice's
/// oracle. The storage crate's catalogue body decoder reads the original to the same document.
fn decoded() -> String {
    fixture("vanilla_1_26_50/crafting_item_catalog.decoded.json")
}

#[test]
fn a_catalogue_of_all_four_categories_loads() {
    let document = loads(&fixture("all_categories.json"));
    assert_eq!(document.value(), &all_categories());
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    assert_eq!(
        document.version().written,
        Some(FormatVersion::new(1, 21, 60))
    );
    assert_eq!(document.categories[3].category_name, CategoryName::Nature);
}

/// The expected file writes every item as a string: the object form of `all_categories` reads the same
/// value.
#[test]
fn an_item_written_as_an_object_reads_as_the_string_form() {
    let objects = loads(&fixture("all_categories.json"));
    let strings = loads(&fixture("all_categories.expected.json"));
    assert_eq!(strings.value(), objects.value());
}

#[test]
fn an_aux_value_stays_in_the_item_name_and_is_read_off_it() {
    let document = loads(&fixture("all_categories.json"));
    let icon = document.categories[1].groups[0]
        .group_identifier
        .as_ref()
        .and_then(|identifier| identifier.icon.as_ref())
        .unwrap();
    assert_eq!(icon.name.as_str(), "custom:my_icon:1");
    assert_eq!(icon.name.aux(), Some(1));
}

#[test]
fn empty_arrays_load_without_a_finding() {
    let empty = loads(&fixture("empty_arrays/categories.json"));
    assert_eq!(empty.value(), &catalog(Vec::new()));
    assert!(empty.diagnostics().is_empty());
    let document = loads(&fixture("empty_arrays/groups_and_items.json"));
    assert_eq!(
        document.value(),
        &catalog(vec![
            category(CategoryName::Nature, Vec::new()),
            category(CategoryName::Items, vec![loose(&[])]),
        ])
    );
    assert!(document.diagnostics().is_empty());
}

/// `vanilla_1.26.40`'s loose file of the retail 1.26.45 build, verbatim: `//` comments inside
/// `items` arrays.
#[test]
fn vanilla_s_1_26_40_file_with_line_comments_loads() {
    let text = fixture("vanilla_1_26_40_line_comments.json");
    assert!(text.contains("//"));
    let document = loads(&text);
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    assert_eq!(document.categories.len(), 4);
    let groups: usize = document.categories.iter().map(|c| c.groups.len()).sum();
    let items: usize = document
        .categories
        .iter()
        .flat_map(|c| &c.groups)
        .map(|g| g.items.len())
        .sum();
    assert_eq!((groups, items), (119, 1700));
    assert_eq!(
        document.version().written,
        Some(FormatVersion::new(1, 26, 40))
    );
}

#[test]
fn vanilla_s_1_26_50_catalogue_loads_under_the_strict_slice_without_a_finding() {
    let document = loads(&decoded());
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 26, 50));
    let names: Vec<CategoryName> = document
        .categories
        .iter()
        .map(|category| category.category_name)
        .collect();
    assert_eq!(
        names,
        [
            CategoryName::Construction,
            CategoryName::Nature,
            CategoryName::Equipment,
            CategoryName::Items
        ]
    );
    let planks = &document.categories[0].groups[0];
    let identifier = planks.group_identifier.as_ref().unwrap();
    assert_eq!(identifier.name, "minecraft:itemGroup.name.planks");
    assert_eq!(
        identifier.icon.as_ref().map(|icon| icon.name.as_str()),
        Some("minecraft:oak_planks")
    );
    assert_eq!(planks.items.len(), 14);
}

#[test]
fn every_required_member_is_required() {
    missing(&document("{}"), &format!("{ROOT}/categories"));
    missing(
        &with_category(r#""groups": []"#),
        &format!("{ROOT}/categories/0/category_name"),
    );
    missing(
        &with_category(r#""category_name": "items""#),
        &format!("{ROOT}/categories/0/groups"),
    );
    missing(
        &with_group(""),
        &format!("{ROOT}/categories/0/groups/0/items"),
    );
    missing(
        &with_identifier(r#"{"icon": "a:b"}"#),
        &format!("{ROOT}/categories/0/groups/0/group_identifier/name"),
    );
    missing(
        &with_item("{}"),
        &format!("{ROOT}/categories/0/groups/0/items/0/name"),
    );
    missing(
        &with_identifier(r#"{"name": "a:b", "icon": {}}"#),
        &format!("{ROOT}/categories/0/groups/0/group_identifier/icon/name"),
    );
}

#[test]
fn the_optional_members_are_optional() {
    let document = loads(&with_group(r#""items": []"#));
    assert!(document.categories[0].groups[0].group_identifier.is_none());
    let document = loads(&with_identifier(r#"{"name": "a:b"}"#));
    let identifier = document.categories[0].groups[0]
        .group_identifier
        .as_ref()
        .unwrap();
    assert!(identifier.icon.is_none());
    assert!(document.diagnostics().is_empty());
}

#[test]
fn the_four_category_names_are_read_with_case() {
    for name in ["construction", "nature", "equipment", "items"] {
        let document = loads(&with_category(&format!(
            r#""category_name": "{name}", "groups": []"#
        )));
        assert_eq!(document.categories[0].category_name.name(), name);
    }
    for name in ["Construction", "ITEMS", "none", "all", "", "items "] {
        let (code, at, _) = error(&with_category(&format!(
            r#""category_name": "{name}", "groups": []"#
        )));
        assert_eq!(
            (code, at.as_str()),
            (
                "core/invalid_value",
                "minecraft:crafting_items_catalog/categories/0/category_name"
            ),
            "{name}"
        );
    }
}

#[test]
fn an_unknown_category_name_is_refused() {
    let found = rejects(&fixture("unknown_category_name.json"));
    let error = one_error(&found);
    assert!(matches!(error.code.id(), "core/invalid_value"));
    assert_eq!(
        error.location.json_path.to_string(),
        "minecraft:crafting_items_catalog/categories/0/category_name"
    );
}

/// Vanilla's reader fails the file on a `null` for an option, a `[]` for a map and a scalar of
/// another type, so every level checks its token.
#[test]
fn a_wrong_json_type_fails_the_file() {
    for payload in ["[]", "null", "\"x\"", "5", "true"] {
        wrong_type(&document(payload), ROOT);
    }
    for categories in ["{}", "null", "\"x\"", "5"] {
        wrong_type(
            &document(&format!(r#"{{"categories": {categories}}}"#)),
            &format!("{ROOT}/categories"),
        );
    }
    for category in ["[]", "null", "\"items\"", "5"] {
        wrong_type(
            &document(&format!(r#"{{"categories": [{category}]}}"#)),
            &format!("{ROOT}/categories/0"),
        );
    }
    for name in ["3", "null", "true", "[\"items\"]", "{}"] {
        wrong_type(
            &with_category(&format!(r#""category_name": {name}, "groups": []"#)),
            &format!("{ROOT}/categories/0/category_name"),
        );
    }
    for groups in ["{}", "null", "\"x\"", "0"] {
        wrong_type(
            &with_category(&format!(r#""category_name": "items", "groups": {groups}"#)),
            &format!("{ROOT}/categories/0/groups"),
        );
    }
    for group in ["[]", "null", "\"x\"", "1"] {
        wrong_type(
            &with_category(&format!(r#""category_name": "items", "groups": [{group}]"#)),
            &format!("{ROOT}/categories/0/groups/0"),
        );
    }
    for identifier in ["null", "[]", "\"a:b\"", "1", "false"] {
        wrong_type(
            &with_identifier(identifier),
            &format!("{ROOT}/categories/0/groups/0/group_identifier"),
        );
    }
    for name in ["null", "1", "1.5", "true", "[]", "{}"] {
        wrong_type(
            &with_identifier(&format!(r#"{{"name": {name}}}"#)),
            &format!("{ROOT}/categories/0/groups/0/group_identifier/name"),
        );
        wrong_type(
            &with_item(&format!(r#"{{"name": {name}}}"#)),
            &format!("{ROOT}/categories/0/groups/0/items/0/name"),
        );
    }
    for items in ["{}", "null", "\"a:b\"", "1"] {
        wrong_type(
            &with_group(&format!(r#""items": {items}"#)),
            &format!("{ROOT}/categories/0/groups/0/items"),
        );
    }
    for item in ["null", "1", "1.5", "true", "[]", "[\"a:b\"]"] {
        wrong_type(
            &with_item(item),
            &format!("{ROOT}/categories/0/groups/0/items/0"),
        );
        wrong_type(
            &with_identifier(&format!(r#"{{"name": "a:b", "icon": {item}}}"#)),
            &format!("{ROOT}/categories/0/groups/0/group_identifier/icon"),
        );
    }
}

#[test]
fn every_failure_of_a_file_is_reported() {
    let found = rejects(&document(
        r#"{"categories": [{"category_name": "blocks", "groups": [{"items": ["stone", 5]}]}, 7]}"#,
    ));
    let codes: Vec<&str> = errors(&found).iter().map(|f| f.code.id()).collect();
    assert_eq!(
        codes,
        [
            "core/invalid_value",
            "core/string_mismatch",
            "core/syntax",
            "core/syntax"
        ]
    );
}

#[test]
fn an_unknown_member_is_a_warning_and_the_file_loads() {
    let document = loads(&fixture("unknown_member.json"));
    let found: Vec<_> = document.diagnostics().iter().collect();
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(matches!(found[0].code.id(), "core/unrecognized_field"));
    assert_eq!(found[0].severity, Severity::Warning);
    assert_eq!(
        found[0].location.json_path.to_string(),
        "minecraft:crafting_items_catalog/categories/0/groups/0/colour"
    );
    let group = &document.categories[0].groups[0];
    assert_eq!(group.items, [item("custom:item1")]);
    // Told, not kept.
    assert!(document.unknown().is_empty(), "the member is not kept");
}

/// A member literally named `extra` is an unknown member like any other (this reader has
/// no skipped fields).
#[test]
fn a_member_named_extra_is_an_unknown_member() {
    let document = loads(&with_group(r#""items": [], "extra": {"x": 1}"#));
    assert_eq!(
        unrecognized(document.diagnostics()),
        [(
            Severity::Warning,
            format!("{ROOT}/categories/0/groups/0/extra")
        )]
    );
    assert_eq!(document.diagnostics().iter().count(), 1);
    assert!(document.unknown().is_empty());
}

/// The 1.21.60 slice tells an unknown member (the warning stays) and never keeps it, as the
/// game's reader under 0xfbf8 does.
#[test]
fn an_unknown_member_below_1_26_50_is_told_and_not_kept() {
    let document = loads(&with_unknown_members("1.21.60"));
    assert_eq!(unrecognized(document.diagnostics()).len(), 6);
    assert!(document.unknown().is_empty());
}
