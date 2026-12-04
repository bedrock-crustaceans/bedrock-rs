//! The four render identifiers the 1.21.70 and 1.21.80 gates insert. Their values come from
//! the load context; the game reads them from the client's `DeferredRenderingBiomeRegistry`,
//! which a pack on disk does not have.

use crate::common::{
    RENDER_IDS, biome, component, components, context, glade_render_identifiers, json, loads,
    names, synthesized,
};

/// Below 1.21.70 a biome the render map lists gets all four, in vanilla's order, each from its
/// own field of the map.
#[test]
fn the_render_identifiers_come_from_the_load_context() {
    let old = loads(
        &biome("1.21.60", "myns:glade", ""),
        &glade_render_identifiers(),
    );
    assert_eq!(names(&old), RENDER_IDS);
    assert_eq!(
        components(&old),
        json(
            r#"{"minecraft:atmosphere_identifier": {"atmosphere_identifier": "myns:a"},
                "minecraft:color_grading_identifier": {"color_grading_identifier": "myns:c"},
                "minecraft:lighting_identifier": {"lighting_identifier": "myns:l"},
                "minecraft:water_identifier": {"water_identifier": "myns:w"}}"#
        )
    );
}

/// The lighting identifier's gate is 1.21.80, the other three's 1.21.70.
#[test]
fn each_render_identifier_has_its_own_gate() {
    let cx = glade_render_identifiers();
    let loaded = loads(&biome("1.21.70", "myns:glade", ""), &cx);
    assert_eq!(
        component(&loaded, "minecraft:lighting_identifier"),
        Some(json(r#"{"lighting_identifier": "myns:l"}"#))
    );
    for name in [
        "minecraft:atmosphere_identifier",
        "minecraft:color_grading_identifier",
        "minecraft:water_identifier",
    ] {
        assert_eq!(
            component(&loaded, name),
            None,
            "1.21.70 is not below 1.21.70: {name}"
        );
    }
    let later = loads(&biome("1.21.80", "myns:glade", ""), &cx);
    assert_eq!(component(&later, "minecraft:lighting_identifier"), None);
    let last = loads(&biome("1.21.79", "myns:glade", ""), &cx);
    assert!(component(&last, "minecraft:lighting_identifier").is_some());
}

#[test]
fn a_biome_the_render_map_does_not_list_gets_no_render_identifier() {
    let unlisted = loads(
        &biome("1.21.60", "myns:other", ""),
        &glade_render_identifiers(),
    );
    assert!(names(&unlisted).is_empty());
}

#[test]
fn a_render_identifier_the_author_wrote_is_kept() {
    let kept = loads(
        &biome(
            "1.21.70",
            "myns:glade",
            r#""minecraft:lighting_identifier": {"lighting_identifier": "mine:l"}"#,
        ),
        &glade_render_identifiers(),
    );
    assert!(synthesized(&kept).is_empty());
    assert_eq!(
        component(&kept, "minecraft:lighting_identifier"),
        Some(json(r#"{"lighting_identifier": "mine:l"}"#))
    );
}

/// Without a render map every biome gets vanilla's defaults.
#[test]
fn without_a_render_map_a_biome_gets_vanilla_s_default_identifiers() {
    let defaults = loads(&biome("1.21.60", "myns:glade", ""), &context());
    assert_eq!(
        components(&defaults),
        json(
            r#"{"minecraft:atmosphere_identifier": {"atmosphere_identifier": "minecraft:default_atmospherics"},
                "minecraft:color_grading_identifier": {"color_grading_identifier": "minecraft:default_color_grading"},
                "minecraft:lighting_identifier": {"lighting_identifier": "minecraft:default_lighting"},
                "minecraft:water_identifier": {"water_identifier": "minecraft:default_water"}}"#
        )
    );
}
