//! Writing a block back: a document read, written and read again is the same block, written
//! the same.

#[allow(unused_imports)]
use crate::common::*;

/// The Value round trip of a newest-version document: parse, write, parse again, equal.
#[test]
fn a_1_26_20_document_round_trips_at_the_value_level() {
    for name in ["shelf_mushroom_1_26_30.json", "red_shrub_1_26_30.json"] {
        let cx = ucf();
        let first = loads(&fixture(name), &cx);
        let written = first.to_json().unwrap();
        let second = loads(&written, &cx);
        assert_eq!(second.value(), first.value(), "{name}");
        assert_eq!(second.to_json().unwrap(), written, "{name}: stable");
    }
}

/// A legacy document keeps its unknown members at their level, written back and read back.
#[test]
fn unknown_members_of_a_legacy_document_are_written_back() {
    let text = document(
        "1.26.0",
        r#"{"description": {"identifier": "demo:x", "note": 1}, "components": {
            "minecraft:collision_box": {"origin": [-8, 0, -8], "size": [16, 8, 16], "color": "red"},
            "minecraft:material_instances": {"*": {"texture": "x", "shininess": 2}},
            "minecraft:geometry": "geometry.x", "demo:custom": {"a": [1, 2]}},
          "permutations": [{"condition": "1", "components": {}, "comment": "hi"}], "author": "me"}"#,
    );
    let block = loads(&text, &context());
    let written = block.to_json().unwrap();
    for member in [
        "\"note\"",
        "\"color\"",
        "\"shininess\"",
        "\"demo:custom\"",
        "\"comment\"",
        "\"author\"",
    ] {
        assert!(written.contains(member), "{member} kept: {written}");
    }
    assert_eq!(loads(&written, &context()).value(), block.value());
}

/// The game reads both spellings; we read `snow_log_no_collision` as `snowlogging` and write
/// it back so.
#[test]
fn snow_log_no_collision_is_written_as_snowlogging() {
    let text = modern_components(
        r#"{"minecraft:precipitation_interactions": {"precipitation_behavior": "snow_log_no_collision"}}"#,
    );
    let block = loads(&text, &context());
    let written = bedrock_addon_core::document::Content::to_json(block.value()).unwrap();
    assert!(
        written.contains("\"snowlogging\"") && !written.contains("snow_log_no_collision"),
        "{written}"
    );
}

/// The vanilla 1.26.50 block rewrites byte for byte: write, parse, write gives the same text.
/// (The fixture is the 1.26.50 vanilla behaviour pack's
/// `blocks/red_concrete_double_slab.block.json`, copied unchanged.)
#[test]
fn a_vanilla_1_26_50_block_with_instrument_sound_rewrites_byte_stable() {
    let input = fixture("vanilla_1_26_50/red_concrete_double_slab.block.json");
    let cx = vanilla_1_26_50();
    let first = loads(&input, &cx);
    let written = first.to_json().unwrap();
    let second = loads(&written, &cx);
    assert_eq!(second.value(), first.value());
    let rewritten = second.to_json().unwrap();
    assert_eq!(rewritten, written, "write, parse, write is byte-stable");
}

/// The vanilla 1.26.70 block (the behaviour pack's `blocks/calcite_pillar.block.json`, copied
/// unchanged) loads with no finding and is written as its input, member order aside.
#[test]
fn a_vanilla_1_26_70_block_loads_and_is_written_as_its_input_member_order_aside() {
    let input = fixture("vanilla_1_26_70/calcite_pillar.block.json");
    let block = loads(&input, &vanilla_1_26_70());
    assert!(
        warnings(block.diagnostics()).is_empty(),
        "{:#?}",
        block.diagnostics()
    );
    let written = block.to_json().unwrap();
    let read = |text: &str| bedrock_addon_json::from_str_jsonc(text).unwrap();
    assert_eq!(sorted(&read(&written)), sorted(&read(&input)), "{written}");
}

/// The writer is not canonical to the input: it writes struct members in declaration order;
/// apart from that the written text is the input's JSON value, with no member the file does
/// not have (`redstone_conductivity`'s `allows_wire_to_step_down` is written only when the
/// file has it).
#[test]
fn a_vanilla_1_26_50_block_is_written_as_its_input_member_order_aside() {
    let input = fixture("vanilla_1_26_50/red_concrete_double_slab.block.json");
    let written = loads(&input, &vanilla_1_26_50()).to_json().unwrap();
    let read = |text: &str| bedrock_addon_json::from_str_jsonc(text).unwrap();
    assert_eq!(
        sorted(&read(&written)),
        sorted(&read(&input)),
        "the writer gives the input back, member order and formatting aside:\n{written}"
    );
}

