//! The constraints a component binds (ranges, sizes, patterns): a cereal document is refused at
//! the member, with the game's text; a legacy one where its own description binds the same.

use bedrock_addon_core::diagnostic::Kind;
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_block_server::component::CollisionBox;
use bedrock_addon_family_block_server::component::CraftingTable;
use bedrock_addon_family_block_server::component::Friction;
use bedrock_addon_family_block_server::component::Geometry;
use bedrock_addon_family_block_server::component::InstrumentSound;
use bedrock_addon_family_block_server::component::LiquidDetection;
use bedrock_addon_family_block_server::component::MaterialInstances;
use bedrock_addon_family_block_server::component::PlacementFilter;
use bedrock_addon_family_block_server::component::RandomOffset;
use bedrock_addon_family_block_server::component::RedstoneProducer;
use bedrock_addon_family_block_server::component::Tags;
use bedrock_addon_family_block_server::component::Transformation;

#[allow(unused_imports)]
use crate::common::*;

/// A selection box beyond the block refuses a 1.26.20 block, in the game's words.
#[test]
fn a_selection_box_beyond_the_block_refuses_a_1_26_20_block() {
    let base = with_components;
    let d = rejected(
        &base(
            "1.26.20",
            r#"{"minecraft:selection_box": {"origin": [-8, 0, -8], "size": [16, 17, 16]}}"#,
        ),
        &context(),
    );
    expect(
        &d,
        invalid_value,
        Severity::Error,
        "\"origin\" + \"size\", must be inside the following limit: (0, 0, 0) and (16, 16, 16)",
    );
}

#[test]
fn a_tick_interval_range_out_of_order_refuses_a_1_26_20_block() {
    let base = with_components;
    let d = rejected(
        &base(
            "1.26.20",
            r#"{"minecraft:tick": {"interval_range": [10, 5]}}"#,
        ),
        &context(),
    );
    expect(
        &d,
        invalid_value,
        Severity::Error,
        "Invalid interval_range: The first value must be equal or lower than the second value",
    );
}

/// A random offset that pushes the box out of the block.
const OFFSET_OUT_OF_THE_BLOCK: &str =
    r#"{"minecraft:random_offset": {"x": {"range": {"min": -2, "max": 2}}}}"#;

/// A random offset that pushes the box out of the block refuses a 1.26.20 block.
#[test]
fn a_random_offset_out_of_the_block_refuses_a_1_26_20_block() {
    let base = with_components;
    let offset = OFFSET_OUT_OF_THE_BLOCK;
    let d = rejected(&base("1.26.20", offset), &ucf());
    expect(
        &d,
        invalid_value,
        Severity::Error,
        "\"random_offset pushes \"collision_box\" outside of unit cube for \"x\" \"range\" \"min\" of -2",
    );
}

/// The same offset in a 1.21.100 block is clamped with a warning.
#[test]
fn a_random_offset_out_of_a_1_21_100_block_is_clamped() {
    let base = with_components;
    let offset = OFFSET_OUT_OF_THE_BLOCK;
    let block = loads(&base("1.21.100", offset), &context());
    assert!(block.components.get::<RandomOffset>().is_some());
    expect(
        block.diagnostics(),
        |c| matches!(c.id(), "block_server/random_offset_restricted"),
        Severity::Warning,
        "Random offset pushes collision box outside of cube for 'x->min'. Restricting value from -2.000000 to 0.000000",
    );
}

