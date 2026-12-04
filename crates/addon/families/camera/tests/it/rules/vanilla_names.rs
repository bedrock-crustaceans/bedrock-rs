//! The family's lists of vanilla camera names, against core's generated identifiers.

use bedrock_addon_family_camera::{ALLOWED_MC_INHERIT, VANILLA_CAMERAS};

#[test]
fn the_names_a_preset_may_inherit_from_are_vanilla_preset_names() {
    // The names are checked against core's generated table, never a copy.
    let generated = bedrock_addon_core::vanilla::ids().camera_presets;
    for name in ALLOWED_MC_INHERIT {
        assert!(
            generated.contains(name),
            "{name} is not in mojang-camera-presets.json"
        );
    }
}

#[test]
fn the_vanilla_cameras_are_vanilla_preset_names_but_the_death_camera() {
    let generated = bedrock_addon_core::vanilla::ids().camera_presets;
    // `minecraft:death_camera` is a client camera without a preset document.
    for name in VANILLA_CAMERAS
        .iter()
        .filter(|name| **name != "minecraft:death_camera")
    {
        assert!(
            generated.contains(name),
            "{name} is not in mojang-camera-presets.json"
        );
    }
}

#[test]
fn five_cameras_may_be_inherited_from_and_four_are_vanilla_cameras() {
    assert_eq!((ALLOWED_MC_INHERIT.len(), VANILLA_CAMERAS.len()), (5, 4));
}

#[test]
fn every_generated_preset_name_is_in_one_of_the_two_lists_or_the_control_scheme_camera() {
    let generated = bedrock_addon_core::vanilla::ids().camera_presets;
    // Every generated name but the experimental pack's own preset is one of the two lists.
    for name in generated {
        assert!(
            ALLOWED_MC_INHERIT.contains(name)
                || VANILLA_CAMERAS.contains(name)
                || *name == "minecraft:control_scheme_camera",
            "{name}"
        );
    }
}
