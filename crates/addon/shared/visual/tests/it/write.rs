//! Writing the shared members back: as they were read, and a scale as the shortest number of
//! its `f32`.

use bedrock_addon_core::molang::Molang;
use bedrock_addon_core::schema::FromJson;
use bedrock_addon_json::{Indent, WriteStyle, Writing, write_text};
use bedrock_addon_shared_visual::history;
use bedrock_addon_shared_visual::{ControllerUse, HeldItemScale, Scripts, SpawnEgg};

use crate::common::*;

/// Parses `json` (compact, members in declaration order) and requires it written back
/// byte for byte.
fn round_trip<T: FromJson + bedrock_addon_json::ToJson>(json: &str) {
    let value: T = parse(json);
    assert_eq!(write(&value), json);
}

/// The crate's write-back (`bedrock_addon_json::write_text`), compact and without a newline.
fn write_back(scale: &HeldItemScale) -> String {
    let style = WriteStyle {
        indent: Indent::Compact,
        trailing_newline: false,
    };
    let mut out = Vec::new();
    write_text(scale, &mut out, style, Writing::REAL).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn a_render_controller_name_is_written_back_as_read() {
    round_trip::<ControllerUse>(r#""controller.render.pig""#);
}

#[test]
fn a_render_controller_object_writes_back_every_member() {
    round_trip::<ControllerUse>(r#"{"controller.render.a":"q.is_baby","controller.render.b":"1"}"#);
}

#[test]
fn scripts_are_written_back_as_read() {
    round_trip::<Scripts>(
        r#"{"variables":{"variable.a":"public"},"initialize":["variable.x = 1;"],"scaleX":"2.0","scalex":"3.0","animate":["walk",{"idle":"query.is_baby"}]}"#,
    );
    round_trip::<Scripts>("{}");
    round_trip::<history::v1_10_0::Scripts>(
        r#"{"pre_animation":["variable.x = 1;",2,true],"should_update_effects_offscreen":"1.0"}"#,
    );
    round_trip::<history::v1_8_0::Scripts>(r#"{"scale":0.5,"parent_setup":"variable.p = 1;"}"#);
}

#[test]
fn a_spawn_egg_is_written_back_as_read() {
    round_trip::<SpawnEgg>(
        r##"{"texture":"spawn_egg","texture_index":3,"base_color":"#ff0000","overlay_color":"red"}"##,
    );
    round_trip::<SpawnEgg>("{}");
}

#[test]
fn a_held_item_scale_is_written_back_as_read() {
    for json in ["2.0", "0.5", r#""1 +""#, "false"] {
        let scale: HeldItemScale = parse(json);
        assert_eq!(write_back(&scale), json);
    }
}

/// A number is written as the shortest decimal that reads back to its `f32`, not as the
/// `f32` widened to a double: vanilla's sulfur cube has 2.678. `HeldItemScale::Number(f32)` has
/// no room for the token kind, so an integer token is written as the shortest real text of the
/// same value, which the game reads as the same scale (a number takes the "> 0" path whatever
/// its token kind).
#[test]
fn a_held_item_scale_is_written_as_the_shortest_number_of_its_f32() {
    for (json, written) in [
        ("2.678", "2.678"),
        ("0.1", "0.1"),
        ("1.1", "1.1"),
        ("3", "3.0"),
        ("1e-3", "0.001"),
        ("16777217", "16777216.0"),
        ("0.30000001192092896", "0.3"),
    ] {
        let scale: HeldItemScale = parse(json);
        assert_eq!(write_back(&scale), written, "{json}");
        // The written number reads back to the same value.
        assert_eq!(parse::<HeldItemScale>(&write_back(&scale)), scale, "{json}");
    }
}

#[test]
fn a_molang_constant_held_item_scale_is_written_as_its_number() {
    let constant = HeldItemScale::Molang(Molang::Const(2.678));
    assert_eq!(write_back(&constant), "2.678");
}

#[test]
fn a_held_item_scale_that_is_no_finite_number_is_not_written() {
    for bad in [f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
        let mut out = Vec::new();
        let style = WriteStyle {
            indent: Indent::Compact,
            trailing_newline: false,
        };
        assert!(
            write_text(&HeldItemScale::Number(bad), &mut out, style, Writing::REAL).is_err(),
            "{bad}"
        );
    }
}
