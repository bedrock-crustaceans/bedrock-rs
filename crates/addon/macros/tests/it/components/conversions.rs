//! The `Component` impl each payload gets and the `From` conversions into the enum, also of an
//! enum that gets the conversions alone (`from_only`).

use bedrock_addon_core::document::{Component, ComponentSet, CustomComponent};
use bedrock_addon_json::{Described, Descriptor, Value};
use bedrock_addon_macros::Components;

use super::{DisplayName, Friction, Glint, LightEmission, ToyComponent, custom_glow};

fn assert_component_set<C: ComponentSet>() {}

#[test]
fn component_name_is_the_json_key() {
    assert_eq!(Friction::NAME, "minecraft:friction");
    assert_eq!(LightEmission::NAME, "minecraft:light_emission");
    assert_eq!(<Glint as Component>::NAME, "minecraft:glint");
    assert_eq!(DisplayName::NAME, "minecraft:display_name");
}

#[test]
fn component_set_is_the_enum() {
    assert_component_set::<ToyComponent>();
    assert_component_set::<<Friction as Component>::Set>();
    let set: <Glint as Component>::Set = Glint(false).into();
    assert_eq!(set, ToyComponent::Glint(Glint(false)));
}

#[test]
fn from_wraps_each_component_in_its_variant() {
    assert_eq!(
        ToyComponent::from(Friction(0.4)),
        ToyComponent::Friction(Friction(0.4))
    );
    let components: Vec<ToyComponent> = vec![Friction(0.4).into(), LightEmission(15).into()];
    assert_eq!(
        components,
        [
            ToyComponent::Friction(Friction(0.4)),
            ToyComponent::LightEmission(LightEmission(15)),
        ]
    );
}

#[test]
fn set_name_is_the_typed_key() {
    assert_eq!(
        ToyComponent::from(Friction(0.4)).name(),
        Some("minecraft:friction")
    );
    assert_eq!(
        ToyComponent::from(DisplayName(String::new())).name(),
        Some("minecraft:display_name")
    );
    assert_eq!(ToyComponent::Custom(custom_glow()).name(), None);
    assert_eq!(ToyComponent::Unknown(Value::from(1)).name(), None);
    assert_eq!(ToyComponent::Dynamic(Value::from(1)).name(), None);
}

#[test]
fn a_components_conversions_take_its_own_variant_and_refuse_the_others() {
    let mut set = ToyComponent::from(Glint(true));
    assert_eq!(Glint::from_set(&set), Some(&Glint(true)));
    assert_eq!(Friction::from_set(&set), None);
    assert_eq!(Friction::from_set_mut(&mut set), None);
    Glint::from_set_mut(&mut set).unwrap().0 = false;
    assert_eq!(Friction::try_from_set(set.clone()), Err(set.clone()));
    assert_eq!(Glint::try_from_set(set), Ok(Glint(false)));
    assert_eq!(
        Friction(0.1).into_set(),
        ToyComponent::Friction(Friction(0.1))
    );
}

/// An older version's component enum: it shares `Friction` and `Glint` with `ToyComponent`,
/// so it gets `From` only (no `Component` impl, which would conflict, and no table).
#[derive(Components, Clone, Debug, PartialEq)]
#[component(from_only, custom = Custom, unknown = Unknown)]
enum ToyComponentV1 {
    Friction(Friction),
    Glint(Glint),
    Custom(CustomComponent),
    Unknown(Value),
}

#[test]
fn a_from_only_enum_gets_from_and_leaves_the_component_impl_to_the_newest_enum() {
    assert_eq!(
        ToyComponentV1::from(Friction(0.2)),
        ToyComponentV1::Friction(Friction(0.2))
    );
    assert_eq!(
        ToyComponentV1::from(Glint(true)),
        ToyComponentV1::Glint(Glint(true))
    );
    // The same types still belong to the newest enum.
    assert_eq!(
        <Friction as Component>::into_set(Friction(0.2)),
        ToyComponent::Friction(Friction(0.2))
    );
    let unknown = ToyComponentV1::Unknown(Value::from(1));
    assert!(matches!(unknown, ToyComponentV1::Unknown(_)));
    let custom = ToyComponentV1::Custom(custom_glow());
    assert!(matches!(custom, ToyComponentV1::Custom(_)));
}

/// A component of an older format that is read and upgraded, never written: described, with
/// no writer.
#[derive(Clone, Debug, PartialEq)]
struct ReadOnly(Value);

impl Described for ReadOnly {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "ReadOnly",
        type_id: std::any::TypeId::of::<Self>,
        ..Descriptor::EMPTY
    };
}

/// A `from_only` enum is never written: it gets no writer, so its payloads need none.
#[derive(Components, Clone, Debug, PartialEq)]
#[component(from_only, custom = Custom, unknown = Unknown)]
enum ReadOnlyComponent {
    ReadOnly(ReadOnly),
    Custom(CustomComponent),
    Unknown(Value),
}

#[test]
fn a_from_only_enum_needs_no_writer_of_its_payloads() {
    assert_eq!(
        ReadOnlyComponent::from(ReadOnly(Value::from(1))),
        ReadOnlyComponent::ReadOnly(ReadOnly(Value::from(1)))
    );
}

#[test]
fn the_derive_expands_inside_a_function_body() {
    #[derive(Components, Clone, Debug, PartialEq)]
    #[component(from_only, custom = Custom, unknown = Unknown)]
    enum LocalComponent {
        Friction(Friction),
        Custom(CustomComponent),
        Unknown(Value),
    }

    assert_eq!(
        LocalComponent::from(Friction(0.3)),
        LocalComponent::Friction(Friction(0.3))
    );
}
