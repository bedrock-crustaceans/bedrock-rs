//! The path an attachable is written at when it has none of its own.

use bedrock_addon_core::document::Placed;
use bedrock_addon_core::id::AttachableId;
use bedrock_addon_family_attachable::Attachable;

use crate::common::*;

#[test]
fn the_default_path_is_the_identifier_with_its_colons_as_underscores() {
    for (identifier, path) in [
        ("demo:ghost", "attachables/demo_ghost.json"),
        ("ghost", "attachables/ghost.json"),
        ("a:b:c", "attachables/a_b_c.json"),
    ] {
        let attachable = Attachable::new(AttachableId::parse(identifier));
        assert_eq!(attachable.default_path().as_str(), path);
    }
}

/// The identifier need not be the file's name, and the default path follows the identifier:
/// a free key has no namespace folder.
#[test]
fn the_default_path_of_a_loaded_file_follows_its_identifier_not_its_name() {
    let text = fixture("vanilla/diamond_helmet.player.json");
    let document = loaded(attachable(&text, &cx()));
    assert_eq!(
        document.default_path().as_str(),
        "attachables/minecraft_diamond_helmet.player.json"
    );
}
