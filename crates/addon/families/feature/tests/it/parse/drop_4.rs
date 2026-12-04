//! The features of the vanilla pack `experimental_y_2026_drop_4` of 1.26.60, copied under the
//! fixtures' folder of that name: the 13 `minecraft:conditional_list` "hosted ore" features and
//! the two `snap_to_surface_feature` files.

use bedrock_addon_core::load::LoadContext;
use bedrock_addon_family_feature::{Feature, Surface};

use crate::common::{DROP_4_CONDITIONAL_LISTS, above_info, base_game, cx, drop_4, loads};

/// Loads every file of [`DROP_4_CONDITIONAL_LISTS`] in `cx`, each a conditional list with
/// nothing above information; how many.
#[track_caller]
fn every_conditional_list_loads(cx: &LoadContext) -> usize {
    let mut lists = 0;
    for name in DROP_4_CONDITIONAL_LISTS {
        let document = loads(&drop_4(name), cx);
        assert!(
            above_info(document.diagnostics()).is_empty(),
            "{name}: {:#?}",
            document.diagnostics()
        );
        assert!(
            matches!(document.value(), Feature::ConditionalList(_)),
            "{name}"
        );
        lists += 1;
    }
    lists
}

/// `condition` is optional: "Condition for placing associated Feature. If omitted, always
/// places." (`_buildSchema<ConditionalListFeature>`, `addChild<ExpressionNode>("condition",
/// required = false)`); the pack's lists end with an entry without one.
#[test]
fn the_drop_4_conditional_lists_load_in_their_base_game_pack() {
    assert_eq!(every_conditional_list_loads(&base_game()), 13);
}

/// `minecraft:conditional_list` is registered with `FeatureTypeVersion(InitialRelease,
/// internal = false)`: any pack may use it.
#[test]
fn the_drop_4_conditional_lists_load_in_a_third_party_pack() {
    assert_eq!(every_conditional_list_loads(&cx()), 13);
}

#[test]
fn a_conditional_list_entry_without_a_condition_holds_none() {
    let document = loads(&drop_4("hosted_coal_ore_feature.json"), &base_game());
    let Feature::ConditionalList(list) = document.value() else {
        panic!("not a conditional list");
    };
    let final_entry = list.conditional_features.last().expect("an entry");
    assert_eq!(final_entry.condition, None);
}

/// `ice_crystal_…` at 1.26.40 (`vertical_search_range`) and `snow_layer_…` at 1.26.50
/// (`search_range`) are both read into the newest struct with their values.
#[test]
fn the_drop_4_snap_features_load_at_both_formats() {
    for name in [
        "ice_crystal_snap_to_floor_feature.json",
        "snow_layer_snap_to_floor_feature.json",
    ] {
        let document = loads(&drop_4(name), &base_game());
        assert!(
            above_info(document.diagnostics()).is_empty(),
            "{name}: {:#?}",
            document.diagnostics()
        );
        let Feature::SnapToSurface(snap) = document.value() else {
            panic!("{name}: not a snap feature");
        };
        assert_eq!(snap.search_range.0, 32, "{name}");
        assert_eq!(snap.surface, Some(Surface::Floor), "{name}");
    }
}

/// The 1.26.40 file's three placement flags are read; the member it does not write stays
/// absent.
#[test]
fn the_drop_4_ice_crystal_snap_feature_reads_its_placement_flags() {
    let ice = loads(
        &drop_4("ice_crystal_snap_to_floor_feature.json"),
        &base_game(),
    );
    let Feature::SnapToSurface(snap) = ice.value() else {
        panic!("not a snap feature");
    };
    assert_eq!(snap.allow_air_placement, Some(true));
    assert_eq!(snap.allow_underwater_placement, Some(false));
    assert_eq!(snap.embed_in_surface, Some(false));
    assert_eq!(snap.allow_non_air_placement, None);
}
