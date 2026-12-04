//! The menu category as it is written: what the author wrote, what an upgrade states, and what
//! a caller sets.

use bedrock_addon_core::document::Content;
use bedrock_addon_core::id::ItemId;
use bedrock_addon_family_item::Item;
use bedrock_addon_family_item::MenuCategoryPresence as Presence;
use bedrock_addon_family_item::component::MaxStackSize;
use bedrock_addon_shared_shapes::CreativeCategory;

use super::super::common::*;

/// The `description` object the writer gives for `json`, as compact JSON text.
fn written_description(json: &str) -> String {
    let written = loads(json, &third_party()).to_json().unwrap();
    let value: bedrock_addon_json::Value = bedrock_addon_json::from_str_jsonc(&written).unwrap();
    let description = &value.as_object().unwrap()["minecraft:item"]
        .as_object()
        .unwrap()["description"];
    compact(description)
}

/// From 1.21.110 an absent `category` is `none`, the format's own default: the writer does not
/// write a `menu_category` or a `category` the author left out, and keeps one the author wrote,
/// `none` included.
#[test]
fn a_menu_category_the_author_did_not_write_is_not_written_back() {
    for version in ["1.21.110", "1.26.30"] {
        assert_eq!(
            written_description(&described(version, "")),
            r#"{"identifier":"demo:x"}"#,
            "{version}: no menu_category"
        );
        assert_eq!(
            written_description(&described(version, r#", "menu_category": {}"#)),
            r#"{"identifier":"demo:x","menu_category":{}}"#,
            "{version}: an empty menu_category"
        );
        assert_eq!(
            written_description(&described(
                version,
                r#", "menu_category": {"group": "demo:tools"}"#
            )),
            r#"{"identifier":"demo:x","menu_category":{"group":"demo:tools"}}"#,
            "{version}: a group alone"
        );
        assert_eq!(
            written_description(&described(
                version,
                r#", "menu_category": {"category": "none"}"#
            )),
            r#"{"identifier":"demo:x","menu_category":{"category":"none"}}"#,
            "{version}: a written none"
        );
        assert_eq!(
            written_description(&described(
                version,
                r#", "menu_category": {"category": "items"}"#
            )),
            r#"{"identifier":"demo:x","menu_category":{"category":"items"}}"#,
            "{version}: a written category"
        );
    }
}

/// The written text of each presence a description can have reads back to the same
/// description, presence included.
#[test]
fn a_written_description_reads_back_with_its_presence_record() {
    for (members, ..) in PRESENCE_ROWS {
        for version in ["1.21.110", "1.26.30"] {
            let json = described(version, members);
            let description = description_of(&json);
            let written_text = loads(&json, &third_party()).to_json().unwrap();
            assert_eq!(description_of(&written_text), description, "{written_text}");
        }
    }
}

/// A document below 1.21.110 is upgraded with the category its own format gives an absent
/// one (`Undefined` from 1.21.60, `items` below): the newest format would read the absence as
/// `none`, so that category is stated and written, whatever the document wrote. `Undefined`
/// has no spelling of its own at 1.21.110 and later: it is written as `none` and reads back
/// as a written `none`.
#[test]
fn an_upgraded_documents_category_is_stated_and_written() {
    for (version, category, reads_back) in [
        (
            "1.21.90",
            CreativeCategory::Undefined,
            CreativeCategory::ItemCommandOnly,
        ),
        ("1.21.50", CreativeCategory::Items, CreativeCategory::Items),
    ] {
        let json = described(version, "");
        let description = description_of(&json);
        assert_eq!(
            description.menu_category.category,
            Some(category),
            "{version}"
        );
        assert!(description.category_is_written(), "{version}");
        let written_text = loads(&json, &third_party()).to_json().unwrap();
        let again = description_of(&written_text);
        assert_eq!(
            again.menu_category.category,
            Some(reads_back),
            "{written_text}"
        );
        assert_eq!(again.menu_category_presence, Presence::Category);
        assert!(again.category_is_written());
    }
}

/// The `description` object the newest writer gives for `item`, as compact JSON text.
fn description_written(item: &Item) -> String {
    let value: bedrock_addon_json::Value =
        bedrock_addon_json::from_str_jsonc(&item.to_json().unwrap()).unwrap();
    compact(
        &value.as_object().unwrap()["minecraft:item"]
            .as_object()
            .unwrap()["description"],
    )
}

/// A new component-based item, which is shown to commands only.
fn new_component_item() -> Item {
    let mut item = Item::new(ItemId::parse("demo:x"));
    item.description.menu_category.category = Some(CreativeCategory::ItemCommandOnly);
    item.components.insert(MaxStackSize::new(16));
    item
}

/// Without a component the item is the legacy item format, which has no `menu_category`: a
/// category set on it is refused there.
#[test]
fn a_category_set_on_an_item_without_a_component_is_refused() {
    let mut item = Item::new(ItemId::parse("demo:x"));
    item.description.menu_category.category = Some(CreativeCategory::Equipment);
    assert!(
        format!("{:?}", item.to_json()).contains(r#"Key("menu_category")"#),
        "{:?}",
        item.to_json()
    );
}

/// A new item writes no `menu_category` until one is set.
#[test]
fn a_new_item_writes_no_menu_category() {
    let item = new_component_item();
    assert_eq!(item.description.menu_category_presence, Presence::Absent);
    assert!(!item.description.category_is_written());
    assert_eq!(description_written(&item), r#"{"identifier":"demo:x"}"#);
}

/// A category set on an item is written although the document had none.
#[test]
fn a_category_set_by_the_caller_is_written() {
    let mut item = new_component_item();
    item.description.menu_category.category = Some(CreativeCategory::Equipment);
    assert!(item.description.category_is_written());
    assert_eq!(
        description_written(&item),
        r#"{"identifier":"demo:x","menu_category":{"category":"equipment"}}"#
    );
}

/// A group alone is written without inventing the category.
#[test]
fn a_group_set_by_the_caller_is_written_alone() {
    let mut item = new_component_item();
    item.description.menu_category.group = Some("demo:tools".to_owned());
    assert_eq!(
        description_written(&item),
        r#"{"identifier":"demo:x","menu_category":{"group":"demo:tools"}}"#
    );
}

/// An explicit `none` is asked for through the presence record.
#[test]
fn a_none_category_is_written_when_the_presence_record_asks_for_it() {
    let mut item = new_component_item();
    item.description.menu_category_presence = Presence::Category;
    assert_eq!(
        description_written(&item),
        r#"{"identifier":"demo:x","menu_category":{"category":"none"}}"#
    );
}

/// A JSON value on one line without spaces, as these tests spell their expectations.
fn compact(value: &bedrock_addon_json::Value) -> String {
    let mut out = String::new();
    let mut in_text = false;
    let mut escaped = false;
    for c in bedrock_addon_json::to_text(value).unwrap().chars() {
        if in_text {
            out.push(c);
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => in_text = false,
                _ => {}
            }
        } else if c == '"' {
            in_text = true;
            out.push(c);
        } else if !c.is_whitespace() {
            out.push(c);
        }
    }
    out
}
