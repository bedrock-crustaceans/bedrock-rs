//! Raw compounds (entities, palette entries, block entity data) and unknown tags are opaque to
//! the writer: what the value holds is what is written, also when the file's layout is kept.

use bedrock_addon_family_structure::history::v1::Structure;
use nbtx::Value;

use crate::common::{bytes, fixture, loads_v1};

/// `structure` comes last, so the file's tree is kept.
const KEPT: &str = r#"{
    format_version: 1,
    size: [1, 1, 1],
    structure_world_origin: [0, 0, 0],
    zz: "tool",
    structure: {
        block_indices: [[0], [-1]],
        entities: [{Health: 20s, identifier: "minecraft:pig"}],
        palette: {
            default: {
                block_palette: [{name: "minecraft:trapdoor", states: {open_bit: 1b}, version: 18168865}],
                block_position_data: {
                    "0": {
                        block_entity_data: {id: "Chest", Items: 3s},
                        tick_queue_data: [{tick_delay: 4, note: "t"}],
                        tag: 7s
                    }
                },
                note: "palette"
            }
        },
        author: "demo"
    }
}"#;

fn kept() -> Structure {
    loads_v1(&bytes(KEPT))
}

#[track_caller]
fn round_trips(structure: &Structure) {
    let again = loads_v1(&structure.to_bytes().expect("writes"));
    assert_eq!(again, *structure);
}

#[test]
fn the_fixture_itself_is_written_back_byte_for_byte() {
    assert_eq!(kept().to_bytes().unwrap(), bytes(KEPT));
}

#[test]
fn an_entity_tag_set_to_int_0_is_written_as_int_0() {
    let mut structure = kept();
    structure.structure.entities[0].insert("Health".into(), Value::Int(0));
    round_trips(&structure);
}

#[test]
fn a_palette_entry_state_set_to_int_0_is_written_as_int_0() {
    let mut structure = kept();
    let entry = &mut structure.structure.palette["default"].block_palette[0];
    let Some(Value::Compound(states)) = entry.get_mut(b"states".as_slice()) else {
        panic!("states");
    };
    states.insert("open_bit".into(), Value::Int(0));
    round_trips(&structure);
}

#[test]
fn a_block_entity_tag_set_to_int_0_is_written_as_int_0() {
    let mut structure = kept();
    let data = structure.structure.palette["default"]
        .block_position_data
        .get_mut(&0)
        .unwrap();
    data.block_entity_data
        .as_mut()
        .unwrap()
        .insert("Items".into(), Value::Int(0));
    round_trips(&structure);
}

#[test]
fn an_unknown_tag_set_to_int_0_is_written_as_int_0_at_every_level() {
    let mut structure = kept();
    structure.extra.insert("zz".into(), Value::Int(0));
    round_trips(&structure);
    let mut structure = kept();
    structure
        .structure
        .extra
        .insert("author".into(), Value::Int(0));
    round_trips(&structure);
    let mut structure = kept();
    structure.structure.palette["default"]
        .extra
        .insert("note".into(), Value::Int(0));
    round_trips(&structure);
    let mut structure = kept();
    let data = structure.structure.palette["default"]
        .block_position_data
        .get_mut(&0)
        .unwrap();
    data.extra.insert("tag".into(), Value::Int(0));
    data.tick_queue_data.as_mut().unwrap()[0]
        .extra
        .insert("note".into(), Value::Int(0));
    round_trips(&structure);
}

#[test]
fn a_tag_order_changed_inside_a_raw_compound_is_written_as_held() {
    let mut structure = kept();
    structure.structure.entities[0].swap_indices(0, 1);
    let written = structure.to_bytes().unwrap();
    let again = loads_v1(&written);
    let names: Vec<String> = again.structure.entities[0]
        .keys()
        .map(|name| String::from_utf8_lossy(name).into_owned())
        .collect();
    assert_eq!(names, ["identifier", "Health"]);
    let mut structure = kept();
    let palette = &mut structure.structure.palette["default"];
    palette.block_palette[0].swap_indices(0, 2);
    palette
        .block_position_data
        .get_mut(&0)
        .unwrap()
        .block_entity_data
        .as_mut()
        .unwrap()
        .swap_indices(0, 1);
    let again = loads_v1(&structure.to_bytes().unwrap());
    let palette = &again.structure.palette["default"];
    let names = |compound: &nbtx::Compound| -> Vec<String> {
        compound
            .keys()
            .map(|name| String::from_utf8_lossy(name).into_owned())
            .collect()
    };
    assert_eq!(
        names(&palette.block_palette[0]),
        ["version", "states", "name"]
    );
    assert_eq!(
        names(
            palette.block_position_data[&0]
                .block_entity_data
                .as_ref()
                .unwrap()
        ),
        ["Items", "id"]
    );
}

#[test]
fn any_edit_inside_a_raw_compound_of_a_capture_survives_the_round_trip() {
    // Every tag of the palette entry, replaced by each of a spread of values, must come back as set.
    let original = loads_v1(&fixture("capture_tick_block_structure"));
    let names: Vec<Vec<u8>> = original.structure.palette["default"].block_palette[0]
        .keys()
        .map(|name| name.to_vec())
        .collect();
    assert_eq!(names.len(), 3, "name, states, version");
    let replacements = [
        Value::Int(0),
        Value::Int(7),
        Value::Byte(0),
        Value::Short(0),
        Value::Long(0),
        Value::String("x".into()),
        Value::Compound(nbtx::Compound::new()),
        Value::IntArray(vec![0]),
    ];
    for name in &names {
        for replacement in &replacements {
            let mut structure = original.clone();
            structure.structure.palette["default"].block_palette[0]
                .insert(name.as_slice().into(), replacement.clone());
            let again = loads_v1(&structure.to_bytes().expect("writes"));
            assert_eq!(
                again,
                structure,
                "{} := {replacement:?}",
                String::from_utf8_lossy(name)
            );
            assert_eq!(
                again.structure.palette["default"].block_palette[0]
                    .get(name.as_slice())
                    .map(Value::discriminant),
                Some(replacement.discriminant())
            );
        }
    }
    let mut structure = original.clone();
    let entry = &mut structure.structure.palette["default"].block_palette[0];
    entry.insert("added".into(), Value::Int(0));
    entry.shift_remove(b"states".as_slice());
    round_trips(&structure);
}

#[test]
fn the_formats_own_integers_keep_a_file_tag_that_reads_as_their_value() {
    // `size`, `structure_world_origin`, the index layers and `tick_delay` read a tag of another
    // type as 0: it is kept while the value is still 0, and replaced once the value is set.
    let input = bytes(
        r#"{format_version: 1, size: [0s, 0s, 0s], structure_world_origin: [1b, 2b, 3b], structure: {block_indices: [[], []], entities: [], palette: {default: {block_palette: [], block_position_data: {"0": {tick_queue_data: [{tick_delay: "soon"}]}}}}}}"#,
    );
    let structure = loads_v1(&input);
    assert_eq!(structure.structure_world_origin, [0, 0, 0]);
    assert_eq!(structure.to_bytes().unwrap(), input);
    let mut changed = structure.clone();
    changed.structure_world_origin = [0, 5, 0];
    changed.structure.palette["default"]
        .block_position_data
        .get_mut(&0)
        .unwrap()
        .tick_queue_data
        .as_mut()
        .unwrap()[0]
        .tick_delay = Some(9);
    round_trips(&changed);
}
