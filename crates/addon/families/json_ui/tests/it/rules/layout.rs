//! The findings about layout axes and animations.

use bedrock_addon_family_json_ui::AnimationType;

use crate::common::*;

#[test]
fn each_malformed_axis_of_a_file_is_reported() {
    check("malformed_axes");
}

#[test]
fn each_malformed_axis_of_each_layout_key_is_reported() {
    for (axis, text) in [
        (r#""wide""#, "Unrecognized token!"),
        ("true", "Trying to give JSON value without a number value!"),
        (r#""100""#, "Dangling number (no % or px in Size)"),
    ] {
        for key in ["size", "offset", "min_size", "max_size"] {
            expect(
                &format!(r#""k": {{ "type": "panel", "{key}": [ "100%", {axis} ] }}"#),
                if text.starts_with("Unrecognized token") {
                    "json_ui/unrecognized_token"
                } else if text.starts_with("Trying to give") {
                    "json_ui/not_a_number"
                } else {
                    "json_ui/dangling_number"
                },
                text,
                &format!("k/{key}/1"),
            );
        }
    }
    clean(
        r#""k": { "type": "panel", "size": [ "100%c + 2px", "default" ], "offset": [ 0, -4 ], "min_size": [ "$w", "fill" ], "max_size": [ "100%sm", "100% - 4px" ] }"#,
    );
}

#[test]
fn each_bad_animation_of_a_file_is_reported() {
    check("animation_rules");
}

#[test]
fn an_anim_type_that_is_no_string_is_reported() {
    expect(
        r#""k": { "anim_type": 5 }"#,
        "json_ui/expected_string",
        "JSON UI parse failure - expected a string.",
        "k/anim_type",
    );
}

#[test]
fn every_animation_type_with_matching_endpoints_is_clean() {
    for (anim_type, _) in AnimationType::ALL {
        let name = anim_type.name();
        let found = lint(&format!(
            r#""k": {{ "anim_type": "{name}", "from": [0, 0], "to": [0, 0] }}"#
        ));
        assert!(found.is_empty(), "{name}: {found:?}");
    }
    // a frame count of 0 is the one bad value; it is the flip book's rule
    clean(r#""k": { "anim_type": "flip_book", "initial_uv": [0, 0], "frame_count": 1 }"#);
}

#[test]
fn a_layout_animation_needs_both_endpoints() {
    for kind in ["offset", "size"] {
        let animation = |members: &str| format!(r#""k": {{ "anim_type": "{kind}", {members} }}"#);
        for members in [r#""from": [0, 0]"#, r#""to": [0, 0]"#, r#""duration": 1"#] {
            expect(
                &animation(members),
                "json_ui/no_axis_offset",
                "The animation needs to have a specified axis offset.",
                "k",
            );
        }
    }
}

#[test]
fn the_endpoints_of_a_layout_animation_must_match() {
    for kind in ["offset", "size"] {
        let animation = |members: &str| format!(r#""k": {{ "anim_type": "{kind}", {members} }}"#);
        for (members, text) in [
            (
                r#""from": ["0px", "0px"], "to": ["0px", "100% + 2px"]"#,
                "The animation needs to have the same number y values.",
            ),
            (
                r#""from": ["0px + 1px", "0px"], "to": ["0px", "0px"]"#,
                "The animation needs to have the same number x values.",
            ),
            (
                r#""from": ["100% + 2px", "0px"], "to": ["100% - 2px", "0px"]"#,
                "All value's operations need to match with each other.",
            ),
            (
                r#""from": ["100%", "0px"], "to": ["100px", "0px"]"#,
                "All value's types need to match with each other.",
            ),
            (
                r#""from": ["100%c", "0px"], "to": ["100%", "0px"]"#,
                "All value's types need to match with each other.",
            ),
        ] {
            let found = one(&animation(members));
            assert_eq!(
                (found.0, found.1.as_str()),
                (
                    if text.ends_with("same number y values.") {
                        "json_ui/y_count_differs"
                    } else if text.ends_with("same number x values.") {
                        "json_ui/x_count_differs"
                    } else if text.contains("operations") {
                        "json_ui/operations_differ"
                    } else {
                        "json_ui/types_differ"
                    },
                    text
                ),
                "{members}"
            );
        }
        clean(&animation(
            r#""from": ["100% - 2px", 0], "to": ["50% - 8px", 10]"#,
        ));
        clean(&animation(r#""from": "$from", "to": [0, 0]"#));
    }
}

#[test]
fn the_endpoint_rules_are_the_layout_animations_only() {
    clean(r#""k": { "anim_type": "alpha" }"#);
}

/// The game never reads the flip-book keys for this type, silently; we report them unused.
#[test]
fn an_aseprite_flip_book_does_not_read_the_flip_book_keys() {
    check("aseprite_flip_book");
}

#[test]
fn a_number_endpoint_pairs_with_any_unit() {
    // Vanilla's own screen animations run from `0` to `"100%"` and from `"-100%"` to
    // `0`; a leading minus is the number's sign, not an operation
    for kind in ["offset", "size"] {
        clean(&format!(
            r#""k": {{ "anim_type": "{kind}", "from": [0, "-100%"], "to": ["100%", 0] }}"#
        ));
        clean(&format!(
            r#""k": {{ "anim_type": "{kind}", "from": ["-25%", "0px"], "to": ["25%", "-4px"] }}"#
        ));
    }
}
