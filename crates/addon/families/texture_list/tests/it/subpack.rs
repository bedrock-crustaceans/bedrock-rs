//! What the client does with a pack's list and its active subpack's (`TextureList::mode`),
//! each list read on its own.

use bedrock_addon_family_texture_list::{TextureList, TextureListMode, TextureListRoot};

use super::common::{base_and_subpack, list};

#[test]
fn the_subpack_s_entries_are_appended_to_the_pack_s() {
    let ((base, _), (subpack, _)) = base_and_subpack("subpack_beside_a_list");
    assert_eq!(
        base.mode(Some(&subpack)),
        list(&["textures/a", "textures/b"])
    );
}

#[test]
fn a_subpack_list_that_contributes_nothing_leaves_the_pack_s_list() {
    let ((base, _), _) = base_and_subpack("subpack_beside_a_list");
    assert_eq!(
        base.mode(Some(&TextureList::default())),
        list(&["textures/a"])
    );
    assert_eq!(base.mode(None), list(&["textures/a"]));
}

#[test]
fn a_subpack_list_replaces_a_scalar_root() {
    let ((base, _), (subpack, _)) = base_and_subpack("subpack_beside_a_scalar_root");
    assert_eq!(base.mode(Some(&subpack)), list(&["textures/b"]));
}

#[test]
fn a_subpack_list_drops_the_entries_of_an_object_root() {
    let ((base, _), (subpack, _)) = base_and_subpack("subpack_beside_an_object_root");
    assert_eq!(base.entries, ["textures/a", "textures/c"]);
    assert_eq!(base.mode(Some(&subpack)), list(&["textures/b"]));
}

#[test]
fn a_subpack_s_list_alone_is_the_list() {
    let ((base, _), (subpack, _)) = base_and_subpack("subpack_list_only");
    assert_eq!(base.root, TextureListRoot::Missing);
    assert_eq!(base.mode(Some(&subpack)), list(&["textures/b"]));
    assert_eq!(base.mode(None), TextureListMode::Scan);
}
