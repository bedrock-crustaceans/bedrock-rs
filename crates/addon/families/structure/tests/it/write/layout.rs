//! The written shape: a structure built in code is written in the layout `/structure save`
//! writes; a changed structure read from a file keeps the file's layout (tag order, list tags,
//! integer widths) wherever its values still match the file.

use bedrock_addon_family_structure::history::v1;
use bedrock_addon_family_structure::{
    BlockPositionData, Layout, Palette, Structure, TickQueueEntry,
};
use nbtx::{Value, ValueList};

use super::exact_v1;
use crate::common::{bytes, document, fixture, loads, loads_v1, loads_v2};

/// The tag names of the root compound of `written`, in order.
fn root_tags(written: &[u8]) -> Vec<String> {
    let Value::Compound(root) = nbtx::from_le_bytes::<Value>(&mut &written[..]).unwrap() else {
        panic!("a compound");
    };
    root.keys()
        .map(|name| String::from_utf8_lossy(name).into_owned())
        .collect()
}

#[test]
fn a_structure_built_in_code_is_written_in_vanillas_layout() {
    // `format_2_1x1x1` is in the layout `/structure save` writes: tags by name, empty lists of End.
    let loaded = loads_v2(&fixture("format_2_1x1x1"));
    let built = Structure {
        layout: Layout::default(),
        ..loaded.clone()
    };
    assert_eq!(built.to_bytes().unwrap(), fixture("format_2_1x1x1"));
}

#[test]
fn a_structure_built_in_code_is_written_tag_by_name_with_empty_lists_of_end() {
    // Empty entities and block palette are lists of End tags; format 2 has one IntArray layer.
    assert_eq!(
        Structure::new([0, 0, 0]).to_bytes().unwrap(),
        bytes(
            "{format_version: 2, size: [0, 0, 0], structure: {block_indices: [[I;]], entities: [], palette: {}}, structure_world_origin: [0, 0, 0]}"
        )
    );
}

#[test]
fn unknown_tags_of_a_built_structure_sort_among_the_known_ones_at_every_level() {
    // A tick's unknown tags included.
    let extra = |name: &str| nbtx::Compound::from_iter([(name.into(), Value::Byte(1))]);
    let mut structure = Structure::new([0, 0, 0]);
    structure.neighbor_aware_block_upgrade_version = Some(1);
    structure.extra = extra("a_root");
    structure.structure.extra = extra("zz_body");
    structure.structure.palette.insert(
        "default".to_owned(),
        Palette {
            block_position_data: [
                (
                    10,
                    BlockPositionData {
                        tick_queue_data: Some(vec![TickQueueEntry {
                            tick_delay: Some(3),
                            extra: extra("zeta"),
                        }]),
                        extra: extra("a_position"),
                        ..BlockPositionData::default()
                    },
                ),
                (2, BlockPositionData::default()),
            ]
            .into(),
            extra: extra("a_palette"),
            ..Palette::default()
        },
    );
    structure
        .structure
        .palette
        .insert("alpha".to_owned(), Palette::default());
    assert_eq!(
        structure.to_bytes().unwrap(),
        bytes(
            r#"{a_root: 1b, format_version: 2, neighbor_aware_block_upgrade_version: 1, size: [0, 0, 0], structure: {block_indices: [[I;]], entities: [], palette: {alpha: {block_palette: [], block_position_data: {}}, default: {a_palette: 1b, block_palette: [], block_position_data: {"10": {a_position: 1b, tick_queue_data: [{tick_delay: 3, zeta: 1b}]}, "2": {}}}}, zz_body: 1b}, structure_world_origin: [0, 0, 0]}"#
        )
    );
}

#[test]
fn a_changed_structure_keeps_the_files_layout_elsewhere() {
    // `tick_block_structure` has `structure_world_origin` before `structure` and an empty
    // entity list of Compound tags; both survive a change of the size and an index.
    let mut structure = loads_v1(&fixture("capture_tick_block_structure"));
    structure.structure_world_origin = [4, 5, 6];
    structure.structure.block_indices[1][0] = 0;
    let written = structure.to_bytes().unwrap();
    let again = loads_v1(&written);
    assert_eq!(again, structure);
    let expected = bytes(
        r#"{format_version: 1, size: [1, 1, 1], structure_world_origin: [4, 5, 6], structure: {block_indices: [[0], [0]], entities: [], palette: {default: {block_palette: [{name: "structuretest:tick_block", states: {}, version: 18100737}], block_position_data: {}}}}}"#,
    );
    // Same length: only values changed; the entity list keeps its Compound tag (byte 10).
    assert_eq!(written.len(), expected.len());
    let entities = written
        .windows(8)
        .position(|w| w == b"entities")
        .expect("entities");
    assert_eq!(written[entities + 8], 10, "the empty list keeps its tag");
}

