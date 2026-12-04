//! `Visuals`, the view of the slots a client draws from.

use bedrock_addon_core::id::TexturePath;
use indexmap::IndexMap;

use crate::common::*;

#[test]
fn the_view_borrows_the_description_s_slots() {
    let description = description(
        r#"{
            "identifier": "demo:ghost",
            "materials": { "default": "entity_alphatest" },
            "textures": { "default": "textures/entity/ghost" },
            "geometry": { "default": "geometry.ghost" },
            "animations": { "walk": "animation.ghost.walk", "move": "controller.animation.ghost.move" },
            "render_controllers": ["controller.render.ghost"]
        }"#,
    );
    let visuals = description.visuals();
    let geometry: Vec<_> = visuals
        .geometry
        .unwrap()
        .iter()
        .map(|(slot, id)| (slot.as_str(), id.as_str()))
        .collect();
    assert_eq!(geometry, [("default", "geometry.ghost")]);
    assert_eq!(
        visuals.texture("default"),
        Some(&TexturePath::parse("textures/entity/ghost"))
    );
    assert_eq!(
        visuals.material("default").unwrap().as_str(),
        "entity_alphatest"
    );
    assert_eq!(
        visuals.geometry("default").unwrap().as_str(),
        "geometry.ghost"
    );
    assert_eq!(visuals.animations.unwrap().len(), 2);
    assert!(visuals.animation("walk").is_some());
    assert!(visuals.animation("fly").is_none());
    assert_eq!(visuals.render_controllers.len(), 1);
}

#[test]
fn a_description_without_render_controllers_draws_none() {
    let description = description(r#"{ "identifier": "demo:ghost" }"#);
    assert!(description.visuals().render_controllers.is_empty());
}

/// Nor has it the `animations` it did not write: a lookup finds nothing.
#[test]
fn a_description_without_animations_finds_no_animation() {
    let description = description(r#"{ "identifier": "demo:ghost" }"#);
    assert!(description.visuals().animations.is_none());
    assert!(description.visuals().animation("walk").is_none());
}

/// A member written as an empty object is not a member that was not written.
#[test]
fn an_authored_empty_map_is_present() {
    let description = description(r#"{ "identifier": "demo:ghost", "animations": {} }"#);
    assert!(
        description
            .visuals()
            .animations
            .is_some_and(IndexMap::is_empty)
    );
    assert_eq!(description.animations, Some(IndexMap::new()));
    assert_eq!(description.sound_effects, None);
}
