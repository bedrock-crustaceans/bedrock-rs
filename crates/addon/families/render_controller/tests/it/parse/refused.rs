//! What the render controller schema refuses. The schema is strict, as the game's is: a member
//! it does not know, a member of the wrong type or a missing required one fails the whole file,
//! not only the controller.

use bedrock_addon_core::diagnostic::Severity;

use crate::common::{
    NO_ELEMENT, OK, TYPE_ERROR, expect, expect_at, expect_prefix, file, lines, loaded, parse,
    rejected, rp, test_controller, with,
};

#[test]
fn a_file_without_render_controllers_is_refused() {
    let d = rejected(parse(r#"{"format_version": "1.8.0"}"#, &rp(1, 21, 100)));
    expect(
        &d,
        "core/required_child",
        Severity::Error,
        "Required child render_controllers not found",
    );
}

/// An object without a controller: the pattern child is required too.
#[test]
fn an_empty_render_controllers_object_is_refused() {
    let d = rejected(parse(&file(""), &rp(1, 21, 100)));
    expect(
        &d,
        "core/required_child",
        Severity::Error,
        r"Required child controller\.render\.[a-zA-Z0-9_.:-]+ not found",
    );
}

#[test]
fn an_unknown_member_refuses_the_whole_file() {
    let text = file(&format!(
        r"{OK}, {}",
        test_controller(r#""is_invisible_color": {}"#)
    ));
    let d = rejected(parse(&text, &rp(1, 21, 100)));
    expect_at(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'is_invisible_color' not valid here.",
        "render_controllers/controller.render.test/is_invisible_color",
    );
    // An unknown root member fails the file as well.
    let text = with("").replace("{\"format_version\"", "{\"extra\": 1, \"format_version\"");
    let d = rejected(parse(&text, &rp(1, 21, 100)));
    expect(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'extra' not valid here.",
    );
}

#[test]
fn a_key_that_is_no_controller_name_is_refused() {
    for key in [
        "controller.render.",
        "controller.animation.x",
        "cow",
        "controller.render.a b",
    ] {
        let text = file(&format!(
            r#""{key}": {{"geometry": "geometry.default", "textures": ["texture.default"]}}"#
        ));
        let d = rejected(parse(&text, &rp(1, 21, 100)));
        expect(
            &d,
            "core/child_not_valid",
            Severity::Error,
            &format!("child '{key}' not valid here."),
        );
    }
    // `_`, `.`, `:` and `-` are name characters.
    loaded(parse(
        &file(
            r#""controller.render.a_b.c:d-e9": {"geometry": "geometry.default", "textures": ["texture.default"]}"#,
        ),
        &rp(1, 21, 100),
    ));
}

#[test]
fn a_member_that_failed_is_not_also_reported_missing() {
    // The required check of a node runs only when all of its members validated.
    let text = file(r#""controller.render.test": {"geometry": 1, "textures": ["t"]}"#);
    let d = rejected(parse(&text, &rp(1, 21, 100)));
    expect_prefix(&d, "core/unknown_child_option", Severity::Error, TYPE_ERROR);
    assert_eq!(d.len(), 1, "{:?}", lines(&d));
    // Nor is a required member next to an unknown one.
    let text = file(r#""controller.render.test": {"nope": 1, "textures": ["t"]}"#);
    let d = rejected(parse(&text, &rp(1, 21, 100)));
    assert_eq!(d.len(), 1, "{:?}", lines(&d));
}

#[test]
fn a_controller_without_geometry_refuses_the_file() {
    let text = file(&format!(
        r#"{OK}, "controller.render.test": {{"textures": ["Texture.default"]}}"#
    ));
    let d = rejected(parse(&text, &rp(1, 21, 100)));
    expect_at(
        &d,
        "core/required_child",
        Severity::Error,
        "Required child geometry not found",
        "render_controllers/controller.render.test",
    );
}

#[test]
fn a_value_of_the_wrong_type_is_a_type_error() {
    for member in [
        r#""geometry": 1"#,
        r#""textures": "texture.default""#,
        r#""textures": [1]"#,
        r#""materials": {}"#,
        r#""materials": ["x"]"#,
        r#""part_visibility": [[]]"#,
        r#""arrays": []"#,
        r#""arrays": {"textures": []}"#,
        r#""arrays": {"textures": {"array.x": "texture.default"}}"#,
        r#""arrays": {"textures": {"array.x": [true]}}"#,
        r#""color": []"#,
        r#""color": {"r": null}"#,
        r#""color": {"r": []}"#,
        r#""uv_anim": []"#,
        r#""uv_anim": {"offset": 1, "scale": [1, 1]}"#,
        r#""uv_anim": {"offset": [{}, 1], "scale": [1, 1]}"#,
        r#""light_color_multiplier": {}"#,
        r#""ignore_lighting": 1"#,
        r#""filter_lighting": "true""#,
        r#""rebuild_animation_matrices": "yes""#,
    ] {
        let text = file(&format!(
            r#""controller.render.test": {{"geometry": "geometry.default", "textures": ["texture.default"], {member}}}"#
        ));
        let d = rejected(parse(&text, &rp(1, 21, 100)));
        assert!(
            d.iter().any(|f| f.code.id() == "core/unknown_child_option"
                && f.severity == Severity::Error
                && f.code.to_string().starts_with(TYPE_ERROR)),
            "{member}: {:?}",
            lines(&d)
        );
    }
    // The root and the two envelope members.
    for text in [
        "[]".to_owned(),
        r#"{"format_version": "1.8.0", "render_controllers": []}"#.to_owned(),
        file(r#""controller.render.test": []"#),
    ] {
        let d = rejected(parse(&text, &rp(1, 21, 100)));
        expect_prefix(&d, "core/unknown_child_option", Severity::Error, TYPE_ERROR);
    }
}

#[test]
fn a_bone_pattern_outside_the_game_s_charset_is_refused() {
    let text = file(
        r#""controller.render.test": {"geometry": "geometry.default", "textures": ["texture.default"], "materials": [{"left-arm": "Material.default"}]}"#,
    );
    let d = rejected(parse(&text, &rp(1, 21, 100)));
    expect_at(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'left-arm' not valid here.",
        "render_controllers/controller.render.test/materials/0/left-arm",
    );
    // The same charset holds for `part_visibility`.
    let d = rejected(parse(
        &with(r#""part_visibility": [{"left arm": 1}]"#),
        &rp(1, 21, 100),
    ));
    expect(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'left arm' not valid here.",
    );
}

#[test]
fn an_empty_array_where_an_element_is_required_is_refused() {
    for (member, at) in [
        (r#""textures": []"#, "textures"),
        (r#""textures": ["t"], "materials": []"#, "materials"),
        (
            r#""textures": ["t"], "part_visibility": []"#,
            "part_visibility",
        ),
        (
            r#""textures": ["t"], "arrays": {"textures": {"Array.skins": []}}"#,
            // The key as the file spells it, not as the fold reads it.
            "arrays/textures/Array.skins",
        ),
    ] {
        let file = file(&format!(
            r#"{OK}, "controller.render.test": {{"geometry": "geometry.default", {member}}}"#
        ));
        let d = rejected(parse(&file, &rp(1, 21, 100)));
        expect_at(
            &d,
            "core/invalid_value_worded",
            Severity::Error,
            NO_ELEMENT,
            &format!("render_controllers/controller.render.test/{at}"),
        );
    }
}

#[test]
fn an_empty_object_where_a_pattern_is_required_is_refused() {
    for (member, pattern) in [
        (r#""part_visibility": [{}]"#, "[a-zA-Z0-9_.:*]+"),
        (r#""materials": [{}]"#, "[a-zA-Z0-9_.:*]+"),
        (r#""arrays": {"textures": {}}"#, r"array\.[a-zA-Z0-9_.:-]+"),
    ] {
        let d = rejected(parse(&with(member), &rp(1, 21, 100)));
        expect(
            &d,
            "core/required_child",
            Severity::Error,
            &format!("Required child {pattern} not found"),
        );
    }
}

#[test]
fn text_that_is_no_json_is_refused_with_the_parser_s_error() {
    let d = rejected(parse(
        r#"{"format_version": "1.8.0", "render_controllers": {"#,
        &rp(1, 21, 100),
    ));
    expect_prefix(
        &d,
        "render_controller/error_parsing",
        Severity::Error,
        "error parsing render_controllers/x.json:\n",
    );
    assert_eq!(d.len(), 1);
}

#[test]
fn an_empty_file_is_refused_with_the_parser_s_error() {
    let d = rejected(parse("", &rp(1, 21, 100)));
    expect_prefix(
        &d,
        "render_controller/error_parsing",
        Severity::Error,
        "error parsing render_controllers/x.json:\n",
    );
}
