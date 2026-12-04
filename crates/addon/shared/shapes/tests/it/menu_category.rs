//! `MenuCategory` and `CreativeCategory`: the object round trips; the five
//! category spellings; and the per-family constraints are not the type's.

use bedrock_addon_core::molang::JsonType;
use bedrock_addon_core::read::StrictBool;
use bedrock_addon_core::schema::Schema;
use bedrock_addon_core::shared::ShapeErrorKind;
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::Unknown;
use bedrock_addon_json::Value;
use bedrock_addon_shared_shapes::{CreativeCategory, MenuCategory};
use bedrock_addon_test_support::value::{compact, read, round_trip};

use crate::common::read_fixture;

/// [`compact`] with a document's unknown members.
fn compact_with(value: &MenuCategory, unknown: &Unknown) -> String {
    {
        let mut out = Vec::new();
        let style = bedrock_addon_json::WriteStyle {
            indent: bedrock_addon_json::Indent::Compact,
            trailing_newline: false,
        };
        bedrock_addon_core::document::write_json_with(value, unknown, &mut out, style).unwrap();
        String::from_utf8(out).unwrap()
    }
}

#[test]
fn every_member_round_trips() {
    let m: MenuCategory = round_trip(
        r#"{"category": "nature", "group": "minecraft:itemGroup.name.planks", "is_hidden_in_commands": true}"#,
    );
    assert_eq!(m.category, Some(CreativeCategory::Nature));
    assert_eq!(m.group.as_deref(), Some("minecraft:itemGroup.name.planks"));
    assert_eq!(m.is_hidden_in_commands, Some(StrictBool(true)));
}

#[test]
fn an_empty_object_has_every_member_absent() {
    let m: MenuCategory = round_trip("{}");
    assert_eq!(m, MenuCategory::default());
}

