//! What a list's entries load: the texture files of the stack, which the lists do not decide.

use bedrock_addon::families::texture_file::TextureSource;

use crate::texture_list::common::{stack, stack2};

/// The image `file` of the pack at `stack_index`.
fn image(stack_index: usize, file: &str) -> TextureSource {
    TextureSource::Image {
        stack_index,
        file: file.to_owned(),
    }
}

#[test]
fn an_entry_outside_textures_loads_its_image() {
    let stack = stack("entry_outside_textures");
    assert_eq!(
        stack.texture_files().source("ui/foo"),
        Some(image(0, "ui/foo.png"))
    );
}

#[test]
fn a_texture_claimed_by_the_top_pack_loads_from_the_pack_that_has_it() {
    // The top pack lists `textures/x` without having it; the lower pack has the image.
    let stack = stack2("list_above_the_image");
    assert_eq!(
        stack.texture_files().source("textures/x"),
        Some(image(1, "textures/x.png"))
    );
}

#[test]
fn the_top_pack_s_image_loads_whatever_pack_claims_it() {
    // The top pack has `textures/x.png` and a list without it; the lower pack lists it.
    let stack = stack2("image_above_a_list");
    assert_eq!(
        stack.texture_files().source("textures/x"),
        Some(image(0, "textures/x.png"))
    );
}

#[test]
fn a_shipped_entry_with_an_extension_loads_the_image_it_names() {
    let stack = stack("vanilla_entries_with_extension");
    assert_eq!(
        stack.texture_files().source("textures/ui/RTX_Label.png"),
        Some(image(0, "textures/ui/RTX_Label.png"))
    );
}
