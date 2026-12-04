//! `Place` and `RootId`: the virtual locations loaders speak in.

use bedrock_addon_core::load::{Place, RootId};
use bedrock_addon_core::pack_identity::PackPath;

#[test]
fn memory_root_is_reserved_at_the_top_of_the_range() {
    assert_eq!(RootId::MEMORY, RootId(u32::MAX));
    assert!(RootId(0) < RootId::MEMORY);
}

#[test]
fn place_displays_as_root_and_path() {
    let place = Place {
        root: RootId(3),
        path: PackPath::from_static("blocks/ruby.json"),
    };
    assert_eq!(place.to_string(), "#3/blocks/ruby.json");
}

#[test]
fn a_root_place_displays_without_a_path() {
    let place = Place::root(RootId(3));
    assert!(place.path.is_root());
    assert_eq!(place.root, RootId(3));
    assert_eq!(place.to_string(), "#3");
}

#[test]
fn place_join_appends_below_the_path() {
    let pack = Place::root(RootId(7)).join(&PackPath::from_static("my_pack"));
    assert_eq!(pack.path.as_str(), "my_pack");
    let file = pack.join(&PackPath::from_static("blocks/ruby.json"));
    assert_eq!(file.root, RootId(7));
    assert_eq!(file.path.as_str(), "my_pack/blocks/ruby.json");
    assert_eq!(file.to_string(), "#7/my_pack/blocks/ruby.json");
    // Joining the empty path is the place itself.
    assert_eq!(file.join(&PackPath::ROOT), file);
}