#[test]
fn the_five_category_spellings_read_and_write_back() {
    for (name, category) in [
        ("construction", CreativeCategory::Construction),
        ("nature", CreativeCategory::Nature),
        ("equipment", CreativeCategory::Equipment),
        ("items", CreativeCategory::Items),
        ("none", CreativeCategory::ItemCommandOnly),
    ] {
        assert_eq!(
            round_trip::<CreativeCategory>(&format!(r#""{name}""#)),
            category
        );
    }
}

#[test]
fn other_category_spellings_are_refused() {
    let wrong_type = |found| ShapeErrorKind::WrongType {
        expected: "a category name",
        found,
    };
    for (json, kind) in [
        (r#""Nature""#, ShapeErrorKind::UnknownName),
        (r#""all""#, ShapeErrorKind::UnknownName),
        (r#""undefined""#, ShapeErrorKind::UnknownName),
        ("1", wrong_type(JsonType::Number)),
        ("null", wrong_type(JsonType::Null)),
    ] {
        let value: Value = bedrock_addon_json::from_str_jsonc(json).unwrap();
        let e = CreativeCategory::try_from(value).expect_err("must be rejected");
        assert_eq!((e.path, e.kind), (JsonPath::new(), kind), "{json}");
        assert!(read::<CreativeCategory>(json).is_none(), "{json}");
    }
}

#[test]
fn undefined_is_written_as_none() {
    let m = MenuCategory {
        category: Some(CreativeCategory::Undefined),
        ..MenuCategory::default()
    };
    assert_eq!(compact(&m), r#"{"category":"none"}"#);
}

#[test]
fn all_cannot_be_written() {
    let m = MenuCategory {
        category: Some(CreativeCategory::All),
        ..MenuCategory::default()
    };
    assert!(bedrock_addon_json::to_text(&m).is_err());
    assert_eq!(CreativeCategory::All.name(), None);
}

/// The path and code of each error the reading of `text` as a `MenuCategory` tells.
fn refused(text: &str) -> Vec<(String, &'static str)> {
    use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
    use bedrock_addon_core::read::{Node, Read};
    use bedrock_addon_core::schema::FromJson;
    let json: Value = bedrock_addon_json::from_str_jsonc(text).unwrap();
    let mut found = Diagnostics::default();
    {
        let mut read = Read::new(
            bedrock_addon_core::versioning::Reading::DOCUMENT,
            &mut found,
        );
        let _ = MenuCategory::from_json(&Node::new(&json, JsonPath::new()), &mut read);
    }
    found
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .map(|f| (f.location.json_path.to_string(), f.code.id()))
        .collect()
}

#[test]
fn is_hidden_in_commands_takes_a_boolean_only() {
    for json in ["1", r#""true""#] {
        let text = format!(r#"{{"is_hidden_in_commands": {json}}}"#);
        assert_eq!(
            refused(&text),
            [("is_hidden_in_commands".to_owned(), "core/invalid_type")],
            "{json}"
        );
        assert!(read::<MenuCategory>(&text).is_none(), "{json}");
    }
}

#[test]
fn the_family_constraints_are_not_the_type_s() {
    // A block requires `category` and a namespaced `group`; an item limits `group` to 256
    // characters. The shared type takes all of these; each family checks its own rules.
    let long = "a".repeat(300);
    let m: MenuCategory = read(&format!(r#"{{"group": "{long}"}}"#)).unwrap();
    assert_eq!(m.category, None);
    assert_eq!(m.group.as_deref(), Some(long.as_str()));
    let m: MenuCategory = read(r#"{"category": "items", "group": "no namespace"}"#).unwrap();
    assert_eq!(m.group.as_deref(), Some("no namespace"));
}

/// `text` read as a `MenuCategory` by the document reading: the unknown members it keeps.
fn kept_unknown(text: &str) -> (usize, Unknown) {
    use bedrock_addon_core::read::{Node, Read};
    let parsed =
        bedrock_addon_json::parse::parse(text, bedrock_addon_json::parse::Options::default())
            .unwrap();
    let mut d = bedrock_addon_core::diagnostic::Diagnostics::default();
    {
        let mut read = Read::new(bedrock_addon_core::versioning::Reading::DOCUMENT, &mut d);
        let _ = bedrock_addon_core::schema::read_document::<MenuCategory>(
            &Node::parsed(&parsed, JsonPath::new()),
            &mut read,
        );
    }
    let told = d
        .iter()
        .filter(|f| f.is(&bedrock_addon_core::diagnostic::codes::UNRECOGNIZED_FIELD))
        .count();
    (told, d.unknown().clone())
}

#[test]
fn unknown_members_are_kept_by_the_family_walk() {
    let text = r#"{"category": "items", "note": 1}"#;
    let m: MenuCategory = read(text).unwrap();
    let (unknown, kept) = kept_unknown(text);
    assert_eq!(unknown, 1);
    assert_eq!(kept.get(&JsonPath::new(), "note"), Some(&Value::from(1i64)));
    assert_eq!(compact_with(&m, &kept), r#"{"category":"items","note":1}"#);
}

/// A member named like the skipped `extra` field is an unknown member.
#[test]
fn a_member_named_extra_is_an_unknown_member() {
    let text = r#"{"category": "items", "extra": {"group": "x"}}"#;
    let m: MenuCategory = read(text).unwrap();
    assert_eq!(
        compact(&m),
        r#"{"category":"items"}"#,
        "the member's object is not read into the side-car"
    );
    let (unknown, kept) = kept_unknown(text);
    assert_eq!(unknown, 1);
    assert_eq!(
        compact_with(&m, &kept),
        r#"{"category":"items","extra":{"group":"x"}}"#
    );
}

#[test]
fn construction_is_the_construction_tab_without_a_group() {
    let m = MenuCategory::construction();
    assert_eq!(m.category, Some(CreativeCategory::Construction));
    assert_eq!(compact(&m), r#"{"category":"construction"}"#);
}

/// An item's menu categories: an empty one and one whose group has no namespace.
#[derive(Schema)]
struct ItemMenuCategories {
    empty: MenuCategory,
    group_without_namespace: MenuCategory,
}

#[test]
fn an_item_group_without_a_namespace_reads_with_its_category() {
    let fixture: ItemMenuCategories =
        read_fixture(include_str!("../fixtures/item/menu_category.json"));
    // The namespace rule that fails the item at 1.21.60 is item's; the type reads the group.
    let m = &fixture.group_without_namespace;
    assert_eq!(m.category, Some(CreativeCategory::Items));
    assert_eq!(m.group.as_deref(), Some("bundles"));
}
