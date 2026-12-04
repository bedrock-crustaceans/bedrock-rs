//! A member or a component written as `null`: absent in the lenient legacy read, a type error
//! that refuses a modern item.

use bedrock_addon_family_item::component::UseModifiers;

use crate::item::common::*;

/// Below 1.26.30 the item's components are read through
/// the lenient JSON reader, where a member written as `null` is absent (a pin: unchanged).
#[test]
fn a_null_member_of_a_legacy_item_reads_as_absent() {
    let document = loads(
        &item(
            "1.20.50",
            "demo:x",
            r#""minecraft:use_modifiers": {"use_duration": 1.0, "start_sound": null}"#,
        ),
        &third_party(),
    );
    assert!(
        above_info(document.diagnostics()).is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    let modifiers = document.components.get::<UseModifiers>().unwrap();
    assert_eq!(modifiers.start_sound, None);
}

/// The legacy chain's components are read through the lenient JSON reader; a component
/// written as `null` is absent, with no word.
#[test]
fn a_null_component_of_a_legacy_item_is_absent() {
    let document = loads(
        &item(
            "1.20.50",
            "demo:x",
            r#""minecraft:tags": null, "minecraft:icon": "stick""#,
        ),
        &third_party(),
    );
    assert!(
        above_info(document.diagnostics()).is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    assert!(
        document
            .components
            .get::<bedrock_addon_family_item::component::Tags>()
            .is_none()
    );
}

/// Every modern slice (1.26.30, 1.26.50, beta) reads
/// through the strict document input: a `null` where the item reads a value is a type error
/// that rejects it, in any component, in the description and as a component's whole value.
#[test]
fn a_null_refuses_the_item_in_every_modern_slice() {
    let mut beta = third_party();
    beta.beta_apis = true;
    for version in ["1.26.30", "1.26.50", "beta"] {
        for (components, path) in [
            (
                r#""minecraft:use_modifiers": {"use_duration": 1.0, "start_sound": null}"#,
                "minecraft:item/components/minecraft:use_modifiers/start_sound",
            ),
            (
                r#""minecraft:display_name": {"value": null}, "minecraft:icon": "stick""#,
                "minecraft:item/components/minecraft:display_name/value",
            ),
            (
                r#""minecraft:tags": null, "minecraft:icon": "stick""#,
                "minecraft:item/components/minecraft:tags",
            ),
        ] {
            // (`Item::parse` refuses a loaded beta document too, without a type error)
            let d = rejects(&item(version, "demo:x", components), &beta);
            assert!(
                error_at(&d, "core/invalid_type", path),
                "{version} {path}: {d:#?}"
            );
        }
        let text = item(version, "demo:x", r#""minecraft:icon": "stick""#).replace(
            r#""identifier": "demo:x""#,
            r#""identifier": "demo:x", "menu_category": null"#,
        );
        let d = rejects(&text, &beta);
        assert!(
            error_at(
                &d,
                "core/invalid_type",
                "minecraft:item/description/menu_category"
            ),
            "{version}: {d:#?}"
        );
    }
}