/// Each rule that the 1.26.20 component binds as a Cereal constraint (0x40, an error in
/// both masks) fails a cereal block, at the member, both sides of each bound:
/// `(components that break it, the path, components at the bound that keep it)`. Where the
/// game's text is the generic constraint template (asserted by a separate test below)
/// no text is asserted; the component's own texts are.
#[test]
fn a_cereal_constraint_refuses_the_block_at_the_member() {
    let mi = r#""minecraft:material_instances": {"*": {"texture": "x"}}"#;
    let filters = vec![r#""demo:a""#; 65].join(", ");
    let filters64 = vec![r#""demo:a""#; 64].join(", ");
    let conditions = vec!["{}"; 65].join(", ");
    let conditions64 = vec!["{}"; 64].join(", ");
    let tags = (0..65)
        .map(|i| format!("\"t{i}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let bones = (0..65)
        .map(|i| format!("\"b{i}\": true"))
        .collect::<Vec<_>>()
        .join(", ");
    let instances = (0..65)
        .map(|i| format!("\"i{i}\": {{\"texture\": \"x\"}}"))
        .collect::<Vec<_>>()
        .join(", ");
    let at_most =
        |n: usize, each: &dyn Fn(usize) -> String| (0..n).map(each).collect::<Vec<_>>().join(", ");
    let tags64 = at_most(64, &|i| format!("\"t{i}\""));
    let bones64 = at_most(64, &|i| format!("\"b{i}\": true"));
    let instances64 = at_most(64, &|i| format!("\"i{i}\": {{\"texture\": \"x\"}}"));
    let half = r#""minecraft:collision_box": [{"origin": [0, 0, -8], "size": [8, 16, 16]}], "#;
    let cases: Vec<(String, &str, String)> = vec![
        (r#""minecraft:friction": 0.95"#.into(), "components/minecraft:friction", r#""minecraft:friction": 0.9"#.into()),
        (r#""minecraft:friction": -0.1"#.into(), "components/minecraft:friction", r#""minecraft:friction": 0"#.into()),
        (r#""minecraft:light_dampening": 16"#.into(), "components/minecraft:light_dampening", r#""minecraft:light_dampening": 15"#.into()),
        (r#""minecraft:light_emission": 16"#.into(), "components/minecraft:light_emission", r#""minecraft:light_emission": 15"#.into()),
        (r#""minecraft:redstone_producer": {"power": 16}"#.into(), "components/minecraft:redstone_producer/power", r#""minecraft:redstone_producer": {"power": 15}"#.into()),
        (r#""minecraft:redstone_consumer": {"min_power": 16}"#.into(), "components/minecraft:redstone_consumer/min_power", r#""minecraft:redstone_consumer": {"min_power": 15}"#.into()),
        (r#""minecraft:transformation": {"rotation": [0, 45, 0]}"#.into(), "components/minecraft:transformation/rotation", r#""minecraft:transformation": {"rotation": [0, 90, 0]}"#.into()),
        (r#""minecraft:destructible_by_explosion": {"explosion_resistance": -1}"#.into(), "components/minecraft:destructible_by_explosion/explosion_resistance", r#""minecraft:destructible_by_explosion": {"explosion_resistance": 0}"#.into()),
        (r#""minecraft:destructible_by_mining": {"seconds_to_destroy": -1}"#.into(), "components/minecraft:destructible_by_mining/seconds_to_destroy", r#""minecraft:destructible_by_mining": {"seconds_to_destroy": 0}"#.into()),
        (r#""minecraft:connection_rule": {"enabled_directions": ["north", "north"]}"#.into(), "components/minecraft:connection_rule/enabled_directions", r#""minecraft:connection_rule": {"enabled_directions": ["north", "south"]}"#.into()),
        (r#""minecraft:instrument_sound": {}"#.into(), "components/minecraft:instrument_sound", r#""minecraft:instrument_sound": {"up": "note.bit"}"#.into()),
        (r#""minecraft:instrument_sound": {"left": "note.bit"}"#.into(), "components/minecraft:instrument_sound", r#""minecraft:instrument_sound": {"down": "note.bit"}"#.into()),
        (format!(r#""minecraft:geometry": {{"identifier": "geometry.x", "culling_shape": "minecraft:stairs"}}, {mi}"#), "components/minecraft:geometry/culling_shape", format!(r#""minecraft:geometry": {{"identifier": "geometry.x", "culling_shape": "minecraft:unit_cube"}}, {mi}"#)),
        (format!(r#""minecraft:geometry": {{"identifier": "geometry.x", "culling_layer": "minecraft:culling_layer.glass"}}, {mi}"#), "components/minecraft:geometry/culling_layer", format!(r#""minecraft:geometry": {{"identifier": "geometry.x", "culling_layer": "minecraft:culling_layer.leaves"}}, {mi}"#)),
        (r#""minecraft:geometry": "geometry.x", "minecraft:material_instances": {"*": {"texture": "x", "ambient_occlusion": 10.5}}"#.into(), "components/minecraft:material_instances", r#""minecraft:geometry": "geometry.x", "minecraft:material_instances": {"*": {"texture": "x", "ambient_occlusion": 10}}"#.into()),
        (format!(r#""minecraft:crafting_table": {{"crafting_tags": [{tags}]}}"#), "components/minecraft:crafting_table/crafting_tags", format!(r#""minecraft:crafting_table": {{"crafting_tags": [{tags64}]}}"#)),
        (r#""minecraft:liquid_detection": {"detection_rules": [{}, {}]}"#.into(), "components/minecraft:liquid_detection/detection_rules", r#""minecraft:liquid_detection": {"detection_rules": [{}]}"#.into()),
        (r#""minecraft:liquid_detection": {"detection_rules": []}"#.into(), "components/minecraft:liquid_detection/detection_rules", r#""minecraft:liquid_detection": {"detection_rules": [{}]}"#.into()),
        (r#""minecraft:tick": {"interval_range": [10, 5]}"#.into(), "components/minecraft:tick/interval_range", r#""minecraft:tick": {"interval_range": [5, 5]}"#.into()),
        (r#""minecraft:selection_box": {"origin": [-8, 0, -8], "size": [16, 17, 16]}"#.into(), "components/minecraft:selection_box", r#""minecraft:selection_box": {"origin": [-8, 0, -8], "size": [16, 16, 16]}"#.into()),
        (format!(r#""minecraft:geometry": {{"identifier": "geometry.x", "bone_visibility": {{{bones}}}}}, {mi}"#), "components/minecraft:geometry/bone_visibility", format!(r#""minecraft:geometry": {{"identifier": "geometry.x", "bone_visibility": {{{bones64}}}}}, {mi}"#)),
        (format!(r#""minecraft:geometry": {{"identifier": "minecraft:geometry.full_block", "bone_visibility": {{"b": true}}}}, {mi}"#), "components/minecraft:geometry/bone_visibility", format!(r#""minecraft:geometry": {{"identifier": "minecraft:geometry.full_block"}}, {mi}"#)),
        (format!(r#""minecraft:geometry": "geometry.x", "minecraft:material_instances": {{{instances}}}"#), "components/minecraft:material_instances", format!(r#""minecraft:geometry": "geometry.x", "minecraft:material_instances": {{{instances64}}}"#)),
        (r#""minecraft:geometry": "geometry.x", "minecraft:material_instances": {"bad key": {"texture": "x"}}"#.into(), "components/minecraft:material_instances", format!(r#""minecraft:geometry": "geometry.x", {mi}"#)),
        (format!(r#""minecraft:placement_filter": {{"conditions": [{conditions}]}}"#), "components/minecraft:placement_filter", format!(r#""minecraft:placement_filter": {{"conditions": [{conditions64}]}}"#)),
        (format!(r#""minecraft:placement_filter": {{"conditions": [{{"block_filter": [{filters}]}}]}}"#), "components/minecraft:placement_filter", format!(r#""minecraft:placement_filter": {{"conditions": [{{"block_filter": [{filters64}]}}]}}"#)),
        (format!(r#"{half}"minecraft:random_offset": {{"x": {{"range": {{"min": -9, "max": 0}}}}}}"#), "components/minecraft:random_offset/x/range/min", format!(r#"{half}"minecraft:random_offset": {{"x": {{"range": {{"min": -8, "max": 0}}}}}}"#)),
        (r#""minecraft:geometry": "geometry.x", "minecraft:material_instances": {"*": {"texture": "x", "alpha_masked_tint": true}}"#.into(), "components/minecraft:material_instances/*/alpha_masked_tint", r#""minecraft:geometry": "geometry.x", "minecraft:material_instances": {"*": {"texture": "x", "alpha_masked_tint": true, "tint_method": "grass"}}"#.into()),
    ];
    for (bad, path, good) in cases {
        let d = rejected(&newest(&bad), &ucf());
        assert!(
            d.iter().any(|f| f.code.kind() == Kind::InvalidValue
                && f.severity == Severity::Error
                && f.location.json_path.to_string() == format!("minecraft:block/{path}")),
            "{bad}: {d:#?}"
        );
        let _ = loads(&newest(&good), &ucf());
    }
}

/// A constraint only the 1.26.20 component binds (`light_dampening` up to 15) is no error in a
/// legacy document.
#[test]
fn a_constraint_only_1_26_20_binds_is_no_error_in_a_legacy_block() {
    let legacy = |component: &str| {
        document(
            "1.21.0",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{{component}}}}}"#
            ),
        )
    };
    let block = loads(&legacy(r#""minecraft:light_dampening": 16"#), &ucf());
    assert!(
        block
            .diagnostics()
            .iter()
            .all(|f| f.severity < Severity::Error)
    );
}

/// `minecraft:tags` has no Cereal constraint: an empty list is dropped, the block loads.
#[test]
fn an_empty_tags_list_is_dropped() {
    let block = loads(&newest(r#""minecraft:tags": []"#), &ucf());
    assert!(block.components.is_empty());
}

// The Cereal constraints carry the game's generic texts.
#[test]
fn the_cereal_constraints_carry_the_game_texts() {
    let mi = r#""minecraft:material_instances": {"*": {"texture": "x"}}"#;
    let many =
        |n: usize, each: &dyn Fn(usize) -> String| (0..n).map(each).collect::<Vec<_>>().join(", ");
    let tags = many(65, &|i| format!("\"t{i}\""));
    let bones = many(65, &|i| format!("\"b{i}\": true"));
    let uv_bones = many(65, &|i| format!("\"b{i}\""));
    let instances = many(65, &|i| format!("\"i{i}\": {{\"texture\": \"x\"}}"));
    let conditions = many(65, &|_| "{}".to_owned());
    let filters = many(65, &|_| r#""demo:a""#.to_owned());
    let range = |text: &str| format!("the input is outside of the accepted range {text}");
    let regex = |re: &str| format!("expected string to match the \"{re}\" regex");
    let cases: Vec<(String, &str, String)> = vec![
        // Both bounds.
        (r#""minecraft:friction": 0.95"#.into(), "components/minecraft:friction", range("[0, 0.900000]")),
        (r#""minecraft:geometry": "geometry.x", "minecraft:material_instances": {"*": {"texture": "x", "ambient_occlusion": 10.5}}"#.into(), "components/minecraft:material_instances", range("[0, 10]")),
        // An upper bound.
        (r#""minecraft:light_dampening": 16"#.into(), "components/minecraft:light_dampening", "the input must be a number <= 15".into()),
        (r#""minecraft:light_emission": 16"#.into(), "components/minecraft:light_emission", "the input must be a number <= 15".into()),
        (r#""minecraft:redstone_producer": {"power": 16}"#.into(), "components/minecraft:redstone_producer/power", "the input must be a number <= 15".into()),
        (r#""minecraft:redstone_consumer": {"min_power": 16}"#.into(), "components/minecraft:redstone_consumer/min_power", "the input must be a number <= 15".into()),
        // A lower bound.
        (r#""minecraft:destructible_by_explosion": {"explosion_resistance": -1}"#.into(), "components/minecraft:destructible_by_explosion/explosion_resistance", "the input must be a number >= 0".into()),
        (r#""minecraft:destructible_by_mining": {"seconds_to_destroy": -0.5}"#.into(), "components/minecraft:destructible_by_mining/seconds_to_destroy", "the input must be a number >= 0".into()),
        // A step (`multipleOf`).
        (r#""minecraft:transformation": {"rotation": [0, 45, 0]}"#.into(), "components/minecraft:transformation/rotation", "45 is not multiple of 90".into()),
        // No duplicates.
        (r#""minecraft:connection_rule": {"enabled_directions": ["north", "north"]}"#.into(), "components/minecraft:connection_rule/enabled_directions", "No duplicates allowed".into()),
        // An object and an array below their `minSize`.
        (r#""minecraft:instrument_sound": {}"#.into(), "components/minecraft:instrument_sound", "expected object with at least 1 elements".into()),
        (r#""minecraft:liquid_detection": {"detection_rules": []}"#.into(), "components/minecraft:liquid_detection/detection_rules", "expected array with at least 1 elements".into()),
        // A key or a string outside its regex.
        (r#""minecraft:instrument_sound": {"left": "note.bit"}"#.into(), "components/minecraft:instrument_sound", regex("^(up|down)$")),
        (r#""minecraft:geometry": "geometry.x", "minecraft:material_instances": {"bad key": {"texture": "x"}}"#.into(), "components/minecraft:material_instances", regex("^[a-zA-Z0-9_.:*]+$")),
        (format!(r#""minecraft:geometry": {{"identifier": "geometry.x", "culling_shape": "minecraft:stairs"}}, {mi}"#), "components/minecraft:geometry/culling_shape", regex("^(?:minecraft:empty|minecraft:unit_cube|(?!minecraft:)[a-z0-9].*[a-z0-9])$")),
        (format!(r#""minecraft:geometry": {{"identifier": "geometry.x", "culling_layer": "minecraft:culling_layer.glass"}}, {mi}"#), "components/minecraft:geometry/culling_layer", regex("^(?:minecraft:culling_layer.undefined|minecraft:culling_layer.leaves|(?!minecraft:)[a-z0-9].*[a-z0-9])$")),
        // A list and a map above their `maxSize` (the reader's input cap).
        (format!(r#""minecraft:crafting_table": {{"crafting_tags": [{tags}]}}"#), "components/minecraft:crafting_table/crafting_tags", "too many input elements, expected no more than 64".into()),
        (r#""minecraft:liquid_detection": {"detection_rules": [{}, {}]}"#.into(), "components/minecraft:liquid_detection/detection_rules", "too many input elements, expected no more than 1".into()),
        (format!(r#""minecraft:placement_filter": {{"conditions": [{conditions}]}}"#), "components/minecraft:placement_filter", "too many input elements, expected no more than 64".into()),
        (format!(r#""minecraft:placement_filter": {{"conditions": [{{"block_filter": [{filters}]}}]}}"#), "components/minecraft:placement_filter", "too many input elements, expected no more than 64".into()),
        (format!(r#""minecraft:geometry": {{"identifier": "geometry.x", "uv_lock": [{uv_bones}]}}, {mi}"#), "components/minecraft:geometry/uv_lock", "too many input elements, expected no more than 64".into()),
        (format!(r#""minecraft:geometry": {{"identifier": "geometry.x", "bone_visibility": {{{bones}}}}}, {mi}"#), "components/minecraft:geometry/bone_visibility", "too many input elements for an associative container".into()),
        (format!(r#""minecraft:geometry": "geometry.x", "minecraft:material_instances": {{{instances}}}"#), "components/minecraft:material_instances", "too many input elements for an associative container".into()),
    ];
    for (bad, path, text) in cases {
        let d = rejected(&newest(&bad), &ucf());
        let at = format!("minecraft:block/{path}");
        let found: Vec<_> = d
            .iter()
            .filter(|f| f.location.json_path.to_string() == at && f.severity == Severity::Error)
            .map(|f| (f.code.kind(), f.severity, f.code.to_string()))
            .collect();
        assert_eq!(
            found,
            [(Kind::InvalidValue, Severity::Error, text)],
            "{bad}: {d:#?}"
        );
    }
}

/// Requires the 1.26.60 block of `components` to be refused at `path` below its components, with
/// the invalid value `text`.
#[track_caller]
fn refused_with(components: &str, path: &str, text: &str) {
    let d = rejected(&newest(components), &ucf());
    assert!(
        d.iter().any(|f| f.code.kind() == Kind::InvalidValue
            && f.severity == Severity::Error
            && f.location.json_path.to_string() == format!("minecraft:block/components/{path}")
            && f.code.to_string() == text),
        "{components}: {d:#?}"
    );
}

/// In 1.26.60 the crafting table component gives each crafting tag a string `maxSize(64)`: a
/// tag of 65 characters is refused, 64 load.
#[test]
fn the_crafting_table_and_culling_layer_constraints_as_the_game_reads_them() {
    let name = |n: usize| "a".repeat(n);
    let refused = refused_with;
    refused(
        &format!(
            r#""minecraft:crafting_table": {{"crafting_tags": ["{}"]}}"#,
            name(65)
        ),
        "minecraft:crafting_table/crafting_tags/0",
        "too many characters, expected no more than 64",
    );
    let _ = loads(
        &newest(&format!(
            r#""minecraft:crafting_table": {{"crafting_tags": ["{}"]}}"#,
            name(64)
        )),
        &ucf(),
    );
}

/// A table name of 257 characters is refused; 256 load.
#[test]
fn a_crafting_table_name_is_at_most_256_characters() {
    let name = |n: usize| "a".repeat(n);
    let refused = refused_with;
    refused(
        &format!(
            r#""minecraft:crafting_table": {{"crafting_tags": ["t"], "table_name": "{}"}}"#,
            name(257)
        ),
        "minecraft:crafting_table/table_name",
        "too many characters, expected no more than 256",
    );
    let _ = loads(
        &newest(&format!(
            r#""minecraft:crafting_table": {{"crafting_tags": ["t"], "table_name": "{}"}}"#,
            name(256)
        )),
        &ucf(),
    );
}

/// `culling_layer` is the cereal regex
/// `^(?:minecraft:culling_layer.undefined|minecraft:culling_layer.leaves|(?!minecraft:)[a-z0-9].*[a-z0-9])$`:
/// a custom or namespace-less layer starts and ends with a lower-case letter or a digit.
#[test]
fn a_custom_culling_layer_starts_and_ends_with_a_letter_or_a_digit() {
    let mi = r#""minecraft:material_instances": {"*": {"texture": "x"}}"#;
    for layer in ["demo:layer.", "Demo:layer", "_demo:layer", "a"] {
        let d = rejected(
            &newest(&format!(
                r#""minecraft:geometry": {{"identifier": "geometry.x", "culling_layer": "{layer}"}}, {mi}"#
            )),
            &ucf(),
        );
        assert!(
            d.iter().any(|f| f.location.json_path.to_string()
                == "minecraft:block/components/minecraft:geometry/culling_layer"),
            "{layer}: {d:#?}"
        );
    }
    for layer in ["ab", "demo:layer_1", "minecraft:culling_layer.leaves"] {
        let _ = loads(
            &newest(&format!(
                r#""minecraft:geometry": {{"identifier": "geometry.x", "culling_layer": "{layer}"}}, {mi}"#
            )),
            &ucf(),
        );
    }
}

/// The game's string constraint compares the byte length of the string: a crafting tag of 33
/// `é` (66 bytes) is too long though 33 characters.
#[test]
fn the_string_constraints_count_bytes_and_the_regex_dot_is_a_byte() {
    let tag = |tag: &str| {
        newest(&format!(
            r#""minecraft:crafting_table": {{"crafting_tags": ["{tag}"]}}"#
        ))
    };
    let _ = loads(&tag(&"é".repeat(32)), &ucf());
    let d = rejected(&tag(&"é".repeat(33)), &ucf());
    assert!(
        d.iter().any(|f| f.location.json_path.to_string()
            == "minecraft:block/components/minecraft:crafting_table/crafting_tags/0"),
        "{d:#?}"
    );
}

/// The game's string constraint runs a byte-wise regex search whose ECMAScript `.` matches any
/// byte but `\n` and `\r`: the culling layer regex treats `\r` like `\n` and a two-byte
/// character as two `.`s.
#[test]
fn the_regex_dot_of_a_string_constraint_is_one_byte() {
    let mi = r#""minecraft:material_instances": {"*": {"texture": "x"}}"#;
    let layer = |layer: &str| {
        newest(&format!(
            r#""minecraft:geometry": {{"identifier": "geometry.x", "culling_layer": "{layer}"}}, {mi}"#
        ))
    };
    for refused in [
        r"demo:a\rb",
        r"demo:a\nb",
        r"minecraft:culling_layer\rleaves",
        "minecraft:culling_layer\u{e9}leaves",
    ] {
        let d = rejected(&layer(refused), &ucf());
        assert!(
            d.iter().any(|f| f.location.json_path.to_string()
                == "minecraft:block/components/minecraft:geometry/culling_layer"),
            "{refused:?}: {d:#?}"
        );
    }
    for accepted in ["demo:a\u{2028}b", "minecraft:culling_layerXleaves"] {
        let _ = loads(&layer(accepted), &ucf());
    }
}

/// The components each rule of 7 to 10a drops, and the path of the finding.
fn over_limit_cases() -> Vec<(String, &'static str)> {
    let tags: Vec<String> = (0..65).map(|i| format!("\"t{i}\"")).collect();
    let long_tag = "x".repeat(65);
    let instances: Vec<String> = (0..65)
        .map(|i| format!(r#""i{i}": {{"texture": "x"}}"#))
        .collect();
    let bones: Vec<String> = (0..65).map(|i| format!(r#""b{i}": true"#)).collect();
    let filters = vec![r#""demo:x""#; 65].join(", ");
    let conditions = vec![r#"{"allowed_faces": ["up"]}"#; 65].join(", ");
    let uv: Vec<String> = (0..65).map(|i| format!("\"b{i}\"")).collect();
    let mi = r#""minecraft:material_instances": {"*": {"texture": "x"}}"#;
    vec![
        (
            format!(
                r#"{{"minecraft:crafting_table": {{"crafting_tags": [{}]}}}}"#,
                tags.join(", ")
            ),
            "minecraft:crafting_table/crafting_tags",
        ),
        (
            format!(r#"{{"minecraft:crafting_table": {{"crafting_tags": ["{long_tag}"]}}}}"#),
            "minecraft:crafting_table/crafting_tags/0",
        ),
        (
            r#"{"minecraft:liquid_detection": {"detection_rules": [{}, {}]}}"#.to_owned(),
            "minecraft:liquid_detection/detection_rules",
        ),
        (
            format!(
                r#"{{"minecraft:geometry": "geometry.x", "minecraft:material_instances": {{{}}}}}"#,
                instances.join(", ")
            ),
            "minecraft:material_instances",
        ),
        (
            r#"{"minecraft:geometry": "geometry.x", "minecraft:material_instances": {"bad key": {"texture": "x"}}}"#.to_owned(),
            "minecraft:material_instances",
        ),
        (
            format!(
                r#"{{"minecraft:geometry": {{"identifier": "geometry.x", "bone_visibility": {{{}}}}}, {mi}}}"#,
                bones.join(", ")
            ),
            "minecraft:geometry/bone_visibility",
        ),
        (
            format!(
                r#"{{"minecraft:geometry": {{"identifier": "geometry.x", "uv_lock": [{}]}}, {mi}}}"#,
                uv.join(", ")
            ),
            "minecraft:geometry/uv_lock",
        ),
        (
            format!(
                r#"{{"minecraft:geometry": {{"identifier": "minecraft:geometry.full_block", "bone_visibility": {{"a": true}}}}, {mi}}}"#
            ),
            "minecraft:geometry/bone_visibility",
        ),
        (
            format!(r#"{{"minecraft:placement_filter": {{"conditions": [{conditions}]}}}}"#),
            "minecraft:placement_filter",
        ),
        (
            format!(
                r#"{{"minecraft:placement_filter": {{"conditions": [{{"block_filter": [{filters}]}}]}}}}"#
            ),
            "minecraft:placement_filter",
        ),
        (
            r#"{"demo:deep": {"a": {"b": {"c": 1}}}}"#.to_owned(),
            "demo:deep",
        ),
    ]
}

/// A list, map or string over the size its Cereal constraint allows refuses a 1.26.20 block,
/// at the member; the depth of custom parameters is ours (the game binds no such constraint in
/// production), an information, and the component is kept.
#[test]
fn a_list_or_string_over_its_size_refuses_a_1_26_20_block() {
    let cases = over_limit_cases();
    for (components, path) in cases {
        // A Cereal constraint of a 1.26.20 document fails the block; the depth of
        // custom parameters is ours (the game binds no such constraint in production), an
        // information, and the component is kept.
        let severity = if path == "demo:deep" {
            Severity::Info
        } else {
            Severity::Error
        };
        let (block_value, d) = findings(&block("", &components), &ucf());
        assert!(has_at(&d, invalid_value, severity, path), "{path}: {d:#?}");
        if let Some(loaded) = block_value {
            let name = path.split('/').next().unwrap_or_default();
            let present = match name {
                "minecraft:crafting_table" => loaded.components.get::<CraftingTable>().is_some(),
                "minecraft:liquid_detection" => {
                    loaded.components.get::<LiquidDetection>().is_some()
                }
                "minecraft:collision_box" => loaded.components.get::<CollisionBox>().is_some(),
                "minecraft:material_instances" => {
                    loaded.components.get::<MaterialInstances>().is_some()
                }
                "minecraft:placement_filter" => {
                    loaded.components.get::<PlacementFilter>().is_some()
                }
                "minecraft:geometry" => loaded.components.get::<Geometry>().is_some(),
                _ => !loaded.components.is_empty(),
            };
            if path == "demo:deep" {
                assert!(present, "{path}: kept");
            } else {
                assert!(!present, "{path}: dropped");
            }
        }
    }
}

/// Two levels of custom parameters are fine.
#[test]
fn custom_parameters_two_levels_deep_load() {
    let loaded = loads(&block("", r#"{"demo:ok": {"a": {"b": 1}}}"#), &context());
    assert_eq!(loaded.components.len(), 1);
}

/// In a 1.26.20 document a value out of its range, step or pattern refuses the block (a Cereal
/// constraint); `minecraft:tags`, which has none, is dropped with an information.
#[test]
fn a_value_out_of_its_constraint_refuses_a_1_26_20_block() {
    let mi = r#""minecraft:material_instances": {"*": {"texture": "x"}}"#;
    let cases: Vec<(String, &str)> = vec![
        (r#"{"minecraft:friction": 0.95}"#.to_owned(), "minecraft:friction"),
        (r#"{"minecraft:light_emission": 16}"#.to_owned(), "minecraft:light_emission"),
        (r#"{"minecraft:light_dampening": 20}"#.to_owned(), "minecraft:light_dampening"),
        (r#"{"minecraft:redstone_producer": {"power": 16}}"#.to_owned(), "minecraft:redstone_producer/power"),
        (r#"{"minecraft:redstone_consumer": {"min_power": 16}}"#.to_owned(), "minecraft:redstone_consumer/min_power"),
        (r#"{"minecraft:transformation": {"rotation": [0, 45, 0]}}"#.to_owned(), "minecraft:transformation/rotation"),
        (r#"{"minecraft:destructible_by_explosion": {"explosion_resistance": -1}}"#.to_owned(), "minecraft:destructible_by_explosion/explosion_resistance"),
        (r#"{"minecraft:destructible_by_mining": {"seconds_to_destroy": -1}}"#.to_owned(), "minecraft:destructible_by_mining/seconds_to_destroy"),
        (r#"{"minecraft:connection_rule": {"enabled_directions": ["north", "north"]}}"#.to_owned(), "minecraft:connection_rule/enabled_directions"),
        (r#"{"minecraft:instrument_sound": {"left": "note.bit"}}"#.to_owned(), "minecraft:instrument_sound"),
        (r#"{"minecraft:instrument_sound": {}}"#.to_owned(), "minecraft:instrument_sound"),
        (r#"{"minecraft:tags": []}"#.to_owned(), "minecraft:tags"),
        (r#"{"minecraft:tags": [""]}"#.to_owned(), "minecraft:tags"),
        (format!(r#"{{"minecraft:geometry": {{"identifier": "geometry.x", "culling_shape": "minecraft:stairs"}}, {mi}}}"#), "minecraft:geometry/culling_shape"),
        (format!(r#"{{"minecraft:geometry": {{"identifier": "geometry.x", "culling_shape": "_shape"}}, {mi}}}"#), "minecraft:geometry/culling_shape"),
        (format!(r#"{{"minecraft:geometry": {{"identifier": "geometry.x", "culling_layer": "minecraft:culling_layer.glass"}}, {mi}}}"#), "minecraft:geometry/culling_layer"),
        (r#"{"minecraft:geometry": "geometry.x", "minecraft:material_instances": {"*": {"texture": "x", "ambient_occlusion": 11}}}"#.to_owned(), "minecraft:material_instances"),
    ];
    for (components, path) in cases {
        // A Cereal constraint fails the block; `minecraft:tags` has none, so the
        // drop is an information of ours.
        let severity = if path == "minecraft:tags" {
            Severity::Info
        } else {
            Severity::Error
        };
        let (loaded, d) = findings(&block("", &components), &ucf());
        assert!(has_at(&d, invalid_value, severity, path), "{path}: {d:#?}");
        if let Some(loaded) = loaded {
            let name = path.split('/').next().unwrap_or_default();
            assert!(
                !loaded.components.iter().any(|c| matches!(c,
                    bedrock_addon_core::document::ComponentRef::Typed { name: n, .. } if n == name)),
                "{path}: dropped"
            );
        }
    }
}

/// The values within the constraints load.
#[test]
fn values_within_the_constraints_load() {
    let mi = r#""minecraft:material_instances": {"*": {"texture": "x"}}"#;
    let loaded = loads(
        &block(
            "",
            &format!(
                r#"{{"minecraft:geometry": {{"identifier": "geometry.x", "culling_shape": "demo:slab", "culling_layer": "minecraft:culling_layer.leaves"}}, {mi},
                    "minecraft:redstone_producer": {{"power": 15}}, "minecraft:transformation": {{"rotation": [0, 270, 90]}},
                    "minecraft:tags": ["demo:ore"], "minecraft:instrument_sound": {{"up": "note.bit"}}}}"#
            ),
        ),
        &ucf(),
    );
    assert!(loaded.components.get::<Geometry>().is_some());
    assert!(loaded.components.get::<RedstoneProducer>().is_some());
    assert!(loaded.components.get::<Transformation>().is_some());
    assert!(loaded.components.get::<Tags>().is_some());
    assert!(loaded.components.get::<InstrumentSound>().is_some());
}

/// Below 1.26.20 the legacy friction description binds the same range, and a failed
/// constraint refuses the block; inside it, it loads.
#[test]
fn a_legacy_friction_out_of_its_range_refuses_the_block() {
    let legacy = |friction: &str| {
        document(
            "1.21.0",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{"minecraft:friction": {friction}}}}}"#
            ),
        )
    };
    let found = rejected(&legacy("0.95"), &context());
    assert!(
        found
            .iter()
            .any(|f| f.code.kind() == Kind::InvalidValue && f.severity == Severity::Error),
        "{found:#?}"
    );
    let loaded = loads(&legacy("0.9"), &context());
    assert_eq!(loaded.components.get::<Friction>(), Some(&Friction(0.9)));
}

/// A file of 1.26.20 is held to the ranges at the load: a friction below 0 refuses it.
#[test]
fn a_block_of_the_newest_format_is_held_to_its_rules_at_the_load() {
    // A Cereal constraint of a 1.26.20 document fails the block at the load.
    let d = rejected(
        &document(
            "1.26.20",
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:friction": -1}}"#,
        ),
        &context(),
    );
    assert!(
        has_at(&d, invalid_value, Severity::Error, "minecraft:friction"),
        "{d:#?}"
    );
}

/// A rule's finding of a file below 1.26.20 is under the payload's key, where the file has the
/// member and where the parse findings of such a file are.
#[test]
fn a_rule_of_a_legacy_block_reports_under_the_payload_key() {
    let text = document(
        "1.21.60",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:liquid_detection": {"detection_rules": []}}}"#,
    );
    // The legacy description binds `minSize(1)` / `maxSize(1)` of the rules:
    // the block is refused.
    let diagnostics = rejected(&text, &context());
    let at: Vec<String> = diagnostics
        .iter()
        .filter(|f| f.severity >= Severity::Error)
        .map(|f| f.location.json_path.to_string())
        .filter(|path| path.contains("liquid_detection"))
        .collect();
    assert_eq!(
        at,
        ["minecraft:block/components/minecraft:liquid_detection/detection_rules"]
    );
}

/// The legacy descriptions bind the same constraints as the 1.26.20 components for crafting
/// table (list `maxSize(64)`, tag `maxSize(64)`), liquid detection (`minSize(1)`,
/// `maxSize(1)`), placement filter (both lists `maxSize(64)`) and geometry
/// (`bone_visibility` `maxSize(64)`; the geometry constraint logs "invalid bones: cannot use
/// bone visibility feature with: " with code 0x40). A failed constraint is a level-3 failure that refuses the block,
/// so the drop of a legacy document is an Error, not an information.
#[test]
fn a_legacy_description_constraint_refuses_the_block() {
    let tags: Vec<String> = (0..65).map(|i| format!("\"t{i}\"")).collect();
    let bones: Vec<String> = (0..65).map(|i| format!(r#""b{i}": true"#)).collect();
    let filters = vec![r#""demo:x""#; 65].join(", ");
    let mi = r#""minecraft:material_instances": {"*": {"texture": "x"}}"#;
    let cases: Vec<(String, &str)> = vec![
        (
            format!(
                r#"{{"minecraft:crafting_table": {{"crafting_tags": [{}]}}}}"#,
                tags.join(", ")
            ),
            "minecraft:crafting_table/crafting_tags",
        ),
        (
            format!(
                r#"{{"minecraft:crafting_table": {{"crafting_tags": ["{}"]}}}}"#,
                "x".repeat(65)
            ),
            "minecraft:crafting_table/crafting_tags/0",
        ),
        (
            r#"{"minecraft:liquid_detection": {"detection_rules": [{}, {}]}}"#.to_owned(),
            "minecraft:liquid_detection/detection_rules",
        ),
        (
            format!(
                r#"{{"minecraft:geometry": {{"identifier": "geometry.x", "bone_visibility": {{{}}}}}, {mi}}}"#,
                bones.join(", ")
            ),
            "minecraft:geometry/bone_visibility",
        ),
        (
            format!(
                r#"{{"minecraft:geometry": {{"identifier": "minecraft:geometry.full_block", "bone_visibility": {{"a": true}}}}, {mi}}}"#
            ),
            "minecraft:geometry/bone_visibility",
        ),
        (
            format!(
                r#"{{"minecraft:geometry": {{"identifier": "minecraft:geometry.full_block_v1", "bone_visibility": {{"a": true}}}}, {mi}}}"#
            ),
            "minecraft:geometry/bone_visibility",
        ),
        (
            format!(
                r#"{{"minecraft:placement_filter": {{"conditions": [{{"block_filter": [{filters}]}}]}}}}"#
            ),
            "minecraft:placement_filter",
        ),
    ];
    for (components, path) in cases {
        let text = document(
            "1.21.90",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {components}}}"#
            ),
        );
        let d = rejected(&text, &ucf());
        assert!(
            has_at(&d, invalid_value, Severity::Error, path),
            "{path}: {d:#?}"
        );
    }
}

/// A legacy `uv_lock` list binds no size constraint (the game binds the locked UVs
/// with none, where the 1.26.20 component has `maxSize`): the game
/// keeps the component in silence, an information of ours.
#[test]
fn a_legacy_uv_lock_list_of_any_size_is_kept() {
    let uv: Vec<String> = (0..65).map(|i| format!("\"b{i}\"")).collect();
    let text = document(
        "1.21.90",
        &format!(
            r#"{{"description": {{"identifier": "demo:x"}}, "components": {{"minecraft:geometry": {{"identifier": "geometry.x", "uv_lock": [{}]}}, "minecraft:material_instances": {{"*": {{"texture": "x"}}}}}}}}"#,
            uv.join(", ")
        ),
    );
    let loaded = loads(&text, &ucf());
    assert!(loaded.components.get::<Geometry>().is_some(), "kept");
    assert!(
        loaded
            .diagnostics()
            .iter()
            .all(|f| f.severity < Severity::Warning),
        "{:#?}",
        loaded.diagnostics()
    );
}

/// The game's legacy tick component logs
/// "minecraft:tick: maximum ticks in interval range must be more than or equal to minimum
/// ticks" at level 3 and stores both ends as
/// read: a legacy tick whose range is out of order is a kept error and the
/// component stays. The `%s` is the description's name ("minecraft:tick").
#[test]
fn a_legacy_tick_range_out_of_order_is_a_kept_error() {
    let text = document(
        "1.21.90",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:tick": {"interval_range": [20, 10]}}}"#,
    );
    let loaded = loads(&text, &ucf());
    assert!(
        loaded.diagnostics().iter().any(|f| invalid_value(&f.code)
            && f.severity == Severity::Error
            && f.kept
            && f.location
                .json_path
                .to_string()
                .ends_with("minecraft:tick/interval_range")),
        "{:#?}",
        loaded.diagnostics()
    );
    assert!(
        loaded
            .components
            .get::<bedrock_addon_family_block_server::component::Tick>()
            .is_some(),
        "kept"
    );
}

/// The game's legacy selection box component logs
/// "`minecraft:selection_box`: origin can't be below (-8, 0, -8) and can't be more than
/// (8, 16, 8)" at level 3 and "... origin with added
/// size ...", each on its own test, and stores the box as read:
/// two kept errors.
#[test]
fn a_legacy_selection_box_out_of_its_bounds_is_a_kept_error() {
    let cases = [
        (
            r#"{"origin": [-9, 0, -8], "size": [1, 1, 1]}"#,
            "minecraft:selection_box: origin can't be below (-8, 0, -8) and can't be more than (8, 16, 8)",
            1,
        ),
        (
            r#"{"origin": [0, 0, 0], "size": [9, 1, 1]}"#,
            "minecraft:selection_box: origin with added size can't be below (-8, 0, -8) and can't be more than (8, 16, 8)",
            1,
        ),
        (r#"{"origin": [-8, 0, -8], "size": [16, 16, 16]}"#, "", 0),
    ];
    for (selection, text, count) in cases {
        let doc = document(
            "1.21.90",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{"minecraft:selection_box": {selection}}}}}"#
            ),
        );
        let loaded = loads(&doc, &ucf());
        let kept: Vec<_> = loaded
            .diagnostics()
            .iter()
            .filter(|f| f.severity == Severity::Error && f.kept)
            .collect();
        assert_eq!(
            kept.len(),
            count,
            "{selection}: {:#?}",
            loaded.diagnostics()
        );
        if count == 1 {
            assert!(
                kept[0]
                    .location
                    .json_path
                    .to_string()
                    .ends_with("minecraft:selection_box"),
                "{selection}: {:#?}",
                kept[0]
            );
            assert!(
                kept[0].code.to_string().contains(text),
                "{selection}: {:#?}",
                kept[0].code
            );
        }
        assert!(
            loaded
                .components
                .get::<bedrock_addon_family_block_server::component::SelectionBox>()
                .is_some()
        );
    }
}

/// A container's `slot_count` is in `1..=54` and its `title` 1 to 256 bytes long: out of those
/// the block is refused at the member.
#[test]
fn a_container_out_of_its_ranges_is_refused_at_the_member() {
    for bad in [r#"{"slot_count": 0}"#, r#"{"slot_count": 55}"#] {
        let d = rejected(&container(bad), &ucf());
        assert_eq!(
            errors_at(
                &d,
                invalid_value,
                "components/minecraft:block_entity/container/slot_count"
            )
            .len(),
            1,
            "{bad}"
        );
    }
    let long = "t".repeat(257);
    for bad in [
        r#"{"slot_count": 9, "title": ""}"#.to_owned(),
        format!(r#"{{"slot_count": 9, "title": "{long}"}}"#),
    ] {
        let d = rejected(&container(&bad), &ucf());
        assert_eq!(
            errors_at(
                &d,
                invalid_value,
                "components/minecraft:block_entity/container/title"
            )
            .len(),
            1
        );
    }
}

#[test]
fn a_container_at_the_edges_of_its_ranges_loads() {
    let edge = "t".repeat(256);
    for good in [
        r#"{"slot_count": 1}"#.to_owned(),
        r#"{"slot_count": 54}"#.to_owned(),
        format!(r#"{{"slot_count": 9, "title": "{edge}"}}"#),
    ] {
        let _ = loads(&container(&good), &ucf());
    }
}

/// `instrument_sound` holds at most two faces (`maxSize(2)`, implied by its `up`/`down` keys):
/// a third face is no key of the regex and the constraint fails the block.
#[test]
fn instrument_sound_holds_at_most_two_faces() {
    let three = newest(
        r#""minecraft:instrument_sound": {"up": "note.bit", "down": "note.bell", "left": "note.bit"}"#,
    );
    let d = rejected(&three, &context());
    assert_eq!(
        errors_at(&d, invalid_value, "components/minecraft:instrument_sound").len(),
        1,
        "{d:#?}"
    );
}

/// Below 1.26.20 a `random_offset` that pushes the box out of the block is clamped, with the
/// legacy text (`%f`), and the component kept.
#[test]
fn a_legacy_random_offset_out_of_the_block_is_clamped() {
    let base = with_components;
    let block = loads(
        &base(
            "1.21.110",
            r#"{"minecraft:random_offset": {"x": {"range": {"min": -2, "max": 2}}}}"#,
        ),
        &context(),
    );
    let offset = block.components.get::<RandomOffset>().expect("kept");
    let x = offset.x.as_ref().unwrap();
    assert_eq!((x.range.min, x.range.max), (0.0, 0.0));
    expect(
        block.diagnostics(),
        |c| matches!(c.id(), "block_server/random_offset_restricted"),
        Severity::Warning,
        "Random offset pushes collision box outside of cube for 'x->min'. Restricting value from -2.000000 to 0.000000",
    );
}
