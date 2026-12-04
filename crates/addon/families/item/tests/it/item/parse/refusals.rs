//! The input that refuses an item: a component whose typed read fails, a member out of its
//! range, a member the slice does not bind, a hand-written side-car, and the item the gates
//! refuse.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Content;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_item::Item;

use super::super::common::*;

#[test]
fn the_old_shapes_at_1_18_0_refuse_the_item() {
    // At 1.18 the slice binds the new shapes: a string `saturation_modifier` is a float of
    // another type (0x8), a durability without `max_durability` misses a required member
    // (0x80), `max_damage` is an unknown member (0x4, level 2). The read fails
    // and `makeError` refuses the item. The pre-1.18 name
    // list of `repair_items` is read by `alsoReadAs<mItems>` as the entries'
    // `items`: ours, an information, the value dropped as before (open: keep it).
    let json = item(
        "1.18.0",
        "minecraft:x",
        r#""minecraft:food": {"nutrition": 4, "saturation_modifier": "good"}, "minecraft:durability": {"max_damage": 250}, "minecraft:repairable": {"repair_items": ["minecraft:stick"]}"#,
    );
    let d = rejects(&json, &allowlisted());
    let told: Vec<(String, Severity)> = d
        .iter()
        .filter(|f| {
            f.code.id() == "core/invalid_value" || f.code.id() == "core/missing_required_field"
        })
        .map(|f| (f.location.json_path.to_string(), f.severity))
        .collect();
    assert_eq!(
        told,
        [
            (
                "minecraft:item/components/minecraft:food/saturation_modifier".to_owned(),
                Severity::Error
            ),
            (
                "minecraft:item/components/minecraft:durability/max_damage".to_owned(),
                Severity::Warning
            ),
            (
                "minecraft:item/components/minecraft:durability/max_durability".to_owned(),
                Severity::Error
            ),
            (
                "minecraft:item/components/minecraft:repairable/repair_items".to_owned(),
                Severity::Info
            ),
        ],
        "{d:#?}"
    );
}

#[test]
fn a_component_with_one_member_of_another_type_refuses_the_item_in_the_legacy_chain_too() {
    // The legacy
    // chain's cereal slices (`ComponentItemDataLoader::load` → `_parseCereal`,
    // mask 0xfbf8) fail a member of another type (0x8) like the strict one; `load` then
    // takes `makeError` and `_loadItemDocument` logs
    // " Error Parsing Item" (`_contentLog(1, 3, 16)`): the item is refused.
    let d = rejects(
        &item(
            "1.20.0",
            "demo:x",
            r#""minecraft:durability": {"max_durability": 9, "damage_chance": {"min": "a"}}, "minecraft:max_stack_size": 3"#,
        ),
        &third_party(),
    );
    assert!(
        d.iter().any(|f| f.code.id() == "core/invalid_type"
            && f.severity == bedrock_addon_core::diagnostic::Severity::Error
            && f.location.json_path.to_string()
                == "minecraft:item/components/minecraft:durability/damage_chance"),
        "{d:#?}"
    );
    assert!(
        !d.iter().any(|f| f.code.kind()
            == bedrock_addon_core::diagnostic::Kind::UnknownMember(
                bedrock_addon_core::diagnostic::Disposition::Dropped
            )),
        "{d:#?}"
    );
}

