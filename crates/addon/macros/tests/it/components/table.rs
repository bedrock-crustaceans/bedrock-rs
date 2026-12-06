//! The component table the derive emits: sorted by key, one row per typed or dynamic key, each
//! row carrying what its attribute says; and the enum's descriptor.

use bedrock_addon_core::versioning::{ContextArea, Family, FieldMeta};
use bedrock_addon_json::{Described, Value};

use super::{
    Friction, ParseFn, REQUIREMENT, Toy, ToyComponent, keep_json, meta, parse_glint,
    parse_light_emission, version,
};

#[test]
fn the_table_is_sorted_by_key() {
    let names: Vec<&str> = Toy::components().0.iter().map(|meta| meta.name).collect();
    assert_eq!(
        names,
        [
            "minecraft:ageable",
            "minecraft:display_name",
            "minecraft:friction",
            "minecraft:glint",
            "minecraft:health",
            "minecraft:light_emission",
        ]
    );
}

#[test]
fn the_table_is_binary_searchable() {
    for name in [
        "minecraft:ageable",
        "minecraft:display_name",
        "minecraft:friction",
        "minecraft:glint",
        "minecraft:health",
        "minecraft:light_emission",
    ] {
        assert_eq!(meta(name).name, name);
    }
    let table = Toy::components().0;
    assert!(
        table
            .binary_search_by(|meta| meta.name.cmp("minecraft:foil"))
            .is_err()
    );
}

#[test]
fn every_attribute_lands_in_the_meta() {
    let glint = meta("minecraft:glint");
    assert_eq!(glint.released, Some(version(1, 20, 20)));
    assert_eq!(glint.deprecated_since, Some(version(1, 26, 0)));
    assert_eq!(
        glint.deprecated_message,
        Some("minecraft:glint is gone in format versions 1.26.0 and above")
    );
    assert_eq!(glint.supersedes, Some("minecraft:foil"));
    assert_eq!(glint.requires, [REQUIREMENT]);
    assert_eq!(glint.area, ContextArea::Vanilla);
    assert_eq!(
        glint.fields,
        [
            FieldMeta {
                name: "",
                since_engine: version(1, 20, 20),
            },
            FieldMeta {
                name: "value.shimmer",
                since_engine: version(1, 21, 10),
            },
        ]
    );
    assert!(std::ptr::fn_addr_eq(glint.parse, parse_glint as ParseFn));
}

#[test]
fn absent_attributes_take_their_defaults() {
    let light = meta("minecraft:light_emission");
    assert_eq!(light.released, None);
    assert_eq!(light.deprecated_since, None);
    assert_eq!(light.deprecated_message, None);
    assert_eq!(light.supersedes, None);
    assert!(light.requires.is_empty());
    assert_eq!(light.area, ContextArea::Public);
    assert!(light.fields.is_empty());
    assert!(std::ptr::fn_addr_eq(
        light.parse,
        parse_light_emission as ParseFn
    ));
}

#[test]
fn a_row_that_sets_one_attribute_carries_that_one() {
    assert_eq!(
        meta("minecraft:friction").released,
        Some(version(1, 19, 20))
    );
    assert_eq!(meta("minecraft:display_name").area, ContextArea::Internal);
}

#[test]
fn dynamic_keys_are_table_rows_without_a_type() {
    let health = meta("minecraft:health");
    assert_eq!(health.released, Some(version(1, 8, 0)));
    assert!(std::ptr::fn_addr_eq(health.parse, keep_json as ParseFn));
    let ageable = meta("minecraft:ageable");
    assert_eq!(ageable.released, None);
    assert!(std::ptr::fn_addr_eq(ageable.parse, keep_json as ParseFn));
}

#[test]
fn custom_and_unknown_variants_add_no_table_row() {
    // Four typed components and two dynamic keys; `Custom` and `Unknown` add no row.
    assert_eq!(Toy::components().0.len(), 6);
    let unknown = ToyComponent::Unknown(Value::from(1));
    assert!(matches!(unknown, ToyComponent::Unknown(_)));
}

/// A component enum is described as an externally tagged enum whose typed variants are named by
/// their component's key; the custom, unknown and dynamic ones by their own names.
#[test]
fn a_component_enum_is_described_by_its_component_keys() {
    use bedrock_addon_json::descriptor::{Kind, Repr};
    let descriptor = ToyComponent::DESCRIPTOR;
    let Kind::Enum(shape) = descriptor.kind else {
        panic!("an enum: {:?}", descriptor.kind);
    };
    assert_eq!(shape.repr, Repr::External);
    let names: Vec<_> = shape.variants.iter().map(|v| v.name).collect();
    assert_eq!(
        names,
        [
            "minecraft:light_emission",
            "minecraft:glint",
            "minecraft:friction",
            "minecraft:display_name",
            "Custom",
            "Unknown",
            "Dynamic",
        ]
    );
    let rust: Vec<_> = shape.variants.iter().map(|v| v.rust_name).collect();
    assert_eq!(rust[2], "Friction");
    assert!(shape.variants[2].fields[0].descriptor().is::<Friction>());
}
