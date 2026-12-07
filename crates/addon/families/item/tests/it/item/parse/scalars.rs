//! The values of the components' members by JSON type. The item components hold plain
//! `String`, integer, float and bool members, which the item folder gives a type and says
//! nothing more of. The typed read fails a value of another JSON type and the item is refused
//! at the member; the spelling `1e1` of an integer is no other type.

use bedrock_addon_core::diagnostic::{Kind, Severity};

use crate::item::common::*;

/// The typed read fails a value of another type (`0x8`, an error in both masks): the item is
/// refused whole (it was converted with a warning before).
#[test]
fn a_scalar_of_another_json_type_refuses_the_item_at_the_member() {
    let cx = third_party();
    for (components, told_at) in [
        (
            r#""minecraft:durability": {"max_durability": "5"}"#,
            "minecraft:durability/max_durability",
        ),
        (
            r#""minecraft:display_name": {"value": 5}"#,
            "minecraft:display_name/value",
        ),
        (
            r#""minecraft:icon": {"textures": {"default": 5}}"#,
            "minecraft:icon/textures/default",
        ),
        (
            r#""minecraft:cooldown": {"category": 5, "duration": 1.0}"#,
            "minecraft:cooldown/category",
        ),
        (
            r#""minecraft:compostable": {"composting_chance": "5"}"#,
            "minecraft:compostable/composting_chance",
        ),
    ] {
        let d = rejects(&item("1.21.60", "demo:x", components), &cx);
        let wrong_type: Vec<(String, Severity)> = with_code(&d, "core/invalid_type")
            .iter()
            .map(|d| (d.location.json_path.to_string(), d.severity))
            .collect();
        assert_eq!(
            wrong_type,
            [(
                format!("minecraft:item/components/{told_at}"),
                Severity::Error
            )],
            "{components}"
        );
    }
}

/// The number the token `1e1` spells, in the member's type: nothing is changed or told.
#[test]
fn an_integer_written_with_an_exponent_is_that_integer() {
    let document = loads(
        &item(
            "1.21.60",
            "demo:x",
            r#""minecraft:durability": {"max_durability": 1e1}"#,
        ),
        &third_party(),
    );
    assert!(
        document
            .diagnostics()
            .iter()
            .all(|f| f.code.kind() != Kind::WrongType)
    );
    let text = bedrock_addon_core::document::Content::to_json(&*document).unwrap();
    assert!(text.contains(r#""max_durability": 10"#), "{text}");
}

/// What no conversion exists for is still refused: a fraction into an integer.
#[test]
fn a_fraction_is_refused_for_an_integer_member() {
    let fraction = item(
        "1.21.60",
        "demo:x",
        r#""minecraft:durability": {"max_durability": 1.5}"#,
    );
    let d = rejects(&fraction, &third_party());
    assert!(
        error_at(
            &d,
            "core/invalid_type",
            "minecraft:item/components/minecraft:durability/max_durability"
        ),
        "{d:#?}"
    );
}

/// The legacy chain (1.16.100 … 1.26.0) reads its components through cereal slices with mask
/// 0xfbf8, under which a value of the wrong type (0x8) is an error like the strict slices';
/// the loader then fails and logs " Error Parsing Item". The item is refused, whatever the
/// slice.
#[test]
fn a_component_of_the_wrong_shape_refuses_the_item_in_every_slice() {
    for (version, components, code, at) in [
        // `minecraft:interact_button`: a bool or a string (document.rs and look.rs)
        (
            "1.21.0",
            r#""minecraft:interact_button": 7"#,
            "core/invalid_type",
            "minecraft:interact_button",
        ),
        (
            "1.26.30",
            r#""minecraft:interact_button": 7"#,
            "core/invalid_type",
            "minecraft:interact_button",
        ),
        // a bare scalar of the wrong type (document.rs `value` and component/value.rs)
        (
            "1.21.0",
            r#""minecraft:max_stack_size": "x""#,
            "core/invalid_type",
            "minecraft:max_stack_size",
        ),
        (
            "1.26.30",
            r#""minecraft:max_stack_size": "x""#,
            "core/invalid_type",
            "minecraft:max_stack_size",
        ),
        // the custom component list of 1.20.80–1.21.50, and the entries of 1.21.60–1.26.0
        (
            "1.21.30",
            r#""minecraft:custom_components": 7"#,
            "core/invalid_type",
            "minecraft:custom_components",
        ),
        (
            "1.21.60",
            r#""minecraft:custom_components": 7"#,
            "core/invalid_type",
            "minecraft:custom_components",
        ),
        (
            "1.21.60",
            r#""minecraft:custom_components": [7]"#,
            "core/invalid_type",
            "minecraft:custom_components/0",
        ),
    ] {
        let d = rejects(&item(version, "demo:x", components), &third_party());
        assert!(
            error_at(&d, code, &format!("minecraft:item/components/{at}")),
            "{version} {components}: {d:#?}"
        );
    }
}

/// A 1.18-shaped durability without a maximum: `max_durability` is required by every slice
/// (0x80), refused; the 1.18 fixer gives a pre-1.18 document nothing to rename (the step's own
/// refusal).
#[test]
fn a_durability_without_a_maximum_refuses_the_item_in_every_slice() {
    for version in ["1.16.100", "1.20.0"] {
        let d = rejects(
            &item(
                version,
                "minecraft:x",
                r#""minecraft:durability": {"damage_chance": {"min": 1, "max": 2}}"#,
            ),
            &allowlisted(),
        );
        assert!(
            d.iter()
                .any(|f| f.code.id() == "core/missing_required_field"
                    && f.severity == Severity::Error
                    && f.location
                        .json_path
                        .to_string()
                        .starts_with("minecraft:item/components/minecraft:durability")),
            "{version}: {d:#?}"
        );
    }
}

/// A list element that is no string reads as the name the typed reader made of it (ours: told
/// as an information, the slice's coercion of a number to a string not read).
#[test]
fn a_custom_component_list_entry_that_is_no_string_is_an_information() {
    let document = loads(
        &item(
            "1.21.30",
            "demo:x",
            r#""minecraft:custom_components": ["demo:a", 7]"#,
        ),
        &third_party(),
    );
    assert!(
        document
            .diagnostics()
            .iter()
            .any(|f| f.code.id() == "core/invalid_type"
                && f.severity == Severity::Info
                && f.location.json_path.to_string()
                    == "minecraft:item/components/minecraft:custom_components/1"),
        "{:#?}",
        document.diagnostics()
    );
}

/// `srv_ProjectileItemWithoutMinimumCriticalPower_ShootProjectile_ProjectileIsNotCritical`: the
/// 1.26.70 format leaves an absent `minimum_critical_power` absent (the game reads it as -1),
/// and the item is written back without it.
#[test]
fn a_1_26_70_projectile_without_minimum_critical_power_keeps_it_absent() {
    let document = loads(&gtest("projectile-1"), &third_party());
    assert!(!document.version().upgraded);
    let projectile = document
        .components
        .get::<bedrock_addon_family_item::component::Projectile>()
        .unwrap();
    assert_eq!(projectile.minimum_critical_power, None);
    assert_eq!(projectile.projectile_entity.as_str(), "minecraft:snowball");
    let written = document.to_json().unwrap();
    assert!(!written.contains("minimum_critical_power"), "{written}");
}
