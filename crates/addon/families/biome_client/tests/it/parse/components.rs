//! The components of a client biome: their types, their members and the colours they hold.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_biome_client::component::{
    FoliageAppearance, FoliageColor, FoliageColorMap, GrassColorMap, SkyColor,
};

use crate::common::{
    biome, component, context, count, every_component, has_at, json, loads, rejected, texts,
};

/// A component that is no object rejects the document.
#[test]
fn a_component_that_is_no_object_is_a_type_error() {
    let found = rejected(
        &biome("1.21.130", "myns:glade", r#""minecraft:sky_color": 3"#),
        &context(),
    );
    assert!(
        has_at(
            &found,
            |c| matches!(c.id(), "core/invalid_type"),
            Severity::Error,
            "/minecraft:client_biome/components/minecraft:sky_color",
        ),
        "{:?}",
        texts(&found)
    );
}

#[test]
fn a_member_of_the_wrong_type_is_a_type_error() {
    let found = rejected(
        &biome(
            "1.21.130",
            "myns:glade",
            r#""minecraft:biome_music": {"volume_multiplier": "loud"}"#,
        ),
        &context(),
    );
    assert!(has_at(
        &found,
        |c| matches!(c.id(), "core/invalid_type"),
        Severity::Error,
        "/minecraft:client_biome/components/minecraft:biome_music/volume_multiplier",
    ));
}

/// Every client-biome slice reads with the strict error mask (0xfffc), so an unknown component
/// is an error and the document is refused, in the legacy slice as in the 1.21.130 one.
#[test]
fn an_unknown_component_refuses_the_document() {
    for version in ["1.21.130", "1.21.40"] {
        let found = rejected(
            &biome(version, "myns:glade", r#""minecraft:foo": {"a": [1, 2]}"#),
            &context(),
        );
        assert!(
            has_at(
                &found,
                |c| matches!(c.id(), "core/unrecognized_component"),
                Severity::Error,
                "/minecraft:client_biome/components/minecraft:foo",
            ),
            "{version}: {:?}",
            texts(&found)
        );
    }
}

/// A member gated in one component is, under another component, only a member that component
/// does not have.
#[test]
fn a_member_name_of_another_component_is_an_unknown_member() {
    let found = rejected(
        &biome(
            "1.21.40",
            "myns:glade",
            r#""minecraft:grass_appearance": {"music_definition": "m", "underwater_loop": "l"}"#,
        ),
        &context(),
    );
    let unknown: Vec<_> = found
        .iter()
        .filter(|d| matches!(d.code.id(), "core/unrecognized_field"))
        .collect();
    assert_eq!(unknown.len(), 2, "{:?}", texts(&found));
    assert!(unknown.iter().all(|d| d.severity == Severity::Error));
}

#[test]
fn a_1_21_130_document_reads_a_cubemap_identifier() {
    let loaded = loads(
        &biome(
            "1.21.130",
            "myns:glade",
            r#""minecraft:cubemap_identifier": {"cubemap_identifier": "myns:sky"}"#,
        ),
        &context(),
    );
    assert_eq!(
        component(&loaded, "minecraft:cubemap_identifier"),
        Some(json(r#"{"cubemap_identifier": "myns:sky"}"#))
    );
    assert!(loaded.diagnostics().is_empty());
}

/// From 1.21.120 `addition` is `{asset, chance}`; before, a plain sound name: the other
/// version's shape is a type error.
#[test]
fn an_addition_of_the_other_version_s_shape_is_a_type_error() {
    let found = rejected(
        &biome(
            "1.21.120",
            "myns:glade",
            r#""minecraft:ambient_sounds": {"addition": "x"}"#,
        ),
        &context(),
    );
    assert!(
        has_at(
            &found,
            |c| matches!(c.id(), "core/invalid_type"),
            Severity::Error,
            "/minecraft:client_biome/components/minecraft:ambient_sounds/addition",
        ),
        "{:?}",
        texts(&found)
    );
    let older = rejected(
        &biome(
            "1.21.110",
            "myns:glade",
            r#""minecraft:ambient_sounds": {"addition": {"asset": "x", "chance": 0.5}}"#,
        ),
        &context(),
    );
    assert!(
        has_at(
            &older,
            |c| matches!(c.id(), "core/invalid_type"),
            Severity::Error,
            "/minecraft:client_biome/components/minecraft:ambient_sounds/addition",
        ),
        "{:?}",
        texts(&older)
    );
}

/// An `{asset, chance}` addition needs both members.
#[test]
fn a_sound_addition_needs_its_asset_and_its_chance() {
    for body in [r#"{"asset": "x"}"#, r#"{"chance": 0.5}"#] {
        let found = rejected(
            &biome(
                "1.21.130",
                "myns:glade",
                &format!(r#""minecraft:ambient_sounds": {{"addition": {body}}}"#),
            ),
            &context(),
        );
        assert_eq!(
            count(&found, |c| matches!(c.id(), "core/missing_required_field")),
            1
        );
    }
}

/// A grass appearance whose `color` is `color`, a JSON value.
fn grass(color: &str) -> String {
    biome(
        "1.21.130",
        "myns:glade",
        &format!(r#""minecraft:grass_appearance": {{"color": {color}}}"#),
    )
}

/// Where a grass colour map's `color_map` is.
const GRASS_COLOR_MAP: &str =
    "/minecraft:client_biome/components/minecraft:grass_appearance/color/color_map";

/// A grass colour map is `grass` or `swamp_grass`; a foliage map is not one of them.
#[test]
fn a_grass_colour_map_is_one_of_its_two_maps() {
    let unknown = rejected(&grass(r#"{"color_map": "birch"}"#), &context());
    assert!(has_at(
        &unknown,
        |c| matches!(c.id(), "core/invalid_enum_value"),
        Severity::Error,
        GRASS_COLOR_MAP
    ));
    for map in ["grass", "swamp_grass"] {
        loads(&grass(&format!(r#"{{"color_map": "{map}"}}"#)), &context());
    }
}

#[test]
fn a_colour_map_container_needs_its_color_map() {
    let missing = rejected(&grass("{}"), &context());
    assert!(has_at(
        &missing,
        |c| matches!(c.id(), "core/missing_required_field"),
        Severity::Error,
        GRASS_COLOR_MAP
    ));
}

#[test]
fn a_colour_map_that_is_no_string_is_a_type_error() {
    let wrong = rejected(&grass(r#"{"color_map": 1}"#), &context());
    assert!(has_at(
        &wrong,
        |c| matches!(c.id(), "core/invalid_type"),
        Severity::Error,
        GRASS_COLOR_MAP
    ));
}

/// A member the colour map container does not have is an unknown member: an error under the
/// strict mask, the document refused.
#[test]
fn an_unknown_member_of_a_colour_map_container_is_refused() {
    let extra = rejected(&grass(r#"{"color_map": "grass", "note": 1}"#), &context());
    assert!(has_at(
        &extra,
        |c| matches!(c.id(), "core/unrecognized_field"),
        Severity::Error,
        "/minecraft:client_biome/components/minecraft:grass_appearance/color/note",
    ));
}

/// The five foliage maps older than `dry_foliage` are read by the first struct.
#[test]
fn the_five_older_foliage_maps_are_read_from_1_21_40() {
    for map in [
        "foliage",
        "birch",
        "evergreen",
        "mangrove_swamp_foliage",
        "swamp_foliage",
    ] {
        let body =
            format!(r#""minecraft:foliage_appearance": {{"color": {{"color_map": "{map}"}}}}"#);
        let loaded = loads(&biome("1.21.40", "myns:glade", &body), &context());
        assert_eq!(
            component(&loaded, "minecraft:foliage_appearance"),
            Some(json(&format!(r#"{{"color": {{"color_map": "{map}"}}}}"#)))
        );
    }
}

/// The 1.21.70 `dry_foliage` map is read into its enum value.
#[test]
fn the_dry_foliage_colour_map_is_read_from_1_21_70() {
    let body = r#""minecraft:foliage_appearance": {"color": {"color_map": "dry_foliage"}}"#;
    let loaded = loads(&biome("1.21.70", "myns:glade", body), &context());
    assert_eq!(
        loaded.components.get::<FoliageAppearance>().unwrap().color,
        Some(FoliageColor::Map {
            color_map: FoliageColorMap::DryFoliage,
            extra: bedrock_addon_json::UnknownMembers::default(),
        })
    );
}

#[test]
fn the_colour_maps_have_the_game_s_names() {
    assert_eq!(FoliageColorMap::DryFoliage.name(), "dry_foliage");
    assert_eq!(GrassColorMap::SwampGrass.name(), "swamp_grass");
    assert_eq!(GrassColorMap::Grass.name(), "grass");
}

/// Every colour member reads `"#RRGGBB"` (any case) or three integers in `0..=255` without a
/// finding.
#[test]
fn a_hex_or_rgb_array_colour_loads_without_a_finding() {
    for (component, member) in [
        ("sky_color", "sky_color"),
        ("dry_foliage_color", "color"),
        ("foliage_appearance", "color"),
        ("grass_appearance", "color"),
        ("water_appearance", "surface_color"),
    ] {
        for good in [r##""#a0B1c2""##, "[0, 128, 255]"] {
            let text = biome(
                "1.21.130",
                "myns:glade",
                &format!(r#""minecraft:{component}": {{"{member}": {good}}}"#),
            );
            let loaded = loads(&text, &context());
            assert!(loaded.diagnostics().is_empty(), "{component} {good}");
        }
    }
    let exact = loads(
        &biome(
            "1.21.130",
            "myns:glade",
            r#""minecraft:sky_color": {"sky_color": [0, 255, 7]}"#,
        ),
        &context(),
    );
    assert!(exact.diagnostics().is_empty());
}

/// An array channel outside `0..=255` is clamped, with an information at the channel. The game
/// clamps silently (`colorFromIntArray3`, no line); we tell the author.
#[test]
fn an_array_colour_channel_out_of_range_is_clamped_with_an_information() {
    let text = biome(
        "1.21.130",
        "myns:glade",
        r#""minecraft:sky_color": {"sky_color": [-1, 256, 255]}"#,
    );
    let loaded = loads(&text, &context());
    for index in [0, 1] {
        assert!(has_at(
            loaded.diagnostics(),
            |c| matches!(c.id(), "core/invalid_value"),
            Severity::Info,
            &format!("/minecraft:client_biome/components/minecraft:sky_color/sky_color/{index}"),
        ));
    }
    assert_eq!(
        count(loaded.diagnostics(), |c| matches!(
            c.id(),
            "core/invalid_value"
        )),
        2
    );
    let sky = loaded.components.get::<SkyColor>().unwrap();
    assert_eq!(sky.sky_color.rgb(), Some([0, 255, 255]));
}

#[test]
fn the_newest_document_reads_every_component_without_a_finding() {
    let loaded = loads(&every_component(), &context());
    assert!(
        loaded.diagnostics().is_empty(),
        "{:?}",
        texts(loaded.diagnostics())
    );
    assert_eq!(loaded.components.len(), 14);
}