/// The component's own checks (a chance above 100, a weight limit out of range) were a drop
/// with a warning. The bindings' `BasicNumericConstraint`s are cereal's 0x40, an error under
/// both masks, after which the item is refused with " Error Parsing Item": a rejecting error at
/// the member, in the legacy chain as in the strict slices.
#[test]
fn a_member_out_of_its_range_refuses_the_item_at_every_version() {
    for (version, components, member, component) in [
        (
            "1.26.30",
            r#""minecraft:durability": {"max_durability": 10, "damage_chance": 123457}, "minecraft:max_stack_size": 3"#,
            "components/minecraft:durability/damage_chance",
            "components/minecraft:durability",
        ),
        (
            "1.20.50",
            r#""minecraft:use_modifiers": {"use_duration": 1.6, "movement_modifier": 7}, "minecraft:max_stack_size": 3"#,
            "components/minecraft:use_modifiers/movement_modifier",
            "components/minecraft:use_modifiers",
        ),
    ] {
        let d = rejects(&item(version, "demo:x", components), &third_party());
        assert!(
            d.iter().any(|f| f.code.id() == "core/invalid_value"
                && f.severity == Severity::Error
                && f.location.json_path.to_string() == format!("minecraft:item/{member}")),
            "{version}: {d:#?}"
        );
        assert!(
            !d.iter().any(|f| f.code.id() == "core/dropped_component"
                && f.location.json_path.to_string() == format!("minecraft:item/{component}")),
            "{version}: {d:#?}"
        );
    }
}

/// The 1.21.30 `storage_item`'s bounds are not enforced by the game: a check of ours, the
/// component dropped with an information.
#[test]
fn a_storage_item_out_of_its_bounds_is_dropped_with_an_information() {
    let (found, written) = told(
        "1.21.50",
        r#""minecraft:storage_item": {"max_slots": 2, "max_weight_limit": 123457}, "minecraft:max_stack_size": 3"#,
        &third_party(),
    );
    assert_told(
        &found,
        "core/invalid_value Info at components/minecraft:storage_item/max_weight_limit",
    );
    assert!(!written.contains("storage_item"), "{written}");
}

/// A member of a range given as an object that the range does not read has no place in what
/// is held. Cereal's 0x4 (`IntRange::bindType` binds `min` and `max` alone) is an error that
/// refuses the item in a strict slice.
#[test]
fn a_member_a_strict_typed_read_does_not_hold_refuses_the_item() {
    let d = rejects(
        &item(
            "1.26.30",
            "demo:x",
            r#""minecraft:durability": {"max_durability": 10, "damage_chance": {"min": 10, "max": 50, "zz": 3}}"#,
        ),
        &allowlisted(),
    );
    assert!(
        d.iter().any(|f| f.code.id() == "core/member_not_kept"
            && f.severity == Severity::Error
            && f.location.json_path.to_string()
                == "minecraft:item/components/minecraft:durability/damage_chance/zz"),
        "{d:#?}"
    );
}

/// A member of a range the range does not read, a member of a custom component entry beside
/// `name` and `data`: neither has a place in what is held, so each is told where the file has
/// it (a component's own unknown member is kept, and says so). Cereal's 0x4 is a level-2 line
/// under the legacy chain's 0xfbf8: a warning, and the member is not written.
#[test]
fn a_member_a_legacy_typed_read_does_not_hold_is_told_where_the_file_has_it() {
    for (version, components, at) in [
        (
            "1.16.100",
            r#""minecraft:durability": {"max_durability": 10, "damage_chance": {"min": 10, "max": 50, "zz": 3}}"#,
            "components/minecraft:durability/damage_chance/zz",
        ),
        (
            "1.21.60",
            r#""minecraft:custom_components": [{"name": "demo:shake", "data": {"a": 1}, "zz": 3}]"#,
            "components/minecraft:custom_components/0/zz",
        ),
    ] {
        let (found, written) = told(version, components, &allowlisted());
        assert_told(&found, &format!("core/member_not_kept Warning at {at}"));
        assert!(!written.contains("zz"), "{version}: {written}");
    }
}

