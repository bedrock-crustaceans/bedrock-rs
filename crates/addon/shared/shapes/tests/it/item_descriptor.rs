//! `ItemDescriptor`: the five JSON forms round trip with their `form`; a wrong shape is kept as
//! `Invalid` with vanilla's `InvalidType` text; several keys follow the interim rule of taking one
//! and keeping the rest.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::id::ItemId;
use bedrock_addon_core::molang::{MolangSource, SourceForm};
use bedrock_addon_core::schema::Schema;
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::Value;
use bedrock_addon_shared_shapes::{BlockDescriptor, ItemDescriptor, ItemDescriptorForm};
use bedrock_addon_test_support::value::{compact, normalised, read, round_trip};

use crate::common::{path, read_fixture, unrecognized_at, value};

/// The id and form of an `Item` descriptor.
fn item(descriptor: &ItemDescriptor) -> (&str, ItemDescriptorForm) {
    match descriptor {
        ItemDescriptor::Item { id, form, .. } => (id.as_str(), *form),
        other => panic!("not an item: {other:?}"),
    }
}

#[test]
fn a_string_names_one_item() {
    let d: ItemDescriptor = round_trip(r#""minecraft:stick""#);
    assert_eq!(item(&d), ("minecraft:stick", ItemDescriptorForm::String));
    assert!(d.check(&JsonPath::new()).is_empty());
}

#[test]
fn the_item_object_names_one_item() {
    let d: ItemDescriptor = round_trip(r#"{"item": "minecraft:stick"}"#);
    assert_eq!(item(&d), ("minecraft:stick", ItemDescriptorForm::Item));
}

#[test]
fn the_name_object_names_one_item() {
    // The cereal writer's form (re-serialised `storage_item.banned_items`).
    let d: ItemDescriptor = round_trip(r#"{"name": "minecraft:shulker_box"}"#);
    assert_eq!(
        item(&d),
        ("minecraft:shulker_box", ItemDescriptorForm::Name)
    );
}

#[test]
fn a_legacy_aux_item_is_kept_as_written() {
    let d: ItemDescriptor = round_trip(r#""minecraft:wool:3""#);
    let ItemDescriptor::Item { id, .. } = &d else {
        panic!("not an item")
    };
    assert_eq!(id, &ItemId::new("minecraft:wool").unwrap());
    assert_eq!(id.aux(), Some(3));
}

#[test]
fn the_tags_form_holds_a_molang_expression() {
    let d: ItemDescriptor = round_trip(r#"{"tags": "query.any_tag('minecraft:planks')"}"#);
    let ItemDescriptor::Tags { tags, extra } = &d else {
        panic!("not tags")
    };
    assert_eq!(tags.as_str(), "query.any_tag('minecraft:planks')");
    assert!(matches!(tags.form(), SourceForm::String { .. }));
    assert!(extra.is_empty());
}

#[test]
fn the_object_form_of_tags_is_read_with_its_version() {
    // The object form is read (and written back); pass 1 of the Molang check rejects it.
    let d: ItemDescriptor =
        round_trip(r#"{"tags": {"expression": "q.any_tag('a')", "version": 12}}"#);
    let ItemDescriptor::Tags { tags, .. } = &d else {
        panic!("not tags")
    };
    assert_eq!(tags, &MolangSource::object("q.any_tag('a')", 12));
}

#[test]
fn item_tag_names_every_item_with_the_tag() {
    let d: ItemDescriptor = round_trip(r#"{"item_tag": "minecraft:planks"}"#);
    assert!(
        matches!(&d, ItemDescriptor::ItemTag { item_tag, .. } if item_tag == "minecraft:planks")
    );
}

#[test]
fn a_wrong_shape_is_kept_and_reported_as_invalid_type() {
    for json in [
        "5",
        "true",
        "[]",
        "{}",
        r#"{"item": 5}"#,
        r#"{"tags": 3}"#,
        r#"{"item_tag": ["a"]}"#,
        // A number is no tag: the string members are strict.
        r#"{"item_tag": 5}"#,
        r#"{"name": 5}"#,
        r#"{"other": "minecraft:stick"}"#,
    ] {
        let d: ItemDescriptor = round_trip(json);
        assert!(matches!(d, ItemDescriptor::Invalid(_)), "{json}");
        let found = d.check(&JsonPath::new());
        assert_eq!(found.len(), 1, "{json}");
        let finding = found.iter().next().unwrap();
        // The game logs an error at level 3 and builds an empty descriptor, so the document loads
        // on: a kept error.
        assert_eq!(finding.severity, Severity::Error);
        assert!(finding.kept);
        assert_eq!(
            finding.code.id(),
            "shapes/item_descriptor_shape",
            "{json}: {:?}",
            finding.code
        );
        assert_eq!(
            finding.code.vanilla(),
            Some(
                format!("ItemDescriptor requires a string, {{\"item\": string}}, or {{\"tags\": string}} or {{\"item_tag\": string}}. ItemDescriptor cannot parse {}\n", normalised(json))
                .to_string()
            ),
            "{json}"
        );
    }
}

#[test]
fn null_in_a_list_is_a_wrong_shape() {
    let list: Vec<ItemDescriptor> = read(r#"[null, "minecraft:stick"]"#).unwrap();
    assert_eq!(list[0], ItemDescriptor::Invalid(Value::NULL));
}

#[test]
fn null_in_an_optional_member_is_absent() {
    let member: Option<ItemDescriptor> = read("null").unwrap();
    assert_eq!(member, None);
}

#[test]
fn unknown_members_are_kept_at_their_level() {
    let d: ItemDescriptor = round_trip(r#"{"item": "minecraft:stick", "count": 2}"#);
    let ItemDescriptor::Item { extra, .. } = &d else {
        panic!("not an item")
    };
    assert_eq!(extra.get("count"), Some(&Value::from(2i64)));
}

#[test]
fn an_unknown_member_is_an_information_at_its_path() {
    // The item descriptor is read from a `Json::Value`, which ignores the rest in silence: an
    // information, because the game says nothing about the unknown members.
    let d = ItemDescriptor::from(value(r#"{"item": "a:b", "count": 2}"#));
    let found = d.check(&path(&["i"]));
    assert_eq!(found.len(), 1);
    assert_eq!(
        unrecognized_at(&found, Severity::Info),
        [path(&["i", "count"])]
    );
}

#[test]
fn the_keys_passed_over_are_not_reported_as_unknown() {
    // The keys the several-keys rule passed over are reported by its own information.
    let d = ItemDescriptor::from(value(r#"{"item": "a:b", "tags": "x"}"#));
    assert!(unrecognized_at(&d.check(&JsonPath::new()), Severity::Info).is_empty());
}

#[test]
fn several_keys_take_item_then_name_then_tags_then_item_tag() {
    let d: ItemDescriptor =
        read(r#"{"tags": "q.any_tag('a')", "item_tag": "b", "name": "c:d"}"#).unwrap();
    assert_eq!(item(&d), ("c:d", ItemDescriptorForm::Name));
    let d: ItemDescriptor = read(r#"{"item_tag": "b", "tags": "x"}"#).unwrap();
    assert!(matches!(&d, ItemDescriptor::Tags { .. }));
}

#[test]
fn several_keys_are_an_information() {
    let d: ItemDescriptor =
        read(r#"{"tags": "q.any_tag('a')", "item_tag": "b", "name": "c:d"}"#).unwrap();
    let found = d.check(&JsonPath::new());
    assert_eq!(found.len(), 1);
    let finding = found.iter().next().unwrap();
    assert!(finding.is(&core_codes::INVALID_VALUE));
    // The game's constructor logs nothing for several keys, so the crate reports an information.
    assert_eq!(finding.severity, Severity::Info);
}

#[test]
fn the_keys_passed_over_are_written_after_the_chosen_one() {
    let d: ItemDescriptor =
        read(r#"{"tags": "q.any_tag('a')", "item_tag": "b", "name": "c:d"}"#).unwrap();
    assert_eq!(
        compact(&d),
        r#"{"name":"c:d","tags":"q.any_tag('a')","item_tag":"b"}"#
    );
}

#[test]
fn a_finding_is_located_under_the_path_given() {
    let d: ItemDescriptor = read("5").unwrap();
    let mut at = JsonPath::new();
    at.push("repair_items");
    at.push_index(0);
    let found = d.check(&at);
    assert_eq!(found.iter().next().unwrap().location.json_path, at);
}

#[test]
fn constructors_write_the_plain_forms() {
    let id = ItemId::new("minecraft:apple").unwrap();
    assert_eq!(compact(&ItemDescriptor::item(id)), r#""minecraft:apple""#);
    assert_eq!(
        compact(&ItemDescriptor::item_tag("minecraft:logs")),
        r#"{"item_tag":"minecraft:logs"}"#
    );
    let tags = MolangSource::string_without_context("q.any_tag('x')");
    assert_eq!(
        compact(&ItemDescriptor::tags(tags)),
        r#"{"tags":"q.any_tag('x')"}"#
    );
}

#[test]
fn repair_items_keep_their_tags_expressions_as_written() {
    #[derive(Schema)]
    struct Repair {
        items: Vec<ItemDescriptor>,
    }
    #[derive(Schema)]
    struct Speed {
        block: BlockDescriptor,
        speed: u32,
    }
    #[derive(Schema)]
    struct Fixture {
        repair_items: Vec<Repair>,
        destroy_speeds: Vec<Speed>,
    }
    let fixture: Fixture = read_fixture(include_str!("../fixtures/item/descriptor_tags.json"));
    let tags = |d: &ItemDescriptor| match d {
        ItemDescriptor::Tags { tags, .. } => tags.as_str().to_owned(),
        other => panic!("not tags: {other:?}"),
    };
    assert_eq!(
        tags(&fixture.repair_items[0].items[0]),
        "query.any_tag('planks')"
    );
    // Kept although the compile pass rejects it (outside the `{tags}` query set).
    assert_eq!(tags(&fixture.repair_items[1].items[0]), "query.is_baby");
}