/// The writer never puts an unknown member into a cereal document, which the strict slice
/// refuses: a legacy block that holds one is written at its own version, where the legacy
/// reader warns of it.
#[test]
fn an_unknown_member_is_never_written_into_a_cereal_document() {
    let legacy = loads(
        &document(
            "1.26.0",
            r#"{"description": {"identifier": "demo:x", "note": 1}, "components": {}}"#,
        ),
        &context(),
    );
    let written = legacy.to_json().expect("a text");
    assert!(
        written.contains(r#""format_version": "1.26.0""#),
        "{written}"
    );
    let again = loads(&written, &context());
    assert_eq!(again.value(), legacy.value());
    assert_eq!(again.unknown(), legacy.unknown());
}

/// A block of the newest format that holds an unknown member has no text.
#[test]
fn a_newest_block_with_an_unknown_member_is_not_representable() {
    use bedrock_addon_core::id::BlockId;
    use bedrock_addon_family_block_server::Block;
    use bedrock_addon_json::{EncodeError, Value};
    let legacy = loads(
        &document(
            "1.26.0",
            r#"{"description": {"identifier": "demo:x", "note": 1}, "components": {}}"#,
        ),
        &context(),
    );
    let mut newest = legacy.map(|_| Block::new(BlockId::parse("demo:x".to_owned())));
    *newest.unknown_mut() = bedrock_addon_json::Unknown::new();
    newest.unknown_mut().put(
        &bedrock_addon_json::JsonPath::of_keys(["minecraft:block", "description"]),
        "note",
        Value::from(1),
    );
    match newest.to_json() {
        Err(EncodeError::NotRepresentable { at, .. }) => {
            assert_eq!(at.to_string(), "minecraft:block/description/note");
        }
        other => panic!("{other:?}"),
    }
}

/// A block of 1.26.20 to 1.26.50 holds its boxes by `min`/`max` after the step; it is written
/// at its own version in the 1.26.20 reading (`origin`/`size`), which reads back as it, never
/// with `min`/`max` (which 1.26.20 does not bind).
#[test]
fn an_upgraded_block_is_written_at_its_own_version_by_origin_and_size() {
    let shelf = loads(
        &fixture("vanilla_1_26_50/shelf_mushroom_block.json"),
        &base_game(),
    );
    let written = shelf.to_json().expect("a text");
    assert!(
        written.contains(r#""format_version": "1.26.50""#),
        "{written}"
    );
    assert!(!written.contains(r#""min""#), "{written}");
    assert_eq!(loads(&written, &base_game()).value(), shelf.value());
}

/// A 1.26.70 block keeps its own shape, its boxes by `min` and `max`.
#[test]
fn a_1_26_70_block_is_written_with_its_min_max_boxes() {
    let newest = loads(
        &document(
            "1.26.70",
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:collision_box": [{"min": [0, 0, 0], "max": [16, 8, 16]}]}}"#,
        ),
        &context(),
    );
    let written = newest.to_json().expect("a text");
    assert!(written.contains(r#""min""#), "{written}");
    assert_eq!(loads(&written, &context()).value(), newest.value());
}

/// A 1.26.60 block is written at its own version by `origin` and `size`, never with `min` and
/// `max` (which 1.26.60 does not bind).
#[test]
fn a_1_26_60_block_is_written_with_its_origin_size_boxes() {
    let block = loads(
        &document(
            "1.26.60",
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:collision_box": [{"origin": [-8, 0, -8], "size": [16, 8, 16]}]}}"#,
        ),
        &context(),
    );
    let written = block.to_json().expect("a text");
    assert!(
        written.contains(r#""format_version": "1.26.60""#),
        "{written}"
    );
    assert!(
        written.contains(r#""origin""#) && !written.contains(r#""min""#),
        "{written}"
    );
    assert_eq!(loads(&written, &context()).value(), block.value());
}

/// A block of 1.26.60 and below names the time to mine `seconds_to_destroy`: the member the
/// 1.26.70 step renames is written back under its own version's name.
#[test]
fn a_block_below_1_26_70_is_written_with_seconds_to_destroy() {
    for version in ["1.26.20", "1.26.60"] {
        let block = loads(
            &document(
                version,
                r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:destructible_by_mining": {"seconds_to_destroy": 2, "item_specific_speeds": [{"item": "minecraft:stick", "destroy_speed": 1}]}}, "permutations": [{"condition": "1", "components": {"minecraft:destructible_by_mining": {"seconds_to_destroy": 3}}}]}"#,
            ),
            &context(),
        );
        let written = block.to_json().expect("a text");
        assert!(
            written.matches(r#""seconds_to_destroy""#).count() == 2
                && !written.contains("base_time_to_destroy"),
            "{version}: {written}"
        );
        assert_eq!(loads(&written, &context()).value(), block.value());
    }
}

/// A cereal block's `instrument_sound` is written back and reads back the same.
#[test]
fn instrument_sound_is_written_back() {
    let base = |version: &str| {
        document(
            version,
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:instrument_sound": {"up": "note.bassattack"}}}"#,
        )
    };
    let vanilla = pack_version(1, 26, 50);
    for version in ["1.26.30", "1.26.50"] {
        let loaded = loads(&base(version), &vanilla);
        let written = bedrock_addon_core::document::Content::to_json(loaded.value()).unwrap();
        assert!(
            written.contains("\"minecraft:instrument_sound\""),
            "{written}"
        );
        assert_eq!(loads(&written, &vanilla).value(), loaded.value());
    }
}

/// The perf block's newest shape reads back to the same block, written the same again.
#[test]
fn the_perf_block_round_trips() {
    let document = loads(&fixture("loader_perf/LoaderPerfTests-4.json"), &context());
    let written = document.to_json().unwrap();
    let again = loads(&written, &context());
    assert_eq!(newest_shape(&again), newest_shape(&document));
    assert_eq!(again.to_json().unwrap(), written);
}

/// The game's box type sorts each axis, so a box whose `min` is above its `max` loads, and is
/// written back as written.
#[test]
fn a_min_above_max_is_a_box_and_the_area_text_has_the_prefix() {
    let text = newest(r#""minecraft:collision_box": [{"min": [8, 0, 0], "max": [4, 16, 16]}]"#);
    let block = loads(&text, &ucf());
    let written = block.to_json().expect("a text");
    assert!(
        written.contains("8.0") && written.contains("4.0"),
        "{written}"
    );
    assert_eq!(loads(&written, &ucf()).value(), block.value());
}

/// Its path in a pack is below `blocks/`, by namespace.
#[test]
fn a_block_s_default_path_is_below_blocks_by_namespace() {
    let ruby = ruby_lamp();
    let path = bedrock_addon_core::document::Placed::default_path(&ruby);
    assert_eq!(path.as_str(), "blocks/demo/ruby_lamp.json");
}

/// Written and read back, it is the same block.
#[test]
fn a_block_built_with_the_constructors_reads_back_as_itself() {
    let ruby = ruby_lamp();
    let written = bedrock_addon_core::document::Content::to_json(&ruby).unwrap();
    let back = loads(&written, &context());
    assert_eq!(back.value(), &ruby);
}

/// A float written `-0.0` is held with its sign, and written with it: the text of a written
/// block has the number the file had.
#[test]
fn a_negative_zero_is_written_with_its_sign() {
    let cx = pack_version(1, 26, 0);
    let block = loads(
        r#"{"format_version":"1.26.30","minecraft:block":{"description":{"identifier":"demo:x"},"components":{"minecraft:transformation":{"translation":[-0.0,0.5,-0.0]}}}}"#,
        &cx,
    );
    let written = block.to_json().expect("written");
    loads(&written, &cx);
    assert!(written.matches("-0.0").count() >= 2, "{written}");
}

/// A block built in code that holds a member only the 1.26.70 format has (a collision box that
/// is a shape identifier, `minecraft:jukebox_playlist_source`) is written as a document of that
/// format: the text reads back, in a pack with the experiments the members need, as the same
/// components.
#[test]
fn a_built_block_with_a_1_26_70_member_is_written_where_it_reads_back() {
    use bedrock_addon_core::document::Content;
    use bedrock_addon_core::id::BlockId;
    use bedrock_addon_family_block_server::Block;
    use bedrock_addon_family_block_server::component::{CollisionBox, JukeboxPlaylistSource};
    let mut cx = ucf();
    cx.experiments
        .insert(bedrock_addon_core::load::Experiment::VoxelShapes);
    let mut shape = Block::new(BlockId::parse("demo:x".to_owned()));
    shape
        .components
        .insert(CollisionBox::Shape("demo:half_slab".to_owned()));
    let mut jukebox = Block::new(BlockId::parse("demo:y".to_owned()));
    jukebox.components.insert(JukeboxPlaylistSource {});
    for block in [shape, jukebox] {
        let written = block.to_json().expect("a text");
        let read = loads(&written, &cx);
        assert_eq!(read.value().components, block.components, "{written}");
    }
}
