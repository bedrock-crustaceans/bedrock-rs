//! What the strict 1.26.50 format refuses (an unknown member, `events`, the side-car, an item
//! without a registered component): the newest writer writes the item as a 1.26.0 legacy
//! component document where that text reads back as the item, and otherwise refuses it at the
//! member; it never drops the member in silence.

use bedrock_addon_core::document::{ComponentRef, Content};
use bedrock_addon_core::id::ItemId;
use bedrock_addon_family_item::component::MaxStackSize;
use bedrock_addon_family_item::{Item, ItemFormat};

use super::super::common::*;

/// An older document with an unknown description member, an unknown member of a component and
/// `events` (warnings in its own slice).
const OLDER_WITH_UNKNOWN_MEMBERS: &str = r#"{"format_version": "1.21.90", "minecraft:item": {
        "description": {"identifier": "demo:old", "mystery": 1},
        "components": {"minecraft:tags": {"tags": ["demo:shiny"], "note": "kept"}, "minecraft:icon": "x"},
        "events": {"demo:e": {"run_command": {"command": ["say hi"]}}}}}"#;

#[test]
fn an_older_document_s_unknown_members_are_held_at_their_level() {
    let first = loads(OLDER_WITH_UNKNOWN_MEMBERS, &third_party());
    let held = newest_payload(&first);
    for member in ["\"mystery\"", "\"note\"", "\"events\""] {
        assert!(held.contains(member), "{member}: {held}");
    }
}

/// The strict 1.26.50 format refuses each of an older document's unknown members: the newest
/// writer refuses the item at the first of them.
#[test]
fn the_newest_writer_refuses_an_older_document_at_its_first_unknown_member() {
    let first = loads(OLDER_WITH_UNKNOWN_MEMBERS, &third_party());
    assert!(refused_at(
        &first.to_json(),
        "minecraft:item/description/mystery"
    ));
}

/// The newest writer reads the text it would write to find what the strict format refuses: a
/// member written `null` is read as absent there, so a component the older format held as
/// written is still read and its unbound members are told.
#[test]
fn the_newest_writer_reads_a_null_member_as_absent_to_find_the_members_it_refuses() {
    let older = item(
        "1.20.30",
        "demo:old",
        r#""minecraft:storage_item": {"max_slots": null, "max_weight_limit": 32}"#,
    );
    let first = loads(&older, &third_party());
    assert!(refused_at(
        &first.to_json(),
        "minecraft:item/components/minecraft:storage_item/max_weight_limit"
    ));
}

/// An item cannot be written with the side-car it holds: the 1.26.50 format binds no side-car
/// and the 1.26.0 root binds it as a deprecated name the game refuses, so no text reads back
/// as the item, and the writer refuses it at the side-car.
#[test]
fn an_item_holding_a_side_car_is_refused_at_it() {
    let held = loads(
        &item(
            "1.20.30",
            "demo:x",
            r#""minecraft:on_use": {"on_use": {"event": "e"}}, "minecraft:max_stack_size": 16"#,
        ),
        &allowlisted(),
    );
    assert!(!held.deprecated.is_empty(), "the legacy trigger is held");
    assert!(refused_at(
        &held.to_json(),
        "minecraft:item/__deprecated_components"
    ));
}

