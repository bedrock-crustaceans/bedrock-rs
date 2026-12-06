//! Reading a `.mcstructure` file into the typed value: what an accepted file reads as, the
//! values a tag of another type reads as, and the tags kept as written.

use bedrock_addon_family_structure::{BlockIndices, Contents, Layout, Palette, Structure};
use indexmap::IndexMap;
use nbtx::Value;

use super::common::{
    ROOT, block, bytes, document, empty_lists_of_other_tags, fixture, loads, positions,
    with_palette,
};

#[test]
fn a_format_1_export_reads_as_its_upgraded_value() {
    let document = loads(&fixture("vanilla_1x1x1"));
    let expected = Structure {
        neighbor_aware_block_upgrade_version: None,
        size: [1, 1, 1],
        structure_world_origin: [12, 64, -7],
        structure: Contents {
            block_indices: BlockIndices {
                primary: vec![0],
                secondary: None,
            },
            entities: Vec::new(),
            palette: IndexMap::from_iter([(
                "default".to_owned(),
                Palette {
                    block_palette: vec![block("minecraft:stone", 18_168_865)],
                    ..Palette::default()
                },
            )]),
            extra: nbtx::Compound::new(),
        },
        extra: nbtx::Compound::new(),
        layout: Layout::default(),
    };
    assert_eq!(*document.value(), expected);
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
}

#[test]
fn the_captures_hold_what_vanilla_wrote() {
    let jigsaw = loads(&fixture("capture_processors_test")).into_value();
    assert_eq!(jigsaw.size, [1, 3, 1]);
    assert_eq!(
        jigsaw.structure.block_indices,
        BlockIndices {
            primary: vec![0, 1, 2],
            secondary: None,
        }
    );
    let default = &jigsaw.structure.palette["default"];
    assert_eq!(default.block_palette.len(), 3);
    let entity = default.block_position_data[&0]
        .block_entity_data
        .as_ref()
        .unwrap();
    assert_eq!(
        entity.get(b"id".as_slice()),
        Some(&Value::String("JigsawBlock".into()))
    );
    let hoglin = loads(&fixture("capture_hoglin")).into_value();
    assert_eq!(hoglin.structure.entities.len(), 1);
    assert_eq!(
        hoglin.structure.entities[0].get(b"identifier".as_slice()),
        Some(&Value::String("minecraft:hoglin".into()))
    );
}

#[test]
fn a_negative_world_origin_loads() {
    let document = loads(&fixture("world_origin_negative"));
    assert_eq!(document.structure_world_origin, [-5, -64, 3]);
}

#[test]
fn size_elements_of_another_type_read_as_0() {
    // `ListTag::getInt` reads a Short as 0: a 0x0x0 box.
    let document = loads(&bytes(
        "{format_version: 1, size: [1s, 1s, 1s], structure_world_origin: [0, 0, 0], structure: {block_indices: [[], []], entities: [], palette: {}}}",
    ));
    assert_eq!(document.size, [0, 0, 0]);
}

#[test]
fn indices_of_another_type_read_as_0() {
    let document = loads(&fixture("indices_of_shorts"));
    assert_eq!(
        document.structure.block_indices,
        BlockIndices {
            primary: vec![0],
            secondary: Some(vec![0]),
        }
    );
}

#[test]
fn an_empty_palette_compound_loads_without_palettes() {
    let document = loads(&fixture("palette_empty"));
    assert!(document.structure.palette.is_empty());
}

#[test]
fn an_empty_entity_list_loads() {
    // An empty list of Compound tags is in the `tick_block_structure` capture (write.rs).
    let document = loads(&with_palette(
        "block_palette: [], block_position_data: {}",
        "[]",
    ));
    assert!(document.structure.entities.is_empty());
}

#[test]
fn an_empty_list_of_any_tag_holds_no_compounds() {
    let document = loads(&empty_lists_of_other_tags());
    assert!(document.structure.entities.is_empty());
    assert!(
        document.structure.palette["default"]
            .block_palette
            .is_empty()
    );
}

#[test]
fn bytes_after_the_root_compound_are_ignored() {
    let mut input = bytes(
        r"{format_version: 1, size: [1, 1, 1], structure_world_origin: [0, 0, 0], structure: {block_indices: [[0], [-1]], entities: [], palette: {}}}",
    );
    input.extend_from_slice(b"trailing");
    assert_eq!(loads(&input).size, [1, 1, 1]);
}

#[test]
fn palettes_keep_the_file_order() {
    let document = loads(&bytes(&document(
        ROOT,
        "block_indices: [[0], [-1]], entities: [], palette: {zeta: {block_palette: [], block_position_data: {}}, alpha: {block_palette: [], block_position_data: {}}}",
    )));
    let names: Vec<&str> = document
        .structure
        .palette
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(names, ["zeta", "alpha"]);
}

