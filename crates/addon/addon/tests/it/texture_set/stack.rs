//! Which file the client loads for a texture path across the packs of a stack, and where a
//! layer's image is looked up.

use bedrock_addon::diagnostic::Severity::Info;
use bedrock_addon::families::texture_file::{ImageFormat, TextureSource};
use bedrock_addon::families::texture_set::{LayerKind, LayerValue, Rgba, TextureName};
use bedrock_addon::id::TexturePath;

use crate::texture_set::common::{finding, rendered};
use crate::texture_set::{STONE, STONE_SET, file, findings, rejected, set, stack};

const PNG: &str = "textures/blocks/stone.png";

fn name(text: &str) -> LayerValue<Rgba> {
    LayerValue::Texture(TextureName(text.to_owned()))
}

#[test]
fn a_texture_set_loads_with_its_image() {
    let stack = stack("set_and_image");
    let file = file(&stack, STONE);
    assert_eq!(file.stack_index, 0);
    assert_eq!(file.pack.index(), Some(0));
    let document = file.set.expect("the set");
    assert_eq!(document.color, Some(name("stone")));
    assert_eq!(document.origin().path.as_str(), STONE_SET);
    // The colour's image is the layer's, in the set's pack.
    let image = file.image.expect("the colour image");
    assert_eq!(image.key, PNG);
    assert_eq!(image.path.as_str(), PNG);
    assert_eq!(image.format, Some(ImageFormat::Png));
    assert_eq!(findings(&stack), []);
}

// The client asserts on an empty set file and shows the missing texture; the image beside the
// set is no fallback.
#[test]
fn an_empty_set_file_shows_the_missing_texture_and_not_the_image_beside_it() {
    let stack = crate::texture_set::common::one_pack_stack("empty_file");
    let rejected = crate::texture_set::missing(&stack, STONE);
    assert_eq!(
        rendered(rejected.diagnostics.iter()),
        [finding(
            "texture_set/set_empty",
            Info,
            "",
            "load function reported OK, but storage is empty - is the file empty? Something went wrong."
        )]
    );
    assert_eq!(file(&stack, STONE).stack_index, 0);
}

#[test]
fn an_image_alone_is_an_implicit_set() {
    let stack = stack("image_alone");
    let file = file(&stack, STONE);
    assert!(file.set.is_none() && file.rejected.is_none());
    assert!(!file.is_missing());
    assert_eq!(file.image.expect("the image").key, PNG);
    assert_eq!(stack.texture_sets().sets().count(), 0);
}

#[test]
fn an_image_in_a_higher_pack_wins_over_a_set_below() {
    let stack = stack("image_above_set");
    let file = file(&stack, STONE);
    assert_eq!(file.stack_index, 0);
    assert!(file.set.is_none());
    assert_eq!(file.image.expect("the image").key, PNG);
}

/// The lower pack's set is loaded and listed, and not what the client uses.
#[test]
fn a_set_below_a_higher_image_is_listed() {
    let stack = stack("image_above_set");
    let listed: Vec<_> = stack.texture_sets().sets().collect();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].0, STONE);
    assert_eq!(listed[0].1.origin().pack.index(), Some(1));
}

#[test]
fn a_set_in_a_higher_pack_wins_over_an_image_below() {
    let stack = stack("set_above_image");
    let file = file(&stack, STONE);
    assert_eq!(file.stack_index, 0);
    assert!(file.set.is_some());
}

#[test]
fn in_one_pack_the_set_wins_the_tie_with_its_image() {
    let stack = stack("set_and_image");
    assert!(file(&stack, STONE).set.is_some());
    assert_eq!(
        stack.texture_files().source(STONE),
        Some(TextureSource::TextureSet { stack_index: 0 })
    );
}

#[test]
fn sets_of_two_packs_are_never_merged() {
    let stack = stack("set_in_both_packs");
    let document = set(&stack, STONE);
    assert_eq!(document.origin().pack.index(), Some(0));
    assert_eq!(
        document.uniform(LayerKind::Color),
        Some(Rgba {
            r: 1.0,
            g: 2.0,
            b: 3.0,
            a: 4.0
        })
    );
}

/// Ours reads the lower copy too (the load is eager); it is listed and never used.
#[test]
fn the_set_of_a_lower_pack_is_listed_beside_the_winner() {
    let stack = stack("set_in_both_packs");
    assert_eq!(stack.texture_sets().sets().count(), 2);
}

#[test]
fn a_layer_s_image_is_the_one_in_the_set_s_own_pack() {
    let stack = stack("layer_image_in_both_packs");
    let file = file(&stack, STONE);
    assert_eq!(file.stack_index, 1, "the set is the lower pack's");
    let images = stack.layer_images();
    assert_eq!(images.len(), 1);
    assert_eq!(images[0].layer, LayerKind::Mer);
    assert_eq!(images[0].pack.index(), Some(1));
    assert_eq!(images[0].image.key, "textures/blocks/stone_mer.png");
    assert_eq!(findings(&stack), []);
}

#[test]
fn an_image_only_another_pack_has_does_not_serve_the_layer() {
    let set = br#"{ "format_version": "1.21.30", "minecraft:texture_set": { "color": [1, 2, 3, 4], "normal": "stone_n" } }"#;
    let top: &[(&str, &[u8])] = &[(STONE_SET, set)];
    let below: &[(&str, &[u8])] = &[("textures/blocks/stone_n.png", b"")];
    // The image is in the pack below the set's, and then in the pack above it.
    for packs in [[top, below], [below, top]] {
        let stack = crate::texture_set::common::stack_of_files(&packs);
        assert_eq!(rejected(&stack, STONE), [no_image("normal")]);
        assert!(stack.layer_images().is_empty());
    }
}

