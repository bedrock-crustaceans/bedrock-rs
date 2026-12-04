//! The bindings of the components' members: required members, ranges, sizes and the checks of
//! ours whose binding was not read.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::ComponentRef;
use bedrock_addon_family_item::component::{BlockPlacer, Damage};

use crate::item::common::*;

#[test]
fn a_damage_below_zero_refuses_the_item_and_one_up_to_32767_loads() {
    let at_110 = loads(
        &item("1.21.110", "demo:x", r#""minecraft:damage": 300"#),
        &third_party(),
    );
    assert_eq!(at_110.components.get::<Damage>().unwrap().value, 300);
    // `min(0)` is bound in the 1.26.0 and 1.20.50 slices: cereal's 0x40, the item
    // refused.
    let d = rejects(
        &item("1.21.110", "demo:x", r#""minecraft:damage": -1"#),
        &third_party(),
    );
    assert!(
        error_at(
            &d,
            "core/invalid_value",
            "minecraft:item/components/minecraft:damage/value"
        ),
        "{d:#?}"
    );
    let top = loads(
        &item("1.26.0", "demo:x", r#""minecraft:damage": 32767"#),
        &third_party(),
    );
    assert_eq!(top.components.get::<Damage>().unwrap().value, 32767);
}

/// Refuses a 1.26.0 item of `components` with an error of `code`.
#[track_caller]
fn refused_with(components: &str, code: &str) {
    let d = rejects(&item("1.26.0", "demo:x", components), &third_party());
    assert!(
        d.iter()
            .any(|f| f.code.id() == code && f.severity == Severity::Error),
        "{components}: {d:#?}"
    );
}

/// A required member missing (0x80) in the legacy chain's cereal slices: the parse fails and
/// the item is refused with " Error Parsing Item", as the strict slices do.
#[test]
fn a_missing_required_member_refuses_the_item() {
    for missing in [
        r#""minecraft:cooldown": {"duration": 1.0}"#,
        r#""minecraft:cooldown": {"category": "x"}"#,
        r#""minecraft:digger": {"destroy_speeds": [{"block": "minecraft:dirt"}]}"#,
        r#""minecraft:digger": {"destroy_speeds": [{"speed": 2}]}"#,
        r#""minecraft:wearable": {}"#,
        r#""minecraft:block_placer": {}"#,
        r#""minecraft:compostable": {}"#,
        r#""minecraft:damage_absorption": {}"#,
        r#""minecraft:durability": {}"#,
        r#""minecraft:durability_sensor": {}"#,
        r#""minecraft:enchantable": {"slot": "sword"}"#,
        r#""minecraft:enchantable": {"value": 1}"#,
        r#""minecraft:projectile": {}"#,
        r#""minecraft:repairable": {"repair_items": [{"repair_amount": 1}]}"#,
        r#""minecraft:shooter": {"ammunition": [{"use_offhand": true}]}"#,
    ] {
        refused_with(missing, "core/missing_required_field");
    }
}

/// Numeric constraints (`max_stack_size` `range`, fuel `min`, `use_modifiers` `range` in the
/// 1.20.50 slice): 0x40, refused.
#[test]
fn a_number_out_of_its_range_refuses_the_item() {
    for invalid in [
        r#""minecraft:max_stack_size": 65"#,
        r#""minecraft:fuel": 0.01"#,
        r#""minecraft:use_modifiers": {"use_duration": 1.0, "movement_modifier": 1.5}"#,
    ] {
        refused_with(invalid, "core/invalid_value");
    }
}

/// Loads a 1.26.0 item of `components`, whose one component a check of ours drops with an
/// information.
#[track_caller]
fn dropped_with_a_note(components: &str) {
    let document = loads(&item("1.26.0", "demo:x", components), &third_party());
    assert_eq!(
        document
            .components
            .iter()
            .filter(|e| matches!(e, ComponentRef::Typed { .. }))
            .count(),
        0,
        "{components}"
    );
    assert!(
        with_code(document.diagnostics(), "core/invalid_value")
            .iter()
            .any(|f| f.severity == Severity::Info),
        "{components}: {:#?}",
        document.diagnostics()
    );
    // The crate's summary that the component goes whole: no game line.
    assert!(
        with_code(document.diagnostics(), "core/dropped_component")
            .iter()
            .all(|f| f.severity == Severity::Info),
        "{components}: {:#?}",
        document.diagnostics()
    );
}

/// The `use_on` list of a block placer: 257 entries, and an entry written twice.
fn long_and_doubled_use_on() -> [String; 2] {
    let many: Vec<String> = (0..257).map(|i| format!(r#""demo:b{i}""#)).collect();
    [
        format!(
            r#""minecraft:block_placer": {{"block": "minecraft:stone", "use_on": [{}]}}"#,
            many.join(", ")
        ),
        r#""minecraft:block_placer": {"block": "minecraft:stone", "use_on": ["minecraft:dirt", "minecraft:dirt"]}"#.to_owned(),
    ]
}

/// Checks of ours whose binding was not read: the component is dropped with an information.
#[test]
fn a_check_of_ours_drops_the_component_with_an_information() {
    for case in [
        r#""minecraft:compostable": {"composting_chance": 0}"#,
        r#""minecraft:damage_absorption": {"absorbable_causes": []}"#,
        r#""minecraft:durability_sensor": {"durability_thresholds": []}"#,
    ] {
        dropped_with_a_note(case);
    }
    for case in long_and_doubled_use_on() {
        dropped_with_a_note(&case);
    }
}

/// Before 1.26.0 a long or doubled `use_on` is read.
#[test]
fn a_long_or_doubled_use_on_is_read_before_1_26_0() {
    for case in long_and_doubled_use_on() {
        let older = loads(&item("1.21.110", "demo:x", &case), &third_party());
        assert!(older.components.contains::<BlockPlacer>());
    }
}

#[test]
fn shared_values_report_their_own_findings() {
    let json = item(
        "1.26.30",
        "demo:x",
        r#""minecraft:shooter": {"ammunition": [{"item": 5}]}, "minecraft:use_modifiers": {"use_duration": 1.0}, "minecraft:durability": {"max_durability": 5, "damage_chance": {"min": 50, "max": 10}}"#,
    );
    let document = loads(&json, &third_party());
    let d = document.diagnostics();
    let shape = d
        .iter()
        .find(|f| f.code.id() == "shapes/item_descriptor_shape")
        .unwrap_or_else(|| panic!("{d:#?}"));
    assert_eq!(
        shape.location.json_path.to_string(),
        "minecraft:item/components/minecraft:shooter/ammunition/0/item"
    );
    // a swapped range is an info
    assert!(d.iter().any(|f| f.code.id() == "core/invalid_value"
        && f.severity == Severity::Info
        && f.location.json_path.to_string().ends_with("damage_chance")));
}

#[test]
fn an_unknown_enchant_slot_refuses_the_item() {
    use bedrock_addon_family_item::component::Enchantable;
    // The slot is bound with a string regex constraint (1.20.50 enchantable
    // component), whose failure is cereal's 0x40 ("expected string to match the … regex"): an
    // error under both masks, and the item is refused. The game's own `none` text is reached
    // only by a
    // name the regex accepts and `enchantSlotFromString` does not know.
    for version in ["1.26.30", "1.21.0"] {
        let json = item(
            version,
            "demo:x",
            r#""minecraft:enchantable": {"value": 10, "slot": "elbow"}"#,
        );
        let d = rejects(&json, &third_party());
        assert!(
            error_at(
                &d,
                "item/enchant_slot",
                "minecraft:item/components/minecraft:enchantable/slot"
            ),
            "{version}: {d:#?}"
        );
    }
    let sword = item(
        "1.26.30",
        "demo:x",
        r#""minecraft:enchantable": {"value": 10, "slot": "sword"}"#,
    );
    assert_eq!(
        loads(&sword, &third_party())
            .components
            .get::<Enchantable>()
            .unwrap()
            .slot,
        "sword"
    );
}