/// In a cereal item (1.26.30 and later, the
/// `MinecraftDocumentInput` slices) a component whose typed read fails (`0x8`) or whose required
/// member is missing (`0x80`) rejects the item with an error at the member, under both masks;
/// below 1.26.30 (1.21.0: the `JsonCpp` `ComponentItemData_*` chain) the read fails the same way
/// and the item is refused as well.
#[test]
fn a_failed_component_read_rejects_the_item_in_a_cereal_and_in_a_legacy_one() {
    let cases = [
        (
            r#""minecraft:durability": {"max_durability": 9, "damage_chance": {"min": "a"}}, "minecraft:max_stack_size": 3"#,
            "core/invalid_type",
            "minecraft:item/components/minecraft:durability/damage_chance",
        ),
        (
            r#""minecraft:cooldown": {"duration": 1.0}, "minecraft:max_stack_size": 3"#,
            "core/missing_required_field",
            "minecraft:item/components/minecraft:cooldown/category",
        ),
    ];
    let name =
        |d: &bedrock_addon_core::diagnostic::Diagnostic| -> String { d.code.id().to_owned() };
    for (components, code, at) in cases {
        for version in ["1.21.0", "1.26.30", "1.26.50"] {
            let d = rejects(&item(version, "demo:x", components), &third_party());
            let errors: Vec<(String, String)> = d
                .iter()
                .filter(|f| f.severity == bedrock_addon_core::diagnostic::Severity::Error)
                .map(|f| (name(f), f.location.json_path.to_string()))
                .collect();
            assert_eq!(
                errors,
                [(code.to_owned(), at.to_owned())],
                "{version} {components}"
            );
        }
    }
}

/// A legacy trigger's `condition` of another type than a string or the object form
/// is a cereal read error (`JSONCppSchemaReaderBase::asString` has no other type;
/// "invalid string" at code 0x8, a parse code of the item's mask 0xfbf8), so the item
/// is refused: an error that rejects.
#[test]
fn a_legacy_trigger_condition_of_another_type_refuses_the_item() {
    // (A number or a bool is no string either.)
    for condition in [
        "5",
        "true",
        "null",
        r#"["query.is_sneaking"]"#,
        r#"{"a": 1}"#,
    ] {
        let json = item(
            "1.26.0",
            "demo:x",
            &format!(
                r#""minecraft:digger": {{"destroy_speeds": [{{"block": "minecraft:dirt", "speed": 2, "__deprecated_on_dig": {{"event": "demo:e", "condition": {condition}}}}}]}}"#
            ),
        );
        let at = "minecraft:item/components/minecraft:digger/destroy_speeds/0/__deprecated_on_dig/condition";
        let d = rejects(&json, &third_party());
        assert!(
            wrong_typed(&d).contains(&(at.to_owned(), Severity::Error, false)),
            "{condition}: {d:#?}"
        );
    }
}

/// The same for a `__deprecated_components` a file writes itself: the file's format binds it
/// as a deprecated name, which refuses the item; the newest format binds no such member.
#[test]
fn a_hand_written_side_car_refuses_the_item_as_a_deprecated_name() {
    let cx = allowlisted();
    let text = r#"{"format_version": "1.21.10", "minecraft:item": {"description": {"identifier": "demo:x"}, "components": {"minecraft:max_stack_size": 16}, "__deprecated_components": {"render_offsets": "tools"}}}"#;
    // The `deprecateName` of the root is cereal's 0x200, logged for a JSON
    // object and an error in both masks: the item is refused,
    // whatever the member holds.
    let d = rejects(text, &cx);
    assert!(
        d.iter().any(|f| f.severity == Severity::Error
            && f.code.id() == "item/deprecated_components_deprecated"
            && f.location.json_path.to_string() == "minecraft:item/__deprecated_components"),
        "{d:#?}"
    );
}

