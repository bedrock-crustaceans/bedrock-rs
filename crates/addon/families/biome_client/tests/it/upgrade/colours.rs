//! The colour tables of the step from 1.21.40 (foliage, grass and dry foliage) and the grass
//! shade of the step from 1.21.90.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_biome_client::component::GrassAppearance;

use crate::common::{WATER, biome, component, context, count, has_at, json, loads, synthesized};

/// The three colour components the tables insert.
const TABLES: [&str; 3] = [
    "minecraft:foliage_appearance",
    "minecraft:grass_appearance",
    "minecraft:dry_foliage_color",
];

#[test]
fn the_swampland_gets_its_three_table_colours() {
    let loaded = loads(&biome("1.21.40", "minecraft:swampland", WATER), &context());
    assert_eq!(
        component(&loaded, "minecraft:foliage_appearance"),
        Some(json(r#"{"color": {"color_map": "swamp_foliage"}}"#))
    );
    assert_eq!(
        component(&loaded, "minecraft:grass_appearance"),
        Some(json(r#"{"color": {"color_map": "swamp_grass"}}"#))
    );
    assert!(
        !loaded
            .components
            .get::<GrassAppearance>()
            .unwrap()
            .grass_is_shaded()
    );
    assert_eq!(
        component(&loaded, "minecraft:dry_foliage_color"),
        Some(json(r##"{"color": "#7b5334"}"##))
    );
}

/// Each inserted component is marked as inserted and told as an information at its path; the
/// author's own component is not.
#[test]
fn an_inserted_colour_is_marked_and_told_as_an_information() {
    let loaded = loads(&biome("1.21.40", "minecraft:swampland", WATER), &context());
    let inserted = synthesized(&loaded);
    for name in TABLES {
        assert!(inserted.contains(&name), "{name} is synthesized");
        assert!(has_at(
            loaded.diagnostics(),
            |c| matches!(c.id(), "core/synthesized_component"),
            Severity::Info,
            &format!("/minecraft:client_biome/components/{name}"),
        ));
    }
    assert!(!inserted.contains(&"minecraft:water_appearance"));
}

/// The tables compare the identifier as written, so a bare `swampland` gets none of the three,
/// each miss told as an information; the identifier is namespaced by the next step.
#[test]
fn a_bare_swampland_misses_the_three_colour_tables() {
    let loaded = loads(&biome("1.21.40", "swampland", WATER), &context());
    assert_eq!(
        loaded.description.identifier.as_str(),
        "minecraft:swampland"
    );
    for name in TABLES {
        assert_eq!(component(&loaded, name), None, "{name}");
        assert!(has_at(
            loaded.diagnostics(),
            |c| matches!(c.id(), "core/upgrade_table_missed_bare_identifier"),
            Severity::Info,
            &format!("/minecraft:client_biome/components/{name}"),
        ));
    }
    assert_eq!(
        count(loaded.diagnostics(), |c| matches!(
            c.id(),
            "core/upgrade_table_missed_bare_identifier"
        )),
        3
    );
}

/// A bare name no table has misses nothing.
#[test]
fn a_bare_name_no_table_has_misses_nothing() {
    let plain = loads(&biome("1.21.40", "plains", WATER), &context());
    assert_eq!(
        count(plain.diagnostics(), |c| matches!(
            c.id(),
            "core/upgrade_table_missed_bare_identifier"
        )),
        0
    );
}

/// A colour component the document has is kept; an absent one is inserted.
#[test]
fn a_colour_component_the_author_wrote_is_kept() {
    let loaded = loads(
        &biome(
            "1.21.50",
            "minecraft:mesa",
            r##""minecraft:grass_appearance": {"color": "#112233"}"##,
        ),
        &context(),
    );
    assert_eq!(
        component(&loaded, "minecraft:foliage_appearance"),
        Some(json(r##"{"color": "#aea42a"}"##))
    );
    assert_eq!(
        component(&loaded, "minecraft:grass_appearance"),
        Some(json(r##"{"color": "#112233"}"##))
    );
    let kept = loads(
        &biome(
            "1.21.40",
            "minecraft:pale_garden",
            r#""minecraft:foliage_appearance": {"color": [1, 2, 3]}"#,
        ),
        &context(),
    );
    assert_eq!(
        component(&kept, "minecraft:foliage_appearance"),
        Some(json(r#"{"color": [1, 2, 3]}"#))
    );
}

/// The mesas, the cherry grove and the pale garden get the colours of their table rows.
#[test]
fn the_mesas_cherry_grove_and_pale_garden_get_their_table_colours() {
    for (identifier, foliage, grass) in [
        ("minecraft:mesa_bryce", "#aea42a", "#90814d"),
        ("minecraft:mesa_plateau_mutated", "#aea42a", "#90814d"),
        ("minecraft:mesa_plateau_stone", "#aea42a", "#90814d"),
        ("minecraft:mesa_plateau_stone_mutated", "#aea42a", "#90814d"),
        ("minecraft:cherry_grove", "#b6db61", "#b6db61"),
        ("minecraft:pale_garden", "#878d76", "#778272"),
    ] {
        let loaded = loads(&biome("1.21.40", identifier, ""), &context());
        assert_eq!(
            component(&loaded, "minecraft:foliage_appearance"),
            Some(json(&format!(r#"{{"color": "{foliage}"}}"#))),
            "{identifier}"
        );
        assert_eq!(
            component(&loaded, "minecraft:grass_appearance"),
            Some(json(&format!(r#"{{"color": "{grass}"}}"#))),
            "{identifier}"
        );
    }
}

#[test]
fn the_mangrove_and_mutated_swamps_get_their_colour_maps() {
    let mangrove = loads(
        &biome("1.21.40", "minecraft:mangrove_swamp", ""),
        &context(),
    );
    assert_eq!(
        component(&mangrove, "minecraft:foliage_appearance"),
        Some(json(
            r#"{"color": {"color_map": "mangrove_swamp_foliage"}}"#
        ))
    );
    assert_eq!(
        component(&mangrove, "minecraft:grass_appearance"),
        Some(json(r#"{"color": {"color_map": "swamp_grass"}}"#))
    );
    let mutated = loads(
        &biome("1.21.40", "minecraft:swampland_mutated", ""),
        &context(),
    );
    assert_eq!(
        component(&mutated, "minecraft:foliage_appearance"),
        Some(json(r#"{"color": {"color_map": "swamp_foliage"}}"#))
    );
}

#[test]
fn the_mesa_plateau_is_in_no_colour_table() {
    let loaded = loads(&biome("1.21.40", "minecraft:mesa_plateau", ""), &context());
    for name in TABLES {
        assert_eq!(component(&loaded, name), None, "{name}");
    }
}

/// The dry foliage colour has its own gate, 1.21.70: a 1.21.60 or 1.21.69 pale garden gets it.
#[test]
fn the_pale_garden_gets_its_dry_foliage_colour_below_1_21_70() {
    for version in ["1.21.60", "1.21.69"] {
        let loaded = loads(&biome(version, "minecraft:pale_garden", ""), &context());
        assert_eq!(
            component(&loaded, "minecraft:dry_foliage_color"),
            Some(json(r##"{"color": "#a0a69c"}"##)),
            "{version}"
        );
    }
}

/// The swamps and the dark forests share the swamp's dry foliage colour.
#[test]
fn the_swamps_and_dark_forests_get_the_swamp_dry_foliage_colour() {
    for identifier in [
        "minecraft:swampland",
        "minecraft:swampland_mutated",
        "minecraft:mangrove_swamp",
        "minecraft:roofed_forest",
        "minecraft:roofed_forest_mutated",
    ] {
        let loaded = loads(&biome("1.21.60", identifier, ""), &context());
        assert_eq!(
            component(&loaded, "minecraft:dry_foliage_color"),
            Some(json(r##"{"color": "#7b5334"}"##)),
            "{identifier}"
        );
    }
}

#[test]
fn the_dark_forest_s_grass_is_shaded() {
    let loaded = loads(
        &biome(
            "1.21.90",
            "minecraft:roofed_forest",
            r##""minecraft:grass_appearance": {"color": "#507a32"}"##,
        ),
        &context(),
    );
    assert_eq!(
        component(&loaded, "minecraft:grass_appearance"),
        Some(json(r##"{"color": "#507a32", "grass_is_shaded": true}"##))
    );
}

#[test]
fn a_dark_forest_without_grass_gets_a_shaded_grass_component() {
    let inserted = loads(&biome("1.21.90", "minecraft:roofed_forest", ""), &context());
    assert_eq!(
        component(&inserted, "minecraft:grass_appearance"),
        Some(json(r#"{"grass_is_shaded": true}"#))
    );
    assert!(synthesized(&inserted).contains(&"minecraft:grass_appearance"));
    assert!(
        inserted
            .components
            .get::<GrassAppearance>()
            .unwrap()
            .grass_is_shaded()
    );
}

#[test]
fn the_mutated_dark_forest_is_not_shaded() {
    let loaded = loads(
        &biome(
            "1.21.90",
            "minecraft:roofed_forest_mutated",
            r##""minecraft:grass_appearance": {"color": "#507a32"}"##,
        ),
        &context(),
    );
    assert_eq!(
        component(&loaded, "minecraft:grass_appearance"),
        Some(json(r##"{"color": "#507a32"}"##))
    );
    let absent = loads(
        &biome("1.21.90", "minecraft:roofed_forest_mutated", ""),
        &context(),
    );
    assert_eq!(component(&absent, "minecraft:grass_appearance"), None);
}

/// The 1.21.100 grass type has `grass_is_shaded = false` in the game, whether a step inserted
/// the component or converted the author's; we leave the member absent, and the accessor reads
/// the `false` the game stores.
#[test]
fn an_upgraded_grass_appearance_has_no_grass_is_shaded_member() {
    let [inserted, converted] = crate::common::upgraded_grass();
    assert_eq!(
        component(&converted, "minecraft:grass_appearance"),
        Some(json(r##"{"color": "#507a32"}"##))
    );
    for loaded in [&inserted, &converted] {
        let written = component(loaded, "minecraft:grass_appearance").unwrap();
        assert!(
            !written.as_object().unwrap().contains_key("grass_is_shaded"),
            "{written:?}"
        );
        let grass = loaded.components.get::<GrassAppearance>().unwrap();
        assert!(!grass.grass_is_shaded());
    }
}