/// An unknown member named `__deprecated_components` among the kept ones (a value only a
/// caller can build: a file's member of that name is read as the side-car or as the other) is
/// refused at the member, beside the held side-car and alone: the writer wrote the first and
/// left the second out without a word.
#[test]
fn an_unknown_side_car_member_is_refused_not_dropped() {
    let mut held = loads(
        &item(
            "1.20.30",
            "demo:x",
            r#""minecraft:on_use": {"on_use": {"event": "e"}}, "minecraft:max_stack_size": 16"#,
        ),
        &allowlisted(),
    );
    let item_at = bedrock_addon_json::JsonPath::of_keys(["minecraft:item"]);
    held.unknown_mut().put(
        &item_at,
        "__deprecated_components",
        bedrock_addon_json::from_str_jsonc(r#"{"zz": 1}"#).unwrap(),
    );
    assert!(refused_at(
        &held.to_json(),
        "minecraft:item/__deprecated_components"
    ));
    // Alone, the unknown member is also refused: the strict 1.26.50 format does not bind it.
    let mut alone = held.map(|_| {
        let mut alone = Item::new(ItemId::parse("demo:x"));
        alone.components.insert(MaxStackSize::new(16));
        alone
    });
    *alone.unknown_mut() = bedrock_addon_json::Unknown::new();
    alone.unknown_mut().put(
        &item_at,
        "__deprecated_components",
        bedrock_addon_json::from_str_jsonc(r#"{"zz": 1}"#).unwrap(),
    );
    assert!(refused_at(
        &alone.to_json(),
        "minecraft:item/__deprecated_components"
    ));
}

/// What the load says of a component-based item it leaves without a registered component.
fn told_at_components(document: &bedrock_addon_core::document::Document<Item>) -> usize {
    document
        .diagnostics()
        .iter()
        .filter(|f| {
            f.code.id() == "core/invalid_value"
                && f.severity == bedrock_addon_core::diagnostic::Severity::Info
                && f.phase == bedrock_addon_core::diagnostic::Phase::Validate
                && f.location.json_path.to_string() == "minecraft:item/components"
        })
        .count()
}

/// A component-based item whose only component is the list `minecraft:custom_components`.
const LISTED_CUSTOM_COMPONENT: &str = r#""minecraft:custom_components": ["demo:shake"]"#;

/// A document is component-based to the game by a REGISTERED component of its `components`
/// (`isComponentBasedItemSchema`): keyed custom components are not registered, so the newest
/// format has no text for an item that holds nothing else. An older document whose only
/// component is the list is such an item once it is upgraded: the load says so at
/// `components`, ours (the game is silent), an information, and the finding says what is
/// wrong in words of ours (the code alone is "invalid value").
#[test]
fn an_item_of_custom_components_alone_is_told_at_the_load() {
    for version in ["1.21.10", "1.21.80"] {
        let document = loads(
            &item(version, "demo:x", LISTED_CUSTOM_COMPONENT),
            &third_party(),
        );
        assert_eq!(
            told_at_components(&document),
            1,
            "{version}: {:?}",
            document.diagnostics()
        );
        assert!(
            document.diagnostics().iter().any(|f| f
                .to_string()
                .ends_with("invalid value: no registered component is left, so the newest format reads the item as a legacy item: it is not written")),
            "{:?}",
            document.diagnostics()
        );
        assert!(
            document
                .diagnostics()
                .iter()
                .filter(|f| f.to_string().contains("no registered component is left"))
                .all(|f| f.severity == bedrock_addon_core::diagnostic::Severity::Info)
        );
    }
}

/// The item of custom components alone is held component-based, with its custom component,
/// and the writer refuses it at `components` instead of writing a text that reads back as a
/// legacy item without its components.
#[test]
fn an_item_of_custom_components_alone_is_held_and_refused_at_components() {
    for version in ["1.21.10", "1.21.80"] {
        let held = loads(
            &item(version, "demo:x", LISTED_CUSTOM_COMPONENT),
            &third_party(),
        )
        .into_value();
        assert_eq!(held.legacy.format, ItemFormat::DataDriven, "{version}");
        assert_eq!(
            held.components.iter().count(),
            1,
            "{version}: the custom component is held"
        );
        assert!(
            refused_at_components(&held.to_json()),
            "{version}: {:?}",
            held.to_json()
        );
    }
}

/// The list of a newest-format document is a deprecated name: a 1.26.30 file with it is
/// refused.
#[test]
fn a_1_26_30_item_with_the_custom_component_list_is_refused() {
    let both = r#""minecraft:custom_components": ["demo:shake"], "demo:shake": {"a": 1}"#;
    let d = rejects(&item("1.26.30", "demo:x", both), &third_party());
    assert!(
        d.iter().any(
            |f| f.severity == bedrock_addon_core::diagnostic::Severity::Error
                && f.code.id() == "core/member_deprecated"
                && f.location.json_path.to_string()
                    == "minecraft:item/components/minecraft:custom_components"
                && f.code.to_string() == "member \"minecraft:custom_components\" is deprecated"
        ),
        "{d:#?}"
    );
}

/// Beside one registered component the item is component-based: nothing is told, it is
/// written in the newest format and reads back as the item it was.
#[test]
fn custom_components_beside_a_registered_component_are_written_and_read_back() {
    for version in ["1.21.10", "1.21.80"] {
        let with = format!(r#"{LISTED_CUSTOM_COMPONENT}, "minecraft:max_stack_size": 16"#);
        let document = loads(&item(version, "demo:x", &with), &third_party());
        assert_eq!(
            told_at_components(&document),
            0,
            "{version}: {:?}",
            document.diagnostics()
        );
        let held = document.into_value();
        let written = held.to_json().expect("written");
        let again = loads(&written, &third_party());
        assert_eq!(told_at_components(&again), 0, "{version}");
        let again = again.into_value();
        assert_eq!(
            again.legacy.format,
            ItemFormat::DataDriven,
            "{version}: {written}"
        );
        // (`from_v1_list` records that the file had the list: the written text has the keys.)
        assert_eq!(again.components.iter().count(), 2, "{version}: {written}");
        assert!(
            again.components.iter().any(
                |entry| matches!(entry, ComponentRef::Custom(custom) if custom.name == "demo:shake")
            ),
            "{version}: {written}"
        );
        assert_eq!(
            again.to_json().expect("written again"),
            written,
            "{version}"
        );
    }
}

/// A component-based item the caller completes with a registered component is written.
#[test]
fn an_item_of_custom_components_completed_by_the_caller_is_written() {
    let mut held = loads(
        &item("1.21.10", "demo:x", LISTED_CUSTOM_COMPONENT),
        &third_party(),
    )
    .into_value();
    held.components.insert(MaxStackSize::new(16));
    let written = held.to_json().expect("written");
    let again = loads(&written, &third_party()).into_value();
    assert_eq!(again.legacy.format, ItemFormat::DataDriven, "{written}");
    assert_eq!(again.components.iter().count(), 2, "{written}");
}

/// An item built in memory with what a legacy document cannot hold (a side-car member, a
/// component that is not registered) and no registered component is refused at `components`,
/// where the registered component is missing, and never written into a text that reads back
/// without it.
#[test]
fn a_hand_built_item_without_a_registered_component_is_refused_at_components() {
    let new = || Item::new(ItemId::parse("demo:x"));
    let mut side_car = new();
    side_car.deprecated.render_offsets =
        Some(bedrock_addon_json::from_str_jsonc(r#""tools""#).unwrap());
    let mut unknown = new();
    unknown.components.insert_unknown(
        "demo:what",
        bedrock_addon_json::from_str_jsonc("{}").unwrap(),
    );
    let mut custom = new();
    custom
        .components
        .insert_custom(bedrock_addon_core::document::CustomComponent {
            name: "demo:shake".to_owned(),
            parameters: bedrock_addon_json::from_str_jsonc("{}").unwrap(),
            from_v1_list: false,
        });
    for item in [side_car, unknown, custom] {
        assert!(
            refused_at_components(&item.to_json()),
            "{:?}",
            item.to_json()
        );
    }
}

/// Beside a registered component, a custom component and an unknown one (a namespaced key,
/// read back as a custom component) are written and read back component-based.
#[test]
fn a_hand_built_custom_or_unknown_component_beside_a_registered_one_is_written() {
    let mut unknown = Item::new(ItemId::parse("demo:x"));
    unknown.components.insert_unknown(
        "demo:what",
        bedrock_addon_json::from_str_jsonc("{}").unwrap(),
    );
    let mut custom = Item::new(ItemId::parse("demo:x"));
    custom
        .components
        .insert_custom(bedrock_addon_core::document::CustomComponent {
            name: "demo:shake".to_owned(),
            parameters: bedrock_addon_json::from_str_jsonc("{}").unwrap(),
            from_v1_list: false,
        });
    for mut item in [unknown, custom] {
        item.components.insert(MaxStackSize::new(16));
        let written = item.to_json().expect("written");
        let again = loads(&written, &allowlisted()).into_value();
        assert_eq!(again.legacy.format, ItemFormat::DataDriven, "{written}");
    }
}

/// A hand-built side-car beside a registered component is no member of the strict 1.26.50
/// format, and a deprecated name of the 1.26.0 root: refused at it.
#[test]
fn a_hand_built_side_car_beside_a_registered_component_is_refused_at_it() {
    let mut side_car = Item::new(ItemId::parse("demo:x"));
    side_car.deprecated.render_offsets =
        Some(bedrock_addon_json::from_str_jsonc(r#""tools""#).unwrap());
    side_car.components.insert(MaxStackSize::new(16));
    assert!(
        refused_at(
            &side_car.to_json(),
            "minecraft:item/__deprecated_components"
        ),
        "{:?}",
        side_car.to_json()
    );
}

/// The newest writer never writes what the strict
/// 1.26.50 format refuses and never drops it silently. An upgraded item holding `events` (or
/// the side-car, or an unknown member) is written as a 1.26.0 legacy component document, the
/// newest format whose reader binds those members, when that text reads back as the same item.
#[test]
fn an_upgraded_item_with_events_is_written_at_1_26_0() {
    let older = r#"{"format_version": "1.20.50", "minecraft:item": {"description": {"identifier": "demo:old", "mystery": 1}, "components": {"minecraft:max_stack_size": 16, "minecraft:food": {"nutrition": 1, "on_consume": {"event": "demo:e"}}}, "events": {"demo:e": {"run_command": {"command": ["say hi"]}}}}}"#;
    let first = loads(older, &allowlisted());
    let written = first.to_json().expect("written at 1.26.0");
    assert!(
        written.contains("\"format_version\": \"1.26.0\""),
        "{written}"
    );
    for member in ["\"events\"", "\"mystery\""] {
        assert!(written.contains(member), "{member}: {written}");
    }
    let again = loads(&written, &allowlisted());
    let mut a = again.into_value();
    let mut b = first.into_value();
    a.legacy.shared.clear();
    b.legacy.shared.clear();
    assert_eq!(a, b, "{written}");
}

/// An item whose 1.26.0 text would not read back as itself (a use that starts
/// `if_first`, which the 1.26.30 step turns into `always`) and that holds `events` has no
/// text: `NotRepresentable` at the member the 1.26.50 format refuses.
#[test]
fn an_item_without_a_text_that_reads_back_is_not_representable() {
    let mut item = Item::new(ItemId::parse("demo:new"));
    item.components
        .insert(bedrock_addon_family_item::component::UseModifiers::new(1.0));
    item.events = Some(bedrock_addon_json::from_str_jsonc(r#"{"demo:e": {}}"#).unwrap());
    assert!(
        refused_at(&item.to_json(), "minecraft:item/events"),
        "{:?}",
        item.to_json()
    );
}

/// An item whose step fills
/// the side-car beside payload `events` holds both; neither is a member of the strict 1.26.50
/// format, so the newest writer refuses the item at the first of them, and writes
/// nothing the game would refuse.
#[test]
fn an_item_holding_a_side_car_and_events_is_refused_at_events() {
    let text = r#"{"format_version": "1.20.20", "minecraft:item": {"description": {"identifier": "demo:x"}, "components": {"minecraft:food": {"nutrition": 1, "on_consume": {"event": "a"}}, "minecraft:use_duration": 1.6}, "events": {"a": {}}}}"#;
    let document = loads(text, &allowlisted());
    let payload = newest_payload(&document);
    assert!(
        payload.contains("__deprecated_components") && payload.contains(r#""events""#),
        "the item holds both members: {payload}"
    );
    let written = document.to_json();
    assert!(refused_at(&written, "minecraft:item/events"), "{written:?}");
}

/// The load says where the newest writer refuses such an item, with the note
/// `NOT_IN_THE_NEWEST_FORMAT`: ours, the game reads the older file and says
/// nothing, an information.
#[test]
fn the_member_the_newest_format_refuses_is_noted_at_the_load_as_an_information() {
    let text = r#"{"format_version": "1.20.20", "minecraft:item": {"description": {"identifier": "demo:x"}, "components": {"minecraft:food": {"nutrition": 1, "on_consume": {"event": "a"}}, "minecraft:use_duration": 1.6}, "events": {"a": {}}}}"#;
    let document = loads(text, &allowlisted());
    let note: Vec<(String, bedrock_addon_core::diagnostic::Severity)> = document
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() == "core/invalid_value")
        .filter(|f| f.to_string().ends_with(
            "the newest format (1.26.50) does not bind this member and refuses a document with it: the item is written as a 1.26.0 document when that text reads back as the item, else not written",
        ))
        .map(|f| (f.location.json_path.to_string(), f.severity))
        .collect();
    assert_eq!(
        note,
        [(
            "minecraft:item/events".to_owned(),
            bedrock_addon_core::diagnostic::Severity::Info
        )]
    );
}

/// What the newest format says of a member it does not know is its own judgement: a file
/// below 1.20.60 is read without a word about an unknown member (its format accepts it), and
/// the member is kept. The newest format is a strict slice that refuses it, so the
/// newest writer refuses the item there; the as-written writer keeps it. Nothing is
/// lost in silence.
#[test]
fn an_unknown_description_member_of_an_older_file_is_kept_and_told_only_by_the_newest_format() {
    let cx = third_party();
    let text = r#"{"format_version": "1.20.30", "minecraft:item": {"description": {"identifier": "demo:x", "zz_unknown": 1}, "components": {"minecraft:max_stack_size": 16}}}"#;
    let first = loads(text, &cx);
    // (the load's one word is the note that the newest format refuses it; an
    // information of ours since)
    let told: Vec<String> = first
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() == "core/invalid_value")
        .map(|f| format!("{} {:?} at {}", f.code.id(), f.phase, f.location.json_path))
        .collect();
    assert_eq!(
        told,
        ["core/invalid_value Validate at minecraft:item/description/zz_unknown"]
    );
    let written = written_at_1_26_0(&first.to_json());
    assert!(written.contains(r#""zz_unknown": 1"#), "{written}");
    let as_read = written_as_read(text, &cx);
    assert!(as_read.contains(r#""zz_unknown": 1"#), "{as_read}");
}

/// A component-based item of `version` with a top-level `description.category`.
fn with_top_level_category(version: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:item": {{"description": {{"identifier": "demo:x", "category": "Nature"}}, "components": {{"minecraft:max_stack_size": 16, "minecraft:icon": "zz_icon"}}}}}}"#
    )
}

/// The findings at a top-level `description.category`, as `code Severity Phase`.
fn told_at_category(d: &bedrock_addon_core::diagnostic::Diagnostics) -> Vec<String> {
    d.iter()
        .filter(|f| {
            f.location.json_path.segments().last().is_some_and(|last| {
                matches!(last, bedrock_addon_json::JsonPathSegment::Key("category"))
            })
        })
        .filter(|f| f.location.json_path.segments().len() == 3)
        .map(|f| format!("{} {:?} {:?}", f.code.id(), f.severity, f.phase))
        .collect()
}

/// A top-level `description.category` of a file from 1.20.20 on is no member of its format.
/// From 1.20.20 to 1.20.50 the format reads it without a word and the game writes the document
/// on without it: it is not carried into the newest format, which would tell of it, and the
/// upgrade notes that it goes. The written text says nothing of it and is written as itself.
#[test]
fn a_top_level_category_is_noted_where_its_format_reads_it_in_silence_and_not_written() {
    let cx = allowlisted();
    for version in ["1.20.20", "1.20.30", "1.20.40", "1.20.50"] {
        let first = loads(&with_top_level_category(version), &cx);
        let written = first.to_json().expect("written");
        let second = loads(&written, &cx);
        assert_eq!(
            told_at_category(first.diagnostics()),
            ["core/dropped_field Info Upgrade"],
            "{version}"
        );
        assert!(!written.contains("Nature"), "{version}: {written}");
        assert_eq!(
            told_at_category(second.diagnostics()),
            [] as [&str; 0],
            "{version}"
        );
        assert_eq!(
            second.to_json().expect("written again"),
            written,
            "{version}"
        );
    }
}

/// From 1.20.60 the format tells of a top-level category, and it is kept: the 1.26.50 format
/// refuses the member it does not know, so the newest writer writes the item at 1.26.0 where
/// that reads back as the item, else refuses it at the member; the as-written writer keeps it.
#[test]
fn a_top_level_category_is_kept_where_its_format_tells_of_it() {
    let cx = allowlisted();
    for version in [
        "1.20.60", "1.20.80", "1.21.10", "1.21.30", "1.21.40", "1.21.50", "1.21.60", "1.21.80",
        "1.21.90", "1.21.110", "1.26.0",
    ] {
        let text = with_top_level_category(version);
        let first = loads(&text, &cx);
        assert_eq!(
            told_at_category(first.diagnostics()),
            [
                "core/unrecognized_field Warning Parse",
                "core/invalid_value Info Validate"
            ],
            "{version}"
        );
        let written = first.to_json();
        assert!(
            refused_at(&written, "minecraft:item/description/category")
                || written_at_1_26_0(&written).contains("Nature"),
            "{version}: {written:?}"
        );
        assert!(written_as_read(&text, &cx).contains("Nature"), "{version}");
    }
}

/// A 1.26.30 file is a modern slice: the unknown top-level category is an error that rejects
/// the item.
#[test]
fn a_top_level_category_of_1_26_30_refuses_the_item() {
    assert_eq!(
        told_at_category(&rejects(
            &with_top_level_category("1.26.30"),
            &allowlisted()
        )),
        ["core/unrecognized_field Error Parse"]
    );
}
