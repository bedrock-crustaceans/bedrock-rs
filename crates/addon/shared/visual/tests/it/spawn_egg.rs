//! `spawn_egg`: its texture and frame, its colours and the defaults of each.

use bedrock_addon_shared_visual::{Color, SpawnEgg};

use crate::common::*;

/// No texture, frame zero, and both colours nil: zero in every channel, alpha included.
#[test]
fn an_empty_spawn_egg_has_the_game_s_defaults() {
    let egg: SpawnEgg = parse("{}");
    let info = egg.resolved();
    assert_eq!(info.texture, "");
    assert_eq!(info.texture_index, 0);
    assert_eq!(info.base_color, Color::NIL);
    assert_eq!(info.overlay_color, Color::NIL);
    assert_eq!(
        Color::NIL,
        Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0
        }
    );
}

#[test]
fn rrggbb_has_alpha_zero() {
    let egg: SpawnEgg = parse(r##"{ "base_color": "#ff0000" }"##);
    assert_eq!(
        egg.resolved().base_color,
        Color {
            r: 1.0,
            g: 0.0,
            b: 0.0,
            a: 0.0
        }
    );
}

/// The game reads a colour without its `#` as the default and says nothing; the text is kept
/// as written.
#[test]
fn a_colour_without_its_hash_is_the_default_and_kept_as_written() {
    let egg: SpawnEgg = parse(r#"{ "overlay_color": "red" }"#);
    assert_eq!(egg.resolved().overlay_color, Color::NIL);
    assert_eq!(egg.overlay_color.as_deref(), Some("red"));
}

#[test]
fn aarrggbb_carries_its_alpha() {
    let color = Color::from_hex("#80ff8000").unwrap();
    assert_eq!(color.a, 128.0 / 255.0);
    assert_eq!((color.r, color.g, color.b), (1.0, 128.0 / 255.0, 0.0));
}

#[test]
fn unreadable_colours_keep_the_default() {
    for text in ["", "#", "#xyz", "#123456789", "ff0000"] {
        assert_eq!(Color::from_hex(text), None, "{text:?}");
    }
}

#[test]
fn the_texture_and_its_index_are_read() {
    let egg: SpawnEgg = parse(r#"{ "texture": "spawn_egg", "texture_index": 3 }"#);
    let info = egg.resolved();
    assert_eq!((info.texture, info.texture_index), ("spawn_egg", 3));
}

/// The game's result for a negative index (`asUInt(0)` of a negative int) is not known; we
/// read it as zero.
#[test]
fn a_negative_texture_index_reads_as_zero() {
    let egg: SpawnEgg = parse(r#"{ "texture_index": -2 }"#);
    assert_eq!(egg.resolved().texture_index, 0);
}

/// Whether the game's hex parse stops at a non-hex digit or fails outright is not known; we
/// keep the default.
#[test]
fn a_colour_with_a_non_hex_digit_keeps_the_default() {
    assert_eq!(Color::from_hex("#ff00zz"), None);
    let egg: SpawnEgg = parse(r##"{ "base_color": "#ff00zz" }"##);
    assert_eq!(egg.resolved().base_color, Color::NIL);
}
