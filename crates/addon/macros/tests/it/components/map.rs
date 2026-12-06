//! A `ComponentMap` over the derived enum: its typed access goes through the `Component` impls.

use bedrock_addon_core::document::ComponentMap;
use bedrock_addon_json::Value;

use super::{Friction, Glint, LightEmission, ToyComponent, custom_glow};

#[test]
fn component_map_gets_a_component_by_type() {
    let mut map: ComponentMap<ToyComponent> =
        ComponentMap::from_iter([LightEmission(7).into(), Friction(0.6).into()]);
    assert_eq!(map.len(), 2);
    assert_eq!(map.get::<Friction>(), Some(&Friction(0.6)));
    assert_eq!(map.get::<LightEmission>(), Some(&LightEmission(7)));
    assert_eq!(map.get::<Glint>(), None);
    assert!(map.contains::<Friction>());

    map.get_mut::<Friction>().unwrap().0 = 0.9;
    assert_eq!(map.get::<Friction>(), Some(&Friction(0.9)));
}

#[test]
fn component_map_inserts_and_removes_by_type() {
    let mut map: ComponentMap<ToyComponent> = ComponentMap::new();
    assert_eq!(map.insert(Friction(0.4)), None);
    assert_eq!(map.insert(Glint(true)), None);
    assert_eq!(map.insert(Friction(0.5)), Some(Friction(0.4)));
    assert_eq!(map.remove::<Friction>(), Some(Friction(0.5)));
    assert_eq!(map.remove::<Friction>(), None);
    assert_eq!(map.get::<Glint>(), Some(&Glint(true)));
}

#[test]
fn component_map_from_iter_skips_untyped_variants() {
    let map: ComponentMap<ToyComponent> = [
        ToyComponent::Custom(custom_glow()),
        ToyComponent::Unknown(Value::from(2)),
        ToyComponent::Dynamic(Value::from(3)),
        Glint(false).into(),
    ]
    .into_iter()
    .collect();
    assert_eq!(map.len(), 1);
    assert_eq!(map.get::<Glint>(), Some(&Glint(false)));
}