// The game looks an image up under its `BackwardsCompatTextureGroup` name when it can; the group
// is client data we do not have, so our `getBackCompatResourceLocation` is the identity. A
// texture path finds the image at that very path, and an image under any other name is not a
// stand-in.
#[test]
fn a_texture_path_is_looked_up_as_written_without_a_back_compat_name() {
    let pack: &[(&str, &[u8])] = &[
        ("textures/blocks/planks_oak.png", b""),
        ("textures/blocks/planks.png", b""),
    ];
    let stack = crate::texture_set::common::stack_of_files(&[pack]);
    let image = file(&stack, "textures/blocks/planks_oak")
        .image
        .expect("the image at the path");
    assert_eq!(image.key, "textures/blocks/planks_oak.png");
    // No pack has the path of the other image's old name, and nothing is looked up under it.
    let old = TexturePath::parse("textures/blocks/planks_old".to_owned());
    assert!(stack.resolve_texture(&old).is_none());
}

#[test]
fn tga_comes_before_png_and_jpg() {
    let stack = stack("three_extensions");
    let image = file(&stack, STONE).image.expect("the colour image");
    assert_eq!(image.key, "textures/blocks/stone.tga");
    assert_eq!(image.format, Some(ImageFormat::Tga));
}

#[test]
fn a_layer_name_with_an_extension_is_that_file() {
    let stack = stack("names_with_extensions");
    let grass = file(&stack, "textures/blocks/grass");
    assert_eq!(grass.image.expect("grass").key, "textures/blocks/grass.tga");
    let checker = file(&stack, "textures/blocks/checker");
    let image = checker.image.expect("checkerboard");
    assert_eq!(image.key, "textures/blocks/checkerboard.ktx");
    assert_eq!(image.format, Some(ImageFormat::Ktx));
    assert_eq!(findings(&stack), []);
}

/// The finding of a layer whose image is not in the set's own pack, at layer `key`.
fn no_image(key: &str) -> super::Rendered {
    // `_addImageToLayer` logs it with `_contentLog(true, 1, 32)`, an information;
    // the set is still not loaded.
    finding(
        "texture_set/set_no_image",
        Info,
        &format!("minecraft:texture_set/{key}"),
        "Specified image could not be found",
    )
}

// The game logs an information without the path and replaces the whole texture by the missing
// texture; we refuse the set with the finding at the layer.
#[test]
fn a_missing_layer_image_fails_the_whole_set() {
    let stack = stack("missing_normal_image");
    assert_eq!(rejected(&stack, STONE), [no_image("normal")]);
    assert_eq!(stack.texture_sets().sets().count(), 0);
    assert_eq!(stack.texture_sets().rejected_sets().count(), 1);
}

#[test]
fn a_layer_name_with_a_folder_is_joined_as_written() {
    let stack = stack("layer_in_a_subfolder");
    let image = file(&stack, STONE).image.expect("the colour image");
    assert_eq!(image.key, "textures/blocks/sub/stone.png");
    assert_eq!(findings(&stack), []);
}

// The game logs nothing on the `ResourceLocation` path: the reference's own family reports the
// miss (here the terrain atlas), and the resolver has no file.
#[test]
fn a_path_no_pack_has_resolves_to_nothing() {
    let atlas: &[(&str, &[u8])] = &[(
        "textures/terrain_texture.json",
        br#"{ "texture_name": "atlas.terrain", "texture_data": { "nothing": { "textures": "textures/blocks/nothing" } } }"#,
    )];
    let stack = crate::texture_set::common::stack_of_files(&[atlas]);
    let path = TexturePath::parse("textures/blocks/nothing");
    assert!(stack.resolve_texture(&path).is_none());
    let found = findings(&stack);
    assert_eq!(found.len(), 1, "{found:?}");
    // The atlas's finding, an information.
    assert_eq!(
        (found[0].0, found[0].1, found[0].2.as_str()),
        (
            "core/texture_not_found",
            Info,
            "texture_data/nothing/textures"
        )
    );
}

#[test]
fn a_missing_colour_image_fails_the_set() {
    let stack = stack("missing_color_image");
    assert_eq!(rejected(&stack, STONE), [no_image("color")]);
}

// `getFileTypeExtensions(1)`: the path as written is tried before any image extension.
#[test]
fn a_path_that_names_a_file_is_that_file_before_any_extension_is_tried() {
    let files: &[(&str, &[u8])] = &[
        ("textures/x.png", b""),
        ("textures/x.png.tga", b""),
        ("textures/y.ktx", b""),
        ("textures/y.ktx.png", b""),
        ("textures/y.ktx.tga", b""),
    ];
    let stack = crate::texture_set::common::stack_of_files(&[files]);
    for (path, key, format) in [
        ("textures/x.png", "textures/x.png", ImageFormat::Png),
        ("textures/y.ktx", "textures/y.ktx", ImageFormat::Ktx),
        // Without the verbatim file the extensions follow in their order.
        ("textures/x", "textures/x.png", ImageFormat::Png),
    ] {
        let image = file(&stack, path).image.expect("the image");
        assert_eq!(image.key, key, "{path}");
        assert_eq!(image.format, Some(format), "{path}");
        assert_eq!(
            stack.texture_files().source(path),
            Some(TextureSource::Image {
                stack_index: 0,
                file: key.to_owned()
            }),
            "{path}"
        );
    }
}
