//! Unit tests of what the public API cannot see: when a loaded structure keeps its file's tree.

use bedrock_addon_core::load::LoadContext;

use super::history::{StructureHistory, read_history};

/// The layout of the structure of `bytes`, which must load, as written (format 1 for vanilla's
/// captures).
fn load(bytes: &[u8]) -> super::Layout {
    match read_history(bytes, &LoadContext::detached()).expect("the structure loads") {
        StructureHistory::V1(structure) => structure.layout,
        StructureHistory::V2(structure) => structure.layout,
    }
}

#[test]
fn a_file_in_vanillas_layout_keeps_no_tree() {
    for bytes in [
        &include_bytes!("../tests/fixtures/capture_sulfur_spring_small_1.mcstructure")[..],
        &include_bytes!("../tests/fixtures/capture_processors_test.mcstructure")[..],
        &include_bytes!("../tests/fixtures/capture_hoglin.mcstructure")[..],
    ] {
        let layout = load(bytes);
        assert!(layout.source.is_none());
        assert!(layout.trailing.is_empty());
    }
}

#[test]
fn a_file_in_another_layout_keeps_its_tree() {
    // Tags out of `std::map` order and an empty entity list of Compound tags.
    let layout = load(include_bytes!(
        "../tests/fixtures/capture_tick_block_structure.mcstructure"
    ));
    assert!(layout.source.is_some());
}

#[test]
fn a_rejected_copy_in_a_subpack_is_keyed_without_its_folder() {
    use bedrock_addon_core::pack_identity::PackPath;
    let key = PackPath::from_static("structures/house.mcstructure");
    let keyed = |path: &'static str| crate::keyed(&PackPath::from_static(path), &key);
    assert!(keyed("structures/house.mcstructure"));
    assert!(keyed("subpacks/high/structures/house.mcstructure"));
    assert!(!keyed("subpacks/highstructures/house.mcstructure"));
    assert!(!keyed("other/structures/house.mcstructure"));
    assert!(!keyed("structures/mystructure/house.mcstructure"));
}