/// An unknown member inside a `__deprecated_components.legacy_on_dig_trigger` a file below
/// 1.26.30 writes itself is kept with the digger it is read into and told where it is, as
/// an unknown member of a component is: the written text has it.
#[test]
fn an_unknown_member_of_a_side_car_digger_is_kept_and_told() {
    let cx = allowlisted();
    for version in ["1.20.30", "1.21.10", "1.26.0"] {
        let text = format!(
            r#"{{"format_version": "{version}", "minecraft:item": {{"description": {{"identifier": "demo:x"}}, "components": {{"minecraft:max_stack_size": 16}}, "__deprecated_components": {{"legacy_on_dig_trigger": {{"use_efficiency": true, "destroy_speeds": [{{"block": "minecraft:stone", "speed": 2, "zz_inner": 1}}], "yy_outer": 2}}}}}}}}"#
        );
        // The hand-written side-car is a deprecated name of the 1.20.30–1.26.0 roots: the
        // item is refused; the reading of what is inside is still told.
        let diagnostics = findings(&text, &cx);
        assert!(
            diagnostics.iter().any(|f| f.severity == Severity::Error
                && f.code.id() == "item/deprecated_components_deprecated"),
            "{version}: {diagnostics:#?}"
        );
        let told: Vec<String> = diagnostics
            .iter()
            .filter(|f| f.code.id() == "core/unrecognized_field")
            .map(|f| format!("{:?} at {}", f.severity, f.location.json_path))
            .collect();
        let at = "minecraft:item/__deprecated_components/legacy_on_dig_trigger";
        // (A file below 1.20.60 reads an unknown member without a word, here as anywhere.)
        let expected = if version == "1.20.30" {
            Vec::new()
        } else {
            vec![
                // The side-car's notes are informations of ours.
                format!("Info at {at}/destroy_speeds/0/zz_inner"),
                format!("Info at {at}/yy_outer"),
            ]
        };
        assert_eq!(told, expected, "{version}");
    }
}

/// `LoaderPerfTests-1.json` of 1.26.60 (`ComponentItemDataLoaderPerfTests::json`).
fn loader_perf_item() -> String {
    item_fixture("loader_perf/LoaderPerfTests-1.json")
}

/// The game's test list reads "each document must load", but the test body calls
/// `CerealComponentItemDataLoader::load` and asserts nothing of the result, and the item does
/// not load in the game: its `menu_category.group` "itemGroup.name.axe" has no namespace, and
/// `v1_21_60::ItemMenuCategory` binds `group` with `AllOf{NamespaceConstraint,
/// locIdStringConstraint}`, whose `NamespaceConstraint::validateValue` logs 0x40 "string must
/// be prefixed with a namespace (eg. namespace:value)", an error under either mask. The crate
/// refuses it with the same finding and nothing else.
#[test]
fn the_game_s_perf_test_item_is_refused_for_its_group_as_in_the_game() {
    let d = rejects(&loader_perf_item(), &third_party());
    let found = above_info(&d);
    assert_eq!(found.len(), 1, "{d:#?}");
    assert!(found[0].code.id() == "item/group_namespace", "{d:#?}");
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!(
        found[0].location.json_path.to_string(),
        "minecraft:item/description/menu_category/group"
    );
    assert_eq!(
        found[0].code.to_string(),
        "menu_category -> group: string must be prefixed with a namespace (eg. namespace:value)"
    );
}

/// A document the gates refuse (below the item formats' release, no legacy creator features)
/// after its description kept an unknown member is rejected with the findings of the read:
/// the members go with the rejection, and handing the findings on does not drop them.
#[test]
fn a_document_refused_by_the_gates_after_a_kept_member_is_rejected() {
    let text = r#"{"format_version": "1.16.100", "minecraft:item": {
        "description": {"identifier": "demo:old", "zz_description": 1},
        "components": {"minecraft:max_stack_size": 1}
    }}"#;
    let outcome = Item::parse(
        &PackPath::from_static("items/x.json"),
        text.as_bytes(),
        &bedrock_addon_core::load::LoadContext::detached(),
    );
    let Err(rejected) = outcome else {
        panic!("the gates refuse the item in a detached context");
    };
    assert!(
        rejected
            .diagnostics
            .iter()
            .any(|d| d.code.id() == "core/toggle_use_format_version"),
        "{:?}",
        rejected.diagnostics
    );
}
