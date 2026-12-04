//! The game's own fog files: they load from the base-game pack without a warning, and read the
//! values the game reads.

use bedrock_addon_family_fog::{DistanceType, Keyframed};

use crate::common::{base_game, clean, default_fog, ice_caves, loaded, lush_caves, parse};

#[test]
fn the_vanilla_default_fog_loads_clean_in_the_base_game() {
    let document = loaded(parse(&default_fog(), &base_game()));
    clean(document.diagnostics());
}

#[test]
fn the_vanilla_default_fog_reads_its_members() {
    let document = loaded(parse(&default_fog(), &base_game()));
    assert_eq!(
        document.description.identifier.as_str(),
        "minecraft:fog_default"
    );
    let distance = document.distance.as_ref().unwrap();
    let air = distance.air.as_ref().unwrap();
    assert_eq!((air.fog_start(), air.fog_end()), (0.92, 1.0));
    assert_eq!(air.render_distance_type(), DistanceType::Render);
    assert_eq!(
        air.fog_color.as_ref().unwrap().unit_rgb(),
        [171.0 / 255.0, 210.0 / 255.0, 1.0]
    );
    let water = distance.water.as_ref().unwrap();
    assert_eq!((water.fog_start(), water.fog_end()), (0.0, 60.0));
    assert_eq!(water.render_distance_type(), DistanceType::Fixed);
    let transition = water.transition_fog.as_ref().unwrap();
    assert_eq!(transition.init_fog.as_ref().unwrap().fog_end, Some(0.01));
    assert_eq!(
        (transition.min_percent, transition.mid_seconds),
        (Some(0.25), Some(5.0))
    );
    assert_eq!(
        (transition.mid_percent, transition.max_seconds),
        (Some(0.6), Some(30.0))
    );
    assert!(distance.powder_snow.is_none() && document.volumetric.is_none());
    assert_eq!(distance.lava_resistance.as_ref().unwrap().fog_start(), 2.0);
}

#[test]
fn the_vanilla_lush_caves_fog_loads_clean_in_the_base_game() {
    let document = loaded(parse(&lush_caves(), &base_game()));
    clean(document.diagnostics());
}

#[test]
fn the_vanilla_lush_caves_fog_reads_its_volumetric_members() {
    let document = loaded(parse(&lush_caves(), &base_game()));
    let volumetric = document.volumetric.as_ref().unwrap();
    let g = volumetric.henyey_greenstein_g.as_ref().unwrap();
    assert_eq!(
        g.air.as_ref().unwrap().henyey_greenstein_g,
        Some(Keyframed::Single(0.4))
    );
    let media = volumetric.media_coefficients.as_ref().unwrap();
    let scattering = media.air.as_ref().unwrap().scattering.as_ref().unwrap();
    assert_eq!(scattering.single().unwrap().unit_rgb(), [0.06, 0.06, 0.06]);
}

#[test]
fn the_vanilla_ice_caves_fog_loads_clean_in_the_base_game() {
    let document = loaded(parse(&ice_caves(), &base_game()));
    clean(document.diagnostics());
}

/// The game's files of 1.21.90 stamped 1.26.20 are read by the newest parser, without a
/// warning either.
#[test]
fn the_vanilla_1_21_90_fogs_stamped_1_26_20_load_clean_in_the_base_game() {
    for text in [lush_caves(), ice_caves()] {
        let direct = loaded(parse(&text.replace("1.21.90", "1.26.20"), &base_game()));
        clean(direct.diagnostics());
    }
}