#[test]
fn block_position_keys_are_whole_decimal_i32s() {
    // The key as Rust reads an `i32` (a sign allowed, nothing else around the digits).
    for (key, index) in [
        ("\"0\"", 0),
        ("\"-1\"", -1),
        ("\"+5\"", 5),
        ("\"007\"", 7),
        ("\"2147483647\"", i32::MAX),
        ("\"-2147483648\"", i32::MIN),
    ] {
        let document = loads(&positions(&format!("{key}: {{}}")));
        let keys: Vec<i32> = document.structure.palette["default"]
            .block_position_data
            .keys()
            .copied()
            .collect();
        assert_eq!(keys, [index], "{key}");
    }
}

#[test]
fn two_spellings_of_one_block_position_keep_the_later_in_name_order() {
    // Vanilla walks its sorted map: "07" before "7"; the later entry replaces the earlier.
    let document = loads(&positions(
        r#""7": {tick_queue_data: [{tick_delay: 2}]}, "07": {tick_queue_data: [{tick_delay: 1}]}"#,
    ));
    let data = &document.structure.palette["default"].block_position_data;
    assert_eq!(data.len(), 1);
    assert_eq!(
        data[&7].tick_queue_data.as_ref().unwrap()[0].tick_delay(),
        2
    );
}

#[test]
fn a_block_position_keeps_its_block_entity_ticks_and_unknown_tags() {
    let document = loads(&positions(
        r#""0": {block_entity_data: {id: "Chest"}, tick_queue_data: [], other: 1b}"#,
    ));
    let data = &document.structure.palette["default"].block_position_data[&0];
    assert_eq!(data.block_entity_data.as_ref().unwrap().len(), 1);
    assert_eq!(data.tick_queue_data.as_deref(), Some(&[][..]));
    assert_eq!(data.extra.len(), 1);
}

#[test]
fn a_tick_delay_absent_or_of_another_type_reads_as_0() {
    let document = loads(&with_palette(
        r#"block_palette: [], block_position_data: {"0": {tick_queue_data: [{other: 1b}, {tick_delay: 5s}, {tick_delay: 7}]}}"#,
        "[]",
    ));
    let ticks = document.structure.palette["default"].block_position_data[&0]
        .tick_queue_data
        .clone()
        .unwrap();
    assert_eq!(ticks[0].tick_delay, None);
    assert_eq!(ticks[0].tick_delay(), 0);
    assert_eq!(ticks[1].tick_delay(), 0);
    assert_eq!(ticks[2].tick_delay(), 7);
}

#[test]
fn a_tick_keeps_its_unknown_tags() {
    let document = loads(&with_palette(
        r#"block_palette: [], block_position_data: {"0": {tick_queue_data: [{other: 1b}]}}"#,
        "[]",
    ));
    let tick = &document.structure.palette["default"].block_position_data[&0]
        .tick_queue_data
        .as_ref()
        .unwrap()[0];
    assert_eq!(
        tick.extra,
        nbtx::Compound::from_iter([("other".into(), Value::Byte(1))])
    );
}

#[test]
fn an_old_palette_entry_is_kept_raw_with_its_version() {
    // Vanilla upgrades the entry (`minecraft:wool` + `color: red` at 17959425 →
    // `minecraft:red_wool`) only when the structure is placed, through the block NBT upgrader
    // shared with world chunks; loading keeps it as written.
    let document = loads(&fixture("old_block_version"));
    assert!(document.diagnostics().is_empty());
    let entry = &document.structure.palette["default"].block_palette[0];
    assert_eq!(
        entry.get(b"name".as_slice()),
        Some(&Value::String("minecraft:wool".into()))
    );
    assert_eq!(
        entry.get(b"version".as_slice()),
        Some(&Value::Int(17_959_425))
    );
    let states = nbtx::Compound::from_iter([("color".into(), Value::String("red".into()))]);
    assert_eq!(
        entry.get(b"states".as_slice()),
        Some(&Value::Compound(states))
    );
}

#[test]
fn an_unknown_palette_block_is_kept_raw() {
    // The block name is resolved in the link pass (`bedrock_addon`'s structure link tests);
    // loading keeps the entry, which vanilla places as the unknown-block placeholder.
    let document = loads(&fixture("unknown_block"));
    assert!(document.diagnostics().is_empty());
    let entry = &document.structure.palette["default"].block_palette[0];
    assert_eq!(
        *entry,
        nbtx::Compound::from_iter([("name".into(), Value::String("demo:missing".into()))])
    );
}

#[test]
fn unknown_tags_are_kept_without_a_finding() {
    let document = loads(&fixture("unknown_tags"));
    assert!(document.diagnostics().is_empty());
    let one = |name: &str, value: &str| {
        nbtx::Compound::from_iter([(name.into(), Value::String(value.into()))])
    };
    assert_eq!(document.extra, one("zz_tool", "demo exporter"));
    assert_eq!(document.structure.extra, one("author", "demo"));
    assert_eq!(
        document.structure.palette["default"].extra,
        one("note", "palette")
    );
}
