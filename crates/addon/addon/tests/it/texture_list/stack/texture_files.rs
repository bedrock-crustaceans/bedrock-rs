//! What a list's entries load: the texture files of the stack, which the lists do not decide.

use bedrock_addon::families::texture_file::TextureSource;

use crate::texture_list::common::{stack, stack_of_files, stack2};

/// The image `file` of the pack at `stack_index`.
fn image(stack_index: usize, file: &str) -> TextureSource {
    TextureSource::Image {
        stack_index,
        file: file.to_owned(),
    }
}

#[test]
fn an_entry_with_an_extension_loads_the_image_it_names() {
    let stack = stack("entry_with_extension");
    assert_eq!(
        stack.texture_files().source("textures/blocks/a.png"),
        Some(image(0, "textures/blocks/a.png"))
    );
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
fn a_stale_entry_loads_nothing() {
    let stack = stack("stale_entry");
    assert_eq!(stack.texture_files().source("textures/blocks/gone"), None);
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

#[test]
fn a_texture_set_wins_a_tie_with_its_image() {
    let stack = stack("texture_set_entry");
    assert_eq!(
        stack.texture_files().source("textures/blocks/stone"),
        Some(TextureSource::TextureSet { stack_index: 0 })
    );
}

#[test]
fn the_top_pack_s_texture_wins_whether_image_or_texture_set() {
    let top: &[(&str, &[u8])] = &[("textures/s.png", b"")];
    let bottom: &[(&str, &[u8])] = &[("textures/s.texture_set.json", b"{}")];
    let stack = stack_of_files(&[top, bottom]);
    assert_eq!(
        stack.texture_files().source("textures/s"),
        Some(image(0, "textures/s.png"))
    );
    let stack = stack_of_files(&[bottom, top]);
    assert_eq!(
        stack.texture_files().source("textures/s"),
        Some(TextureSource::TextureSet { stack_index: 0 })
    );
}
