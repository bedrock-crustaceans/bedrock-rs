//! The list a pack's own images make (`TextureList::generate`).

use bedrock_addon_family_texture_list::TextureList;

use super::common::fixture_files;

/// Vanilla's tool writes the images in directory order, `textures/blocks/a` (there as a PNG and a
/// TGA) twice; this crate sorts them and writes each once.
#[test]
fn generate_lists_the_images_sorted_and_once() {
    let files = fixture_files("images_to_generate");
    assert_eq!(
        TextureList::generate(files.iter().map(|(path, _)| path.as_str())).unwrap(),
        "[\n  \"textures/blocks/a\",\n  \"textures/blocks/d\",\n  \"textures/blocks/f.b\",\n  \"textures/blocks/sub/e\"\n]\n"
    );
}

#[test]
fn generate_writes_nothing_without_an_image() {
    let files = fixture_files("no_image");
    assert_eq!(
        TextureList::generate(files.iter().map(|(path, _)| path.as_str())),
        None
    );
}
