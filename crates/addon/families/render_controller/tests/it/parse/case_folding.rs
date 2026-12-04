//! The game lowers the case of a render controller file before it reads it, except inside
//! apostrophes (Molang string literals) and after an unpaired one, and except a capital written
//! as an escape. What that leaves of keys, patterns, array names and expressions.

use bedrock_addon_core::diagnostic::{Kind, Severity};
use bedrock_addon_core::molang::Molang;

use crate::common::{
    UNFOLDED, clean, esc, expect_at, file, find, fixture, loaded, parse, rejected, rp, with,
};

#[test]
fn the_vanilla_rabbit_file_is_folded_outside_its_string_literals() {
    let text = fixture("rabbit.render_controllers.json");
    let document = loaded(parse(&text, &rp(1, 21, 100)));
    clean(document.diagnostics());
    let rabbit = &document.render_controllers["controller.render.rabbit"];
    assert_eq!(
        rabbit.textures[0].as_str(),
        "query.get_name == 'Toast' ? texture.toast : array.skins[query.variant]"
    );
    assert_eq!(
        rabbit.arrays.as_ref().unwrap().textures["array.skins"][0].as_str(),
        "texture.brown"
    );
}

#[test]
fn keys_and_values_are_folded_to_lower_case() {
    let custom = r#"{"Format_Version": "1.8.0", "Render_Controllers": {"Controller.Render.Foo": {
        "Arrays": {"Textures": {"Array.Skins": ["Texture.A"]}},
        "Geometry": "Geometry.Default", "Textures": ["Array.Skins[Q.Variant]"]}}}"#;
    let document = loaded(parse(custom, &rp(1, 21, 100)));
    clean(document.diagnostics());
    let foo = document.get("Controller.Render.FOO").unwrap();
    assert_eq!(foo.geometry.as_str(), "geometry.default");
    assert_eq!(foo.textures[0].as_str(), "array.skins[q.variant]");
    assert!(
        foo.arrays
            .as_ref()
            .unwrap()
            .textures
            .contains_key("array.skins")
    );
}

/// An apostrophe in a texture path stops the fold for the rest of the file, so a capital key
/// after it is unknown to the strict schema; an information says which apostrophe did it.
/// Without the apostrophe the key is folded and the file loads.
#[test]
fn a_capital_key_after_an_apostrophe_is_refused_with_a_hint_at_the_apostrophe() {
    let text = "{\"format_version\": \"1.8.0\", \"render_controllers\": {\n\"controller.render.a\": {\n\"textures\": [\"textures/entity/bob's_hat\"],\n\"Geometry\": \"geometry.default\"}}}";
    let d = rejected(parse(text, &rp(1, 21, 100)));
    expect_at(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'Geometry' not valid here.",
        "render_controllers/controller.render.a/Geometry",
    );
    let hint = find(&d, "core/case_folding_disabled_at_line", Severity::Info).unwrap();
    assert_eq!(
        hint.code.to_string(),
        "an apostrophe at line 3 disabled case folding"
    );
    assert_eq!(
        hint.location.json_path.to_string(),
        "render_controllers/controller.render.a/Geometry"
    );
    loaded(parse(&text.replace("bob's", "bobs"), &rp(1, 21, 100)));
}

#[test]
fn an_error_with_no_apostrophe_before_it_has_no_hint() {
    let d = rejected(parse(&with(r#""nope": 1"#), &rp(1, 21, 100)));
    assert!(
        d.iter()
            .all(|f| !(f.code.kind() == Kind::Lint && f.severity == Severity::Info))
    );
}

/// The vanilla creaking file has a comment with an apostrophe ("there's"); the fold stops
/// there, which the game's own file survives with no finding.
#[test]
fn the_vanilla_creaking_file_stops_folding_at_its_comment_s_apostrophe() {
    let text = fixture("creaking.render_controllers.json");
    let document = loaded(parse(&text, &rp(1, 21, 100)));
    clean(document.diagnostics());
    assert!(
        document
            .diagnostics()
            .iter()
            .all(|f| !(f.code.kind() == Kind::Lint && f.severity == Severity::Info))
    );
    let eyes = &document.render_controllers["controller.render.creaking_eyes"];
    assert_eq!(
        eyes.materials[0].1.as_str(),
        "Array.materials[query.is_invisible ? 0 : 1]"
    );
    assert_eq!(eyes.textures[0].as_str(), "Texture.eyes");
    assert!(
        eyes.arrays
            .as_ref()
            .unwrap()
            .materials
            .contains_key("array.materials")
    );
    assert_eq!(eyes.geometry.as_str(), "geometry.default");
    assert_eq!(eyes.ignore_lighting, Some(true));
    assert_eq!(eyes.part_visibility[0].1, Molang::Bool(false));
}

/// After a comment's apostrophe nothing is folded: the controller key, a bone pattern, an array
/// name and the Molang identifiers keep their capitals, while the literal's first apostrophe
/// ends the comment's span, so the game folds `Toast`.
#[test]
fn after_an_apostrophe_names_patterns_and_identifiers_keep_their_capitals() {
    let document = loaded(parse(UNFOLDED, &rp(1, 21, 100)));
    let c = &document.render_controllers["controller.render.Foo"];
    assert_eq!(c.geometry.as_str(), "Geometry.Default");
    assert_eq!(c.materials[0].0.as_str(), "Head*");
    assert_eq!(c.materials[0].1.as_str(), "Material.Default");
    assert!(
        c.arrays
            .as_ref()
            .unwrap()
            .textures
            .contains_key("array.Skins")
    );
    assert_eq!(
        c.textures[1].as_str(),
        "Q.Get_Name == 'toast' ? Texture.T : Texture.A"
    );
}

#[test]
fn text_the_fold_lowered_is_held_lower_case() {
    let folded = UNFOLDED.replace("// it's\n", "");
    let document = loaded(parse(&folded, &rp(1, 21, 100)));
    clean(document.diagnostics());
    let c = &document.render_controllers["controller.render.foo"];
    assert_eq!(c.materials[0].0.as_str(), "head*");
    assert!(
        c.arrays
            .as_ref()
            .unwrap()
            .textures
            .contains_key("array.skins")
    );
    assert_eq!(
        c.textures[1].as_str(),
        "q.get_name == 'Toast' ? texture.t : texture.a"
    );
}

#[test]
fn a_capital_written_as_an_escape_is_kept_by_the_fold() {
    let text = file(&esc(
        r#""controller.render.Foo": {"geometry": "Geometry.default", "textures": ["texture.default"], "part_visibility": [{"Arm": true}]}"#,
    ));
    let document = loaded(parse(&text, &rp(1, 21, 100)));
    let c = &document.render_controllers["controller.render.Foo"];
    assert_eq!(c.geometry.as_str(), "Geometry.default");
    assert_eq!(c.part_visibility[0].0.as_str(), "Arm");
}