/// The `tick_block_structure` capture, which keeps its own tag order (`structure` last), with
/// a `neighbor_aware_block_upgrade_version` and a palette `extra` added, read back from what it
/// writes.
fn capture_with_added_tags() -> (v1::Structure, Vec<u8>) {
    let mut structure = loads_v1(&fixture("capture_tick_block_structure"));
    structure.neighbor_aware_block_upgrade_version = Some(1);
    structure
        .structure
        .palette
        .insert("extra".to_owned(), Palette::default());
    let written = structure.to_bytes().unwrap();
    let again = loads_v1(&written);
    assert_eq!(again, structure);
    (again, written)
}

#[test]
fn a_tag_added_to_a_kept_layout_follows_the_files_tags() {
    let (_, written) = capture_with_added_tags();
    // The file's tags in the file's order, then the new one.
    assert_eq!(
        root_tags(&written),
        [
            "format_version",
            "size",
            "structure_world_origin",
            "structure",
            "neighbor_aware_block_upgrade_version"
        ]
    );
}

#[test]
fn an_upgraded_structure_is_written_at_format_2_in_the_files_tag_order() {
    // `tick_block_structure` is format 1 with `structure` last: the upgrade carries the layout.
    let upgraded = loads(&fixture("capture_tick_block_structure")).into_value();
    let written = upgraded.to_bytes().unwrap();
    assert_eq!(
        root_tags(&written),
        [
            "format_version",
            "size",
            "structure_world_origin",
            "structure"
        ]
    );
    assert_eq!(loads_v2(&written), upgraded);
}

#[test]
fn tags_added_to_a_kept_layout_and_removed_again_give_the_file_back() {
    let (mut restored, _) = capture_with_added_tags();
    restored.neighbor_aware_block_upgrade_version = None;
    restored.structure.palette.shift_remove("extra");
    assert_eq!(
        restored.to_bytes().unwrap(),
        fixture("capture_tick_block_structure")
    );
}

#[test]
fn a_tag_removed_early_in_a_kept_layout_leaves_the_later_tags_in_file_order() {
    let mut structure = loads_v1(&bytes(
        r"{zz: 1b, structure_world_origin: [0, 0, 0], size: [0, 0, 0], format_version: 1, structure: {block_indices: [[], []], entities: [], palette: {}}}",
    ));
    structure.extra.clear();
    let written = structure.to_bytes().unwrap();
    assert_eq!(
        written,
        bytes(
            r"{structure_world_origin: [0, 0, 0], size: [0, 0, 0], format_version: 1, structure: {block_indices: [[], []], entities: [], palette: {}}}"
        )
    );
}

#[test]
fn integer_widths_survive_while_their_value_is_unchanged() {
    // `indices_of_shorts` writes its indices as Shorts (read as 0); unchanged, they stay Shorts; set to 1, the
    // layer becomes Ints.
    let input = fixture("indices_of_shorts");
    let mut structure = exact_v1("indices_of_shorts", &input);
    structure.structure.block_indices[0][0] = 1;
    let again = loads_v1(&structure.to_bytes().unwrap());
    assert_eq!(again.structure.block_indices, [vec![1], vec![0]]);
}

#[test]
fn a_list_changed_in_one_place_falls_back_to_ints() {
    // Layers written as Shorts (read as 0): one index set, so the layer cannot stay Shorts.
    let mut structure = loads_v1(&bytes(&document(
        "size: [1, 1, 2], structure_world_origin: [0, 0, 0]",
        "block_indices: [[3s, 4s], [5s, 6s]], entities: [], palette: {}",
    )));
    structure.structure.block_indices[0][1] = 9;
    let written = structure.to_bytes().unwrap();
    let again = loads_v1(&written);
    assert_eq!(again.structure.block_indices, [vec![0, 9], vec![0, 0]]);
    // The untouched layer is still the file's Shorts.
    let Value::Compound(root) = nbtx::from_le_bytes::<Value>(&mut written.as_slice()).unwrap()
    else {
        panic!("a compound");
    };
    let Some(Value::Compound(body)) = root.get(b"structure".as_slice()) else {
        panic!("structure");
    };
    assert_eq!(
        body.get(b"block_indices".as_slice()),
        Some(&Value::List(ValueList::List(vec![
            ValueList::Int(vec![0, 9]),
            ValueList::Short(vec![5, 6]),
        ])))
    );
}

#[test]
fn a_list_of_another_length_is_written_new() {
    let mut structure = loads_v1(&fixture("indices_of_shorts"));
    structure.size = [1, 1, 2];
    structure.structure.block_indices = [vec![0, 0], vec![-1, -1]];
    let again = loads_v1(&structure.to_bytes().unwrap());
    assert_eq!(again, structure);
}
