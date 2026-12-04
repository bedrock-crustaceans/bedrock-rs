//! `spawn_egg` as the family reads it: the members its schema declares and their types.

use bedrock_addon_core::diagnostic::Severity;

use crate::common::*;

#[test]
fn an_undeclared_spawn_egg_member_is_refused() {
    let d = rejected(attachable(
        &ghost("1.10.0", r#""spawn_egg": {"colour": "red"}"#),
        &cx(),
    ));
    expect(&d, NOT_VALID, Severity::Error, &child("colour"));
}

/// A colour without its `#` is the default colour to the game, which says nothing of it.
#[test]
fn a_spawn_egg_colour_the_game_cannot_read_loads_silently() {
    let members = r##""spawn_egg": {"base_color": "#ff0000", "overlay_color": "red"}"##;
    silent(loaded(attachable(&ghost("1.10.0", members), &cx())).diagnostics());
}

/// The schema's child is an int; a real token is not one.
#[test]
fn a_texture_index_that_is_no_integer_is_the_wrong_type() {
    for value in ["1e39", "1.5"] {
        let members = format!(r#""spawn_egg": {{"texture_index": {value}}}"#);
        let d = rejected(attachable(&ghost("1.10.0", &members), &cx()));
        expect(
            &d,
            "core/unknown_child_option",
            Severity::Error,
            &format!("{TYPE_ERROR}int"),
        );
    }
}
