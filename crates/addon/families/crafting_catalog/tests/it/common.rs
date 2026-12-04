//! Helpers of the catalogue tests.

#![allow(dead_code)]

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::id::ItemId;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_crafting_catalog::{
    CatalogItem, Category, CategoryName, CraftingCatalog, Group, GroupIdentifier,
};

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use bedrock_addon_test_support::errors;

/// The fixture folder of this family. The file is included by the family crate's tests and by
/// `bedrock_addon`'s, so the folder is named by the family's crate, whichever package compiles it.
pub fn fixtures() -> std::path::PathBuf {
    bedrock_addon_test_support::fixture::of("families/crafting_catalog")
}

/// The one path a catalogue is read from.
pub const PATH: &str = "item_catalog/crafting_item_catalog.json";

/// The payload member of a catalogue, the root of every JSON path of its findings.
pub const ROOT: &str = "minecraft:crafting_items_catalog";

/// Vanilla's text for a file whose `format_version` is missing, unreadable or below the floor.
pub const FORMAT_VERSION_TEXT: &str = "The file cannot be processed without a valid format_version";

/// The text of the fixture file `path` (relative to the family's fixture folder).
pub fn fixture(path: &str) -> String {
    std::fs::read_to_string(fixtures().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// Loads `json` as a pack's catalogue file.
pub fn load(json: &str) -> Result<Document<CraftingCatalog>, Rejected> {
    CraftingCatalog::parse(
        &PackPath::from_static(PATH),
        json.as_bytes(),
        &LoadContext::detached(),
    )
}

/// Loads `json`, which must load.
#[track_caller]
pub fn loads(json: &str) -> Document<CraftingCatalog> {
    match load(json) {
        Ok(document) => document,
        Err(rejected) => panic!("rejected: {:#?}", rejected.diagnostics),
    }
}

/// Loads `json`, which must be rejected; its findings.
#[track_caller]
pub fn rejects(json: &str) -> Diagnostics {
    match load(json) {
        Ok(document) => panic!("loaded: {:#?}", document.value()),
        Err(rejected) => rejected.diagnostics,
    }
}

/// The one error-level finding of `d`.
#[track_caller]
pub fn one_error(d: &Diagnostics) -> &Diagnostic {
    let errors = errors(d);
    assert_eq!(errors.len(), 1, "one error expected: {d:#?}");
    errors[0]
}

/// The one error of the rejection of `json`: its code name, path and text.
#[track_caller]
pub fn error(json: &str) -> (&'static str, String, String) {
    let found: Diagnostics = rejects(json);
    let error = one_error(&found);
    (
        error.code.id(),
        error.location.json_path.to_string(),
        error.code.to_string(),
    )
}

/// A 1.21.60 document whose payload is `payload` (JSON text).
pub fn document(payload: &str) -> String {
    format!(r#"{{"format_version": "1.21.60", "minecraft:crafting_items_catalog": {payload}}}"#)
}

/// A document with one category whose members are `members`.
pub fn with_category(members: &str) -> String {
    document(&format!(r#"{{"categories": [{{{members}}}]}}"#))
}

/// A document with one group, in `items`, whose members are `members`.
pub fn with_group(members: &str) -> String {
    with_category(&format!(
        r#""category_name": "items", "groups": [{{{members}}}]"#
    ))
}

/// A document with one item, `item` (JSON text).
pub fn with_item(item: &str) -> String {
    with_group(&format!(r#""items": [{item}]"#))
}

/// A document with one named group whose `group_identifier` is `identifier` (JSON text).
pub fn with_identifier(identifier: &str) -> String {
    with_group(&format!(r#""group_identifier": {identifier}, "items": []"#))
}

/// A document at `version` whose payload has unknown members at every level.
pub fn with_unknown_members(version: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "{ROOT}": {{"a": 1, "categories": [{{"b": 1, "category_name": "items", "groups": [{{"c": 1,
            "group_identifier": {{"d": 1, "name": "g:g", "icon": {{"e": 1, "name": "i:i"}}}},
            "items": [{{"f": 1, "name": "i:i"}}]}}]}}]}}}}"#
    )
}

/// The unknown-member paths of `with_unknown_members`, in document order.
pub fn unknown_paths() -> Vec<String> {
    [
        "a",
        "categories/0/b",
        "categories/0/groups/0/c",
        "categories/0/groups/0/group_identifier/d",
        "categories/0/groups/0/group_identifier/icon/e",
        "categories/0/groups/0/items/0/f",
    ]
    .iter()
    .map(|tail| format!("{ROOT}/{tail}"))
    .collect()
}

/// `(severity, path)` of every `UnrecognizedField` finding.
pub fn unrecognized(d: &Diagnostics) -> Vec<(Severity, String)> {
    d.iter()
        .filter(|f| f.code.id() == "core/unrecognized_field")
        .map(|f| (f.severity, f.location.json_path.to_string()))
        .collect()
}

/// The findings as `(code, severity, text)`, the shape of a `<name>.expected.json` list.
pub fn listed(d: &Diagnostics) -> Vec<(String, String, String)> {
    d.iter()
        .filter(|f| f.severity > Severity::Info)
        .map(|f| {
            (
                f.code.id().to_owned(),
                f.severity.to_string(),
                f.code.to_string(),
            )
        })
        .collect()
}

/// The `(code, severity, text)` rows of the expected-diagnostics fixture `path`.
pub fn expected_list(path: &str) -> Vec<(String, String, String)> {
    let value: bedrock_addon_json::Value =
        bedrock_addon_json::from_str_jsonc(&fixture(path)).unwrap();
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            let member = |key: &str| {
                row.as_object()
                    .unwrap()
                    .get(key)
                    .unwrap()
                    .as_str()
                    .unwrap()
                    .to_owned()
            };
            (member("code"), member("severity"), member("text"))
        })
        .collect()
}

/// An item written as `name`.
pub fn item(name: &str) -> CatalogItem {
    CatalogItem {
        name: ItemId::parse(name),
    }
}

/// A named group.
pub fn named(name: &str, icon: Option<&str>, items: &[&str]) -> Group {
    Group {
        group_identifier: Some(GroupIdentifier {
            name: name.to_owned(),
            icon: icon.map(item),
        }),
        items: items.iter().copied().map(item).collect(),
    }
}

/// A group of loose items.
pub fn loose(items: &[&str]) -> Group {
    Group {
        group_identifier: None,
        items: items.iter().copied().map(item).collect(),
    }
}

/// One `categories` entry.
pub fn category(category_name: CategoryName, groups: Vec<Group>) -> Category {
    Category {
        category_name,
        groups,
    }
}

/// A catalogue of `categories`.
pub fn catalog(categories: Vec<Category>) -> CraftingCatalog {
    CraftingCatalog { categories }
}

/// The document of `all_categories.json`, built by hand.
pub fn all_categories() -> CraftingCatalog {
    catalog(vec![
        category(
            CategoryName::Construction,
            vec![named(
                "custom:building",
                Some("custom:item1"),
                &["custom:item1", "custom:item2"],
            )],
        ),
        category(
            CategoryName::Equipment,
            vec![named(
                "custom:tools",
                Some("custom:my_icon:1"),
                &["custom:item3"],
            )],
        ),
        category(
            CategoryName::Items,
            vec![loose(&["custom:item4", "minecraft:stone"])],
        ),
        category(
            CategoryName::Nature,
            vec![named("custom:plants", None, &[])],
        ),
    ])
}
