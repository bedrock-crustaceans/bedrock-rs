//! What a step or the legacy reader of an item replaces or drops is told at the member the
//! file has, or kept: a `use_modifiers` or `minecraft:tags` no slice of the file's version
//! binds, the members of a component a step takes apart, a `tag:` key beside
//! `minecraft:tags`, the legacy `creative_category`, and the side-car a file writes itself.

use bedrock_addon_core::diagnostic::Kind;
use bedrock_addon_core::load::LoadContext;

use super::super::common::*;

/// "No vanilla slice binds `use_modifiers` before 1.20.50 … A `minecraft:use_modifiers` that
/// the author wrote below 1.20.50 reaches only `legacy`." The game's legacy data holds it and
/// so does the item (`legacy.shared`); the written item does not: noted.
#[test]
fn a_use_modifiers_no_slice_of_its_version_binds_is_told_as_not_written() {
    let (found, written) = told(
        "1.20.40",
        r#""minecraft:use_duration": 3, "minecraft:use_modifiers": {"use_duration": 9, "movement_modifier": 0.5}"#,
        &third_party(),
    );
    assert_told(
        &found,
        "core/dropped_field Info at components/minecraft:use_modifiers",
    );
    assert!(written.contains(r#""use_duration": 3.0"#), "{written}");
    assert!(!written.contains("movement_modifier"), "{written}");
    // Alone too: the item has no such component.
    let (found, written) = told(
        "1.20.40",
        r#""minecraft:use_modifiers": {"use_duration": 9, "movement_modifier": 0.5}"#,
        &third_party(),
    );
    assert_told(
        &found,
        "core/dropped_field Info at components/minecraft:use_modifiers",
    );
    assert!(!written.contains("use_modifiers"), "{written}");
}

/// From 1.20.50 the component is bound, and the legacy duration is written over its own ("its
/// `use_duration` is overwritten"): noted at the member that goes. The same duration in both
/// replaces nothing and tells nothing.
#[test]
fn a_use_duration_of_use_modifiers_the_legacy_one_writes_over_is_noted() {
    let (found, written) = told(
        "1.21.0",
        r#""minecraft:use_duration": 2.0, "minecraft:use_modifiers": {"use_duration": 0.5, "movement_modifier": 0.5}"#,
        &third_party(),
    );
    assert_told(
        &found,
        "core/dropped_field Info at components/minecraft:use_modifiers/use_duration",
    );
    assert!(
        written.contains(r#""use_duration": 2.0, "movement_modifier": 0.5"#),
        "{written}"
    );
    let (found, _) = told(
        "1.21.0",
        r#""minecraft:use_duration": 0.5, "minecraft:use_modifiers": {"use_duration": 0.5}"#,
        &third_party(),
    );
    assert!(
        !found.iter().any(|f| f.starts_with("core/dropped_field")),
        "{found:#?}"
    );
}

#[test]
fn a_member_of_use_duration_nothing_reads_is_told_and_kept_where_the_step_rebuilds_it() {
    // 1.20.40: the typed legacy component is rebuilt as `use_modifiers`, its unknown member
    // with it. 1.21.0: the legacy read alone takes the duration; the member is told.
    for (version, value, kept) in [
        ("1.20.40", r#"{"a": 1}"#, true),
        ("1.21.0", r#"{"value": 3, "a": 1}"#, false),
    ] {
        let (found, written) = told(
            version,
            &format!(r#""minecraft:use_duration": {value}"#),
            &third_party(),
        );
        assert_eq!(written.contains(r#""a": 1"#), kept, "{version}: {written}");
        // Told where it is not kept (below the strict versions an unknown member that is
        // kept says nothing, as everywhere in the family).
        assert_eq!(
            found
                .iter()
                .any(|f| f == "core/unrecognized_field Info at components/minecraft:use_duration/a"),
            !kept,
            "{version}: {found:#?}"
        );
    }
}

#[test]
fn a_tags_component_no_slice_of_its_version_binds_is_noted_beside_a_tag_key() {
    // `tags` is released at 1.20.50; below it the `tag:` keys are the
    // tags.
    for components in [
        r#""tag:a": {}, "minecraft:tags": {"tags": ["b"]}"#,
        r#""minecraft:tags": {"tags": ["b"]}, "tag:a": {}"#,
    ] {
        let (found, written) = told("1.20.40", components, &third_party());
        assert_told(
            &found,
            "core/dropped_field Info at components/minecraft:tags",
        );
        assert!(
            written.contains(r#""minecraft:tags": { "tags": [ "a" ] }"#),
            "{components}: {written}"
        );
    }
}

#[test]
fn a_legacy_creative_category_the_written_item_has_no_place_for_is_told() {
    let (found, written) = told(
        "1.16.100",
        r#""minecraft:creative_category": {"parent": "itemGroup.name.sword"}, "minecraft:icon": {"texture": "a"}"#,
        &allowlisted(),
    );
    // The game reads the component of a legacy item; the newest format has no member for it
    // and the folder gives no conversion: a value this library loses, noted as an information.
    assert_told(
        &found,
        "core/dropped_field Info at components/minecraft:creative_category",
    );
    assert!(!written.contains("itemGroup"), "{written}");
}

#[test]
fn the_unknown_members_of_a_component_a_step_removes_are_told() {
    let (found, written) = told(
        "1.20.30",
        r#""minecraft:on_use": {"zz_a": 1}, "minecraft:weapon": {"zz_b": 1, "on_hurt_entity": {"event": "e"}}, "minecraft:on_use_on": {"zz_c": 2}, "minecraft:icon": {"texture": "a"}"#,
        &allowlisted(),
    );
    assert_told(
        &found,
        "core/unrecognized_field Warning at components/minecraft:on_use/zz_a",
    );
    assert_told(
        &found,
        "core/unrecognized_field Warning at components/minecraft:weapon/zz_b",
    );
    assert_told(
        &found,
        "core/unrecognized_field Warning at components/minecraft:on_use_on/zz_c",
    );
    for gone in ["zz_a", "zz_b", "zz_c"] {
        assert!(!written.contains(gone), "{gone}: {written}");
    }
    // A chargeable is taken apart by the 1.20.40 step.
    let (found, _) = told(
        "1.20.40",
        r#""minecraft:chargeable": {"movement_modifier": 0.25, "d": 4}, "minecraft:icon": {"texture": "a"}"#,
        &allowlisted(),
    );
    assert_told(
        &found,
        "core/unrecognized_field Warning at components/minecraft:chargeable/d",
    );
}

#[test]
fn the_trigger_of_a_weapon_the_1_20_30_step_moves_is_told_as_deprecated() {
    let (found, _) = told(
        "1.20.30",
        r#""minecraft:on_use": {"zz_a": 1}, "minecraft:weapon": {"zz_b": 1, "on_hurt_entity": {"event": "e"}}, "minecraft:on_use_on": {"zz_c": 2}, "minecraft:icon": {"texture": "a"}"#,
        &allowlisted(),
    );
    assert_told(
        &found,
        "core/deprecated_member Info at components/minecraft:weapon/on_hurt_entity",
    );
}

#[test]
fn a_finding_of_the_modifiers_a_step_made_names_the_member_of_the_file() {
    // The typed read of what the 1.20.40 step made of `use_duration`.
    let (found, _) = told(
        "1.20.40",
        r#""minecraft:use_duration": 4294967296, "minecraft:icon": {"texture": "stick"}"#,
        &third_party(),
    );
    assert!(
        !found.iter().any(|f| f.contains("use_modifiers")),
        "{found:#?}"
    );
    assert_told(
        &found,
        "core/invalid_value Info at components/minecraft:use_duration",
    );
}

#[test]
fn a_legacy_use_duration_that_is_no_number_is_told_from_1_20_50() {
    for (value, at) in [
        (r#""x""#, "components/minecraft:use_duration"),
        ("true", "components/minecraft:use_duration"),
        (
            r#"{"value": [7]}"#,
            "components/minecraft:use_duration/value",
        ),
    ] {
        let (found, written) = told(
            "1.21.0",
            &format!(r#""minecraft:use_duration": {value}"#),
            &third_party(),
        );
        assert_told(&found, &format!("core/invalid_type Info at {at}"));
        assert!(!written.contains("use_modifiers"), "{value}: {written}");
    }
}

/// `null` is absent in the legacy chain: nothing is told, nothing made.
#[test]
fn a_null_legacy_use_duration_is_absent() {
    let (found, written) = told(
        "1.21.0",
        r#""minecraft:use_duration": null"#,
        &third_party(),
    );
    assert!(
        !found.iter().any(|f| f.contains("use_duration")),
        "{found:#?}"
    );
    assert!(!written.contains("use_modifiers"), "{written}");
}

#[test]
fn an_icon_textures_beside_the_legacy_texture_is_noted() {
    let (found, written) = told(
        "1.20.50",
        r#""minecraft:icon": {"texture": "demo_sword", "textures": {"default": "other"}}"#,
        &third_party(),
    );
    assert_told(
        &found,
        "core/dropped_field Info at components/minecraft:icon/textures",
    );
    assert!(written.contains(r#""default": "demo_sword""#), "{written}");
    assert!(!written.contains("other"), "{written}");
}

#[test]
fn a_wearable_protection_the_armor_s_is_written_over_is_noted() {
    let (found, written) = told(
        "1.20.0",
        r#""minecraft:armor": {"protection": 5}, "minecraft:wearable": {"slot": "slot.armor.head", "protection": 2}"#,
        &allowlisted(),
    );
    assert_told(
        &found,
        "core/dropped_field Info at components/minecraft:wearable/protection",
    );
    assert!(written.contains(r#""protection": 5"#), "{written}");
    // The same points: nothing is replaced.
    let (found, _) = told(
        "1.20.0",
        r#""minecraft:armor": {"protection": 5}, "minecraft:wearable": {"slot": "slot.armor.head", "protection": 5}"#,
        &allowlisted(),
    );
    assert!(
        !found
            .iter()
            .any(|f| f.starts_with("core/dropped_field Info")),
        "{found:#?}"
    );
}

/// The item of `text`, written, read again and written again: the second text.
#[track_caller]
fn rewritten(written: &str, cx: &LoadContext) -> String {
    let again = loads(written, cx);
    again
        .to_json()
        .expect("the written item writes again")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The 1.20.40 item of a negative legacy `use_duration` beside a chargeable, as [`told`].
fn negative_use_duration_beside_a_chargeable() -> (Vec<String>, String) {
    told(
        "1.20.40",
        r#""minecraft:use_duration": -5, "minecraft:chargeable": {"movement_modifier": 0.5}"#,
        &allowlisted(),
    )
}

/// The negative duration is told where the file has it, not at `use_modifiers/use_duration`,
/// a member the file does not have, about the step's own default; nothing is told of the
/// modifiers the step made. The bound is the newest format's; no constraint of the 1.20.40
/// slice's `use_duration` was read: an information of ours.
#[test]
fn a_negative_legacy_use_duration_is_told_at_the_member_of_the_file() {
    let (found, _) = negative_use_duration_beside_a_chargeable();
    assert!(
        found
            .iter()
            .any(|f| f.starts_with("core/invalid_value Info at components/minecraft:use_duration")),
        "{found:#?}"
    );
    assert!(
        !found.iter().any(|f| f.contains("minecraft:use_modifiers")),
        "{found:#?}"
    );
}

#[test]
fn a_negative_legacy_use_duration_is_not_carried_and_the_text_reads_back_as_written() {
    let (_, written) = negative_use_duration_beside_a_chargeable();
    assert!(written.contains(r#""use_duration": 0.0"#), "{written}");
    assert!(written.contains(r#""movement_modifier": 0.5"#), "{written}");
    assert_eq!(rewritten(&written, &allowlisted()), written);
}

/// From 1.20.50 the legacy read alone takes `minecraft:use_duration`. `min(0)` is the newest
/// format's (`use_duration: f32`, `min(0)`): a negative duration has no text there, so it is
/// told and not carried.
#[test]
fn a_negative_legacy_use_duration_of_the_legacy_read_alone_is_told_and_gives_no_modifiers() {
    for components in [
        r#""minecraft:use_duration": -5, "minecraft:max_stack_size": 3"#,
        r#""minecraft:use_duration": {"value": -5}, "minecraft:max_stack_size": 3"#,
    ] {
        let (found, written) = told("1.21.0", components, &third_party());
        assert!(
            found
                .iter()
                .any(|f| f
                    .starts_with("core/invalid_value Info at components/minecraft:use_duration")),
            "{found:#?}"
        );
        assert!(!written.contains("use_modifiers"), "{written}");
        assert_eq!(rewritten(&written, &third_party()), written);
    }
}

/// Beside a negative legacy duration the file's own modifiers keep their duration.
#[test]
fn use_modifiers_beside_a_negative_legacy_use_duration_keep_their_duration() {
    let (found, written) = told(
        "1.21.0",
        r#""minecraft:use_duration": -5, "minecraft:use_modifiers": {"use_duration": 2.0}"#,
        &third_party(),
    );
    assert!(
        !found.iter().any(|f| f.starts_with("core/dropped_field")),
        "{found:#?}"
    );
    assert!(written.contains(r#""use_duration": 2.0"#), "{written}");
}

/// The findings and the written text of a whole item payload (the members of
/// `minecraft:item` after the description) at `version`.
#[track_caller]
fn told_of_payload(version: &str, rest: &str, cx: &LoadContext) -> (Vec<String>, String) {
    let text = |rest: &str| {
        format!(
            r#"{{"format_version": "{version}", "minecraft:item": {{"description": {{"identifier": "demo:x"}}, {rest}}}}}"#
        )
    };
    // A side-car of 1.20.30 or later is a deprecated name the game refuses: the findings are
    // the rejected ones and there is no text.
    let mut document = match load(&text(rest), cx) {
        Ok(document) => document,
        Err(rejected) => {
            return (
                rejected.diagnostics.iter().map(told_line).collect(),
                String::new(),
            );
        }
    };
    if refused_at_components(&document.to_json()) {
        let rest = rest.replacen(
            r#""components": {"#,
            r#""components": {"minecraft:max_stack_size": 16, "#,
            1,
        );
        document = loads(&text(&rest), cx);
    }
    let found = document.diagnostics().iter().map(told_line).collect();
    let written = written_or_refused(&document);
    (
        found,
        written.split_whitespace().collect::<Vec<_>>().join(" "),
    )
}

/// Below 1.20.30 no struct binds `__deprecated_components`: the game does not read it, and the
/// written item has one member of that name, the steps'. Noted and not held.
#[test]
fn a_side_car_below_1_20_30_is_noted_and_the_step_s_own_written() {
    let (found, written) = told_of_payload(
        "1.20.20",
        r#""components": {"minecraft:food": {"nutrition": 4, "on_consume": {"event": "e"}}}, "__deprecated_components": {"on_consume_trigger": {"on_consume_trigger": {"event": "x:own"}}}"#,
        &allowlisted(),
    );
    assert_told(&found, "core/dropped_field Info at __deprecated_components");
    assert!(written.contains(r#""event": "e""#), "{written}");
    assert!(!written.contains("x:own"), "{written}");
}

/// From 1.20.30 the side-car is a deprecated name of the root, which the game refuses, so no
/// step runs and nothing is written: with another trigger than the step's and with the same.
#[test]
fn a_side_car_from_1_20_30_on_refuses_the_item() {
    for payload in [
        r#""components": {"minecraft:on_use": {"on_use": {"event": "e"}}}, "__deprecated_components": {"on_use": {"on_use_trigger": {"event": "x:own"}, "zz": 3}}"#,
        r#""components": {"minecraft:on_use": {"on_use": {"event": "e"}}}, "__deprecated_components": {"on_use": {"on_use_trigger": {"event": "e"}}}"#,
    ] {
        let (found, written) = told_of_payload("1.20.30", payload, &allowlisted());
        assert_told(
            &found,
            "item/deprecated_components_deprecated Error at __deprecated_components",
        );
        assert!(written.is_empty(), "{payload}: {written}");
    }
}

/// A member beside a slot's trigger in the side-car is told at the member.
#[test]
fn a_member_beside_a_side_car_trigger_is_told_as_not_kept() {
    let (found, _) = told_of_payload(
        "1.20.30",
        r#""components": {"minecraft:on_use": {"on_use": {"event": "e"}}}, "__deprecated_components": {"on_use": {"on_use_trigger": {"event": "x:own"}, "zz": 3}}"#,
        &allowlisted(),
    );
    assert_told(
        &found,
        "core/member_not_kept Info at __deprecated_components/on_use/zz",
    );
}

#[test]
fn the_members_of_an_armor_the_1_20_20_step_removes_and_does_not_read_are_told() {
    let (found, _) = told(
        "1.20.0",
        r#""minecraft:armor": {"protection": 3, "zz": 3}, "minecraft:wearable": {"slot": "slot.armor.head"}"#,
        &allowlisted(),
    );
    assert_told(
        &found,
        "core/unrecognized_field Warning at components/minecraft:armor/zz",
    );
}

#[test]
fn a_deprecated_on_dig_of_a_legacy_digger_the_1_20_50_step_writes_over_is_told() {
    // `__deprecated_on_dig` is the member the 1.20.50 step moves `on_dig` to; below it no
    // struct reads the name, and the step's own takes its place.
    let (found, written) = told(
        "1.20.40",
        r#""minecraft:digger": {"use_efficiency": true, "on_dig": {"event": "x:dug"}, "__deprecated_on_dig": {"event": "x:own"}, "destroy_speeds": [{"block": "minecraft:dirt", "speed": 6, "on_dig": {"event": "x:dirt"}, "__deprecated_on_dig": {"event": "x:own"}}]}"#,
        &allowlisted(),
    );
    assert_told(
        &found,
        "core/dropped_field Info at components/minecraft:digger/__deprecated_on_dig",
    );
    assert_told(
        &found,
        "core/dropped_field Info at components/minecraft:digger/destroy_speeds/0/__deprecated_on_dig",
    );
    assert!(!written.contains("x:own"), "{written}");
    assert!(
        written.contains("x:dug") && written.contains("x:dirt"),
        "{written}"
    );
}

#[test]
fn a_storage_weight_component_of_the_file_the_1_21_60_split_writes_over_is_noted() {
    // No slice binds `storage_weight_limit` or `storage_weight_modifier` at 1.21.50: one the
    // file has is no component to the game, and the split's own takes its place.
    let (found, written) = told(
        "1.21.50",
        r#""minecraft:max_stack_size": 1, "minecraft:storage_item": {"max_slots": 2, "max_weight_limit": 32}, "minecraft:storage_weight_limit": {"max_weight_limit": 33}"#,
        &third_party(),
    );
    assert_told(
        &found,
        "core/dropped_field Info at components/minecraft:storage_weight_limit",
    );
    assert!(written.contains(r#""max_weight_limit": 32"#), "{written}");
    assert!(!written.contains("33"), "{written}");
}

/// `movement_modifier: 7` of a legacy `chargeable` was carried into `use_modifiers`, whose
/// reader takes 0 to 1 and drops the component for anything else: the written text did not
/// reload to itself. (With a component beside the two, the item keeps it; an item left
/// without any has no text.)
#[test]
fn a_movement_modifier_out_of_the_modifiers_range_is_told_and_not_carried() {
    let (found, written) = told(
        "1.20.40",
        r#""minecraft:use_duration": -5, "minecraft:chargeable": {"movement_modifier": 7}, "minecraft:max_stack_size": 3"#,
        &allowlisted(),
    );
    assert_told(
        &found,
        // ours, an information
        "core/invalid_value Info at components/minecraft:chargeable/movement_modifier",
    );
    assert!(!written.contains("movement_modifier"), "{written}");
    assert_eq!(rewritten(&written, &allowlisted()), written);
}

#[test]
fn a_movement_modifier_in_the_modifiers_range_is_carried() {
    let components = r#""minecraft:chargeable": {"movement_modifier": 1}"#;
    let (found, written) = told("1.20.40", components, &allowlisted());
    let document = told_document("1.20.40", components, &allowlisted());
    assert!(
        document
            .diagnostics()
            .iter()
            .all(|f| f.code.kind() != Kind::InvalidValue),
        "{found:#?}"
    );
    assert!(written.contains(r#""movement_modifier": 1.0"#), "{written}");
    assert_eq!(rewritten(&written, &allowlisted()), written);
}
