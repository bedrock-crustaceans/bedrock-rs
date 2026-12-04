//! A particle effect's texture is a texture file of the resource stack.

use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::particle::{
    BRP, Said, all_said, components, effect_at, error, linked, linked_with, placed,
};
use crate::link::common::hosted;

/// The texture findings of an effect drawn with `texture`.
fn drawn_with(texture: &str, load: LoadOptions) -> Vec<Said> {
    let text = effect_at("1.26.10", "mine", texture, &components(""));
    let found = linked_with(&text, &[], load, LinkOptions::default());
    placed(&found);
    let mut said = all_said(&found);
    said.retain(|said| {
        matches!(
            said.0,
            "core/texture_not_found"
                | "core/texture_not_found_worded"
                | "deferred_settings/caustics_not_found"
                | "flipbooks/no_metadata"
                | "texture_set/set_no_image"
        )
    });
    said
}

#[test]
fn a_texture_a_pack_has_is_no_finding() {
    assert_eq!(
        drawn_with("textures/particle/mine", LoadOptions::default()),
        []
    );
}

#[test]
fn a_texture_no_pack_has_is_a_texture_not_found_error() {
    let path = format!("{BRP}/texture");
    assert_eq!(
        drawn_with("textures/particle/none", LoadOptions::default()),
        [error(
            "core/texture_not_found_worded",
            &path,
            "texture",
            "textures/particle/none"
        )]
    );
    // The path is the whole path from the pack's root: a part of it is no texture.
    for texture in ["particle/mine", "textures/particle"] {
        assert_eq!(
            drawn_with(texture, LoadOptions::default()),
            [error(
                "core/texture_not_found_worded",
                &path,
                "texture",
                texture
            )],
            "{texture}"
        );
    }
}

/// The frame knows the textures of the stack's packs; a texture of the game's own pack is
/// missing without a host and found when the host says the game has it (the
/// game's link pass registers its own files).
#[test]
fn a_texture_of_the_game_is_missing_unless_its_pack_is_on_the_stack_or_the_host_has_it() {
    let path = format!("{BRP}/texture");
    let vanilla = "textures/particle/particles";
    let missing = [error(
        "core/texture_not_found_worded",
        &path,
        "texture",
        vanilla,
    )];
    assert_eq!(drawn_with(vanilla, LoadOptions::default()), missing);
    assert_eq!(
        drawn_with(
            vanilla,
            hosted(&[("texture", "textures/particle/particles")])
        ),
        []
    );
}

/// A particle of a block or of an item is drawn from the atlas, which it names by the
/// atlas's resource name where another effect has a path.
#[test]
fn the_name_of_an_atlas_is_no_texture_path_and_no_finding() {
    for atlas in ["atlas.terrain", "atlas.items"] {
        assert_eq!(drawn_with(atlas, LoadOptions::default()), [], "{atlas}");
    }
    // Exactly the two names the renderers bind.
    let path = format!("{BRP}/texture");
    for other in ["atlas.Terrain", "atlas.blocks", "atlas"] {
        assert_eq!(
            drawn_with(other, LoadOptions::default()),
            [error(
                "core/texture_not_found_worded",
                &path,
                "texture",
                other
            )],
            "{other}"
        );
    }
}

#[test]
fn an_effect_without_a_texture_is_the_loads_finding_alone() {
    let text = format!(
        r#"{{"format_version": "1.10.0", "particle_effect": {{"description": {{"identifier": "demo:a", "basic_render_parameters": {{"material": "mine"}}}}, {}}}}}"#,
        components("")
    );
    assert_eq!(all_said(&linked(&text)), []);
}
