//! Writing a render controller file back: the pinned text, round trips, the capitals the
//! fold left, the controllers the game dropped, and the values a file cannot hold.

use bedrock_addon_core::diagnostic::{Diagnostics, Kind, Severity};
use bedrock_addon_core::document::{Content, Placed};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::molang::MolangSource;
use bedrock_addon_family_render_controller::{RenderController, RenderControllerFile, fold_case};
use bedrock_addon_json::EncodeError;
use bedrock_addon_test_support::written_pins::{
    assert_as_pinned, fixtures_below, parse as parse_alone, render, written,
};

use crate::common::{
    OK, UNFOLDED, esc, file, fixture, lines, loaded, parse, round_trip, rp, unchecked, with,
};
use crate::generate::{Rng, document, written_keys};

const PATH: &str = "render_controllers/x.json";

/// Files that reach each member: the arrays of each kind, both bone lists (a material that is
/// a number), every colour, `uv_anim`, the flags, Molang in each form, keys out of order.
const PROBES: &[&str] = &[
    r#"{"format_version": "1.8.0", "render_controllers": {"controller.render.z": {"arrays": {"geometries": {"Array.g": ["Geometry.a", "Geometry.b"]}, "materials": {"Array.m": ["Material.default"]}, "textures": {"Array.t": ["Texture.default"]}}, "geometry": "Array.g[q.variant]", "materials": [{"*": "Material.default"}, {"head": 0}], "textures": ["Texture.default", "Array.t[0]"], "part_visibility": [{"*": true}, {"leg*": "q.is_baby"}, {"arm": 1}, {"tail": {"expression": "q.x", "version": "1.20.0"}}], "color": {"r": 1, "g": 0.5, "b": "q.c", "a": 1.0}, "overlay_color": {"r": 0}, "on_fire_color": {"a": 0.25}, "is_hurt_color": {"g": 1}, "uv_anim": {"offset": [0, "q.t"], "scale": [1, 0.5]}, "light_color_multiplier": 1.5, "ignore_lighting": true, "filter_lighting": true, "rebuild_animation_matrices": false}, "controller.render.a": {"geometry": "Geometry.default"}}}"#,
    r#"{"format_version": "1.10.0", "render_controllers": {"controller.render.b": {"geometry": "Geometry.default", "textures": [], "arrays": {"textures": {}}}}}"#,
];

/// What `to_json` writes for every fixture that loads and for probes of each member, pinned in
/// `it/written.pins` (`bedrock_addon_test_support::written_pins`).
#[test]
fn the_render_controller_file_is_written_as_pinned() {
    let mut cases: Vec<(String, String)> = Vec::new();
    // The family's fixtures, with its pack fragment of `bedrock_addon`'s determinism stack.
    for (name, text) in fixtures_below(env!("CARGO_MANIFEST_DIR"), "", ".json") {
        if parse_alone::<RenderControllerFile>(PATH, &text).is_ok() {
            cases.push((name, written::<RenderControllerFile>(PATH, &text)));
        }
    }
    for probe in PROBES {
        cases.push((
            (*probe).to_owned(),
            written::<RenderControllerFile>(PATH, probe),
        ));
    }
    assert_as_pinned(
        env!("CARGO_MANIFEST_DIR"),
        "it/written.pins",
        &render(&cases),
    );
}

#[test]
fn the_vanilla_files_round_trip() {
    for name in [
        "armor_stand.render_controllers.json",
        "bow.render_controllers.json",
        "rabbit.render_controllers.json",
    ] {
        let document = loaded(parse(&fixture(name), &rp(1, 21, 100)));
        round_trip(&document, |t| parse(t, &rp(1, 21, 100)));
    }
}

/// A document of each member form the parse tests read, written and read back as the same
/// value, at the pack version each is read at.
#[test]
fn a_document_of_each_member_form_round_trips() {
    for (text, cx) in [
        (with(r#""filter_lighting": true"#), rp(1, 21, 100)),
        (
            with(r#""uv_anim": {"offset": [0, 0.5], "scale": [1, 2]}"#),
            rp(1, 21, 100),
        ),
        (with(r#""color": {"r": 0.5}"#), rp(1, 21, 100)),
        (with(r#""on_fire_color": {}"#), rp(1, 16, 0)),
        (
            with(r#""part_visibility": [{"a": 1}, {"b": false}, {"c": "query.is_baby"}]"#),
            rp(1, 21, 100),
        ),
        (
            with(
                r#""color": {"r": 0.5, "g": true, "b": "this", "a": "q.is_baby ? 0.5 : 1"},
                   "part_visibility": [{"head": 1}, {"body": false}, {"arm*": "query.is_baby"}],
                   "uv_anim": {"offset": [0, "math.mod(q.life_time, 1.0)"], "scale": [1, 1]}"#,
            ),
            rp(1, 21, 100),
        ),
    ] {
        let document = loaded(parse(&text, &cx));
        round_trip(&document, |t| parse(t, &cx));
    }
}

/// The capitals the creaking file's comment kept are written as escapes the fold does not
/// reach, so the written file (which has no comment) reads back as the same value.
#[test]
fn the_vanilla_creaking_file_is_written_with_its_kept_capitals_escaped() {
    let document = loaded(parse(
        &fixture("creaking.render_controllers.json"),
        &rp(1, 21, 100),
    ));
    let text = document.to_json().unwrap();
    assert!(text.contains(&esc("\"Texture.eyes\"")), "{text}");
    assert_eq!(fold_case(&text), text);
    round_trip(&document, |t| parse(t, &rp(1, 21, 100)));
}

#[test]
fn a_partial_color_is_written_with_the_one_channel_written() {
    let document = loaded(parse(&with(r#""color": {"r": 0.5}"#), &rp(1, 21, 100)));
    assert!(
        document.to_json().unwrap().contains(
            r#""color": {
        "r": 0.5
      }"#
        ),
        "{}",
        document.to_json().unwrap()
    );
}

#[test]
fn the_defaults_are_not_written_back() {
    let document = loaded(parse(&file(OK), &rp(1, 21, 100)));
    let text = document.to_json().unwrap();
    for member in [
        "color",
        "uv_anim",
        "lighting",
        "arrays",
        "materials",
        "part_visibility",
    ] {
        assert!(!text.contains(member), "{text}");
    }
}

#[test]
fn written_scalars_are_written_back() {
    let document = loaded(parse(
        &with(
            r#""ignore_lighting": false, "rebuild_animation_matrices": true, "light_color_multiplier": 0.5, "arrays": {}"#,
        ),
        &rp(1, 21, 100),
    ));
    let text = document.to_json().unwrap();
    assert!(text.contains(r#""ignore_lighting": false"#), "{text}");
    assert!(text.contains(r#""arrays": {}"#), "{text}");
    round_trip(&document, |t| parse(t, &rp(1, 21, 100)));
}

/// Written one pattern per element, the order of the materials survives a round trip, in one
/// object or apart.
#[test]
fn the_material_order_survives_a_round_trip() {
    for materials in [
        r#"[{"saddle": "Material.a", "*": "Material.b"}]"#,
        r#"[{"saddle": "Material.a"}, {"*": "Material.b"}]"#,
    ] {
        let text = file(&format!(
            r#""controller.render.test": {{"geometry": "geometry.default", "textures": ["texture.default"], "materials": {materials}}}"#
        ));
        let document = loaded(parse(&text, &rp(1, 21, 100)));
        round_trip(&document, |t| parse(t, &rp(1, 21, 100)));
    }
}

#[test]
fn capitals_the_fold_left_are_written_so_that_the_game_reads_them_again() {
    let document = loaded(parse(UNFOLDED, &rp(1, 21, 100)));
    let text = document.to_json().unwrap();
    // No capital is left where the game's fold would lower it: the fold changes nothing.
    assert_eq!(fold_case(&text), text, "{text}");
    for written in [
        esc(r#""controller.render.Foo""#),
        esc(r#""Head*""#),
        esc(r#""array.Skins""#),
        esc(r#""Geometry.Default""#),
        // The literal's first apostrophe ends the comment's span, so the game folds `Toast`;
        // written, the literal is a span of its own again.
        format!(
            "{}'toast'{}",
            esc("Q.Get_Name == "),
            esc(" ? Texture.T : Texture.A")
        ),
    ] {
        assert!(text.contains(&written), "{written} not in {text}");
    }
    // Keys, bone patterns, array names and Molang identifiers read back as they were held.
    round_trip(&document, |t| parse(t, &rp(1, 21, 100)));
}

#[test]
fn text_the_fold_lowered_is_written_lower_case() {
    let folded = UNFOLDED.replace("// it's\n", "");
    let document = loaded(parse(&folded, &rp(1, 21, 100)));
    let text = document.to_json().unwrap();
    assert!(!text.contains("\\u"), "{text}");
    assert!(text.contains("'Toast'"), "{text}");
    round_trip(&document, |t| parse(t, &rp(1, 21, 100)));
}

#[test]
fn a_capital_kept_by_an_escape_is_written_as_one() {
    let text = file(&esc(
        r#""controller.render.Foo": {"geometry": "Geometry.default", "textures": ["texture.default"], "part_visibility": [{"Arm": true}]}"#,
    ));
    let document = loaded(parse(&text, &rp(1, 21, 100)));
    let written = document.to_json().unwrap();
    assert!(
        written.contains(&esc(r#""controller.render.Foo""#)),
        "{written}"
    );
    round_trip(&document, |t| parse(t, &rp(1, 21, 100)));
}

#[test]
fn an_odd_apostrophe_in_a_written_string_protects_what_follows_it() {
    // The texture path's apostrophe switches the game's fold off for the rest of the written
    // file too, so the capitals after it are written as they are and still read back.
    let text = "{\"format_version\": \"1.8.0\", \"render_controllers\": {\"controller.render.a\": {\"geometry\": \"geometry.default\", \"textures\": [\"textures/bob's_Hat\", \"Texture.B\"]}}}";
    let document = loaded(parse(text, &unchecked()));
    let c = &document.render_controllers["controller.render.a"];
    assert_eq!(c.textures[0].as_str(), "textures/bob's_Hat");
    assert_eq!(c.textures[1].as_str(), "Texture.B");
    let written = document.to_json().unwrap();
    assert!(
        written.contains("bob's_Hat") && written.contains("\"Texture.B\""),
        "{written}"
    );
    assert_eq!(fold_case(&written), written);
    round_trip(&document, |t| parse(t, &unchecked()));
}

/// A file with a partial `"1.10"` and `materials` bools.
fn partial_version_and_material_bools() -> String {
    file(
        r#""controller.render.test": {"geometry": "geometry.default", "textures": ["texture.default"], "materials": [{"*": true}, {"arm": false}]}"#,
    )
    .replace("\"1.8.0\"", "\"1.10\"")
}

/// A partial `"1.10"` is 1.10.0 to the schema's version node, and is written so.
#[test]
fn a_partial_version_is_written_in_full() {
    let document = loaded(parse(
        &partial_version_and_material_bools(),
        &rp(1, 21, 100),
    ));
    assert_eq!(
        document.format_version,
        bedrock_addon_core::version::FormatVersion::new(1, 10, 0)
    );
    let written = document.to_json().unwrap();
    assert!(
        written.contains(r#""format_version": "1.10.0""#),
        "{written}"
    );
}

/// A `materials` bool is the text `true` / `false` to the controller's parser, and is written
/// as that text; the value read back is the value written.
#[test]
fn a_materials_bool_is_written_as_the_text_the_game_reads() {
    let document = loaded(parse(
        &partial_version_and_material_bools(),
        &rp(1, 21, 100),
    ));
    crate::common::clean(document.diagnostics());
    let written = document.to_json().unwrap();
    assert!(written.contains(r#""*": "true""#), "{written}");
    assert!(written.contains(r#""arm": "false""#), "{written}");
    round_trip(&document, |t| parse(t, &rp(1, 21, 100)));
}

/// A `part_visibility` bool, which the game keeps a constant, stays a bool.
#[test]
fn a_part_visibility_bool_is_written_as_a_bool() {
    let visible = loaded(parse(
        &with(r#""part_visibility": [{"*": true}]"#),
        &rp(1, 21, 100),
    ));
    assert!(visible.to_json().unwrap().contains(r#""*": true"#));
}

/// A controller the game drops is written back as its author wrote it, so a file whose
/// controllers were all dropped still writes text this loader reads, to the same value and the
/// same findings.
#[test]
fn a_file_whose_controllers_were_all_dropped_is_written_back_whole() {
    let text = file(
        r#""controller.render.b": {"geometry": "geometry.b", "color": {"r": 1}},
           "controller.render.a": {"geometry": "geometry.a", "materials": [{"*": "material.default"}]}"#,
    );
    let document = loaded(parse(&text, &rp(1, 21, 100)));
    let errors = |d: &Diagnostics| -> Vec<String> {
        d.iter()
            .filter(|f| f.severity == Severity::Error)
            .map(|f| f.location.json_path.to_string())
            .collect()
    };
    let written = document.to_json().unwrap();
    let again = loaded(parse(&written, &rp(1, 21, 100)));
    assert_eq!(again.value(), document.value(), "{written}");
    assert_eq!(errors(again.diagnostics()), errors(document.diagnostics()));
    assert_eq!(errors(again.diagnostics()).len(), 2);
    assert_eq!(again.to_json().unwrap(), written);
}

#[test]
fn a_dropped_controller_beside_a_loaded_one_is_written_back_in_place() {
    let text = file(&format!(
        r#""controller.render.zz": {{"geometry": "geometry.z"}}, {OK}, "controller.render.aa": {{"geometry": "geometry.a"}}"#
    ));
    let document = loaded(parse(&text, &rp(1, 21, 100)));
    assert_eq!(document.render_controllers.len(), 1);
    assert_eq!(document.dropped.len(), 2);
    let written = document.to_json().unwrap();
    // Sorted keys, loaded and dropped together.
    let at = |key: &str| written.find(key).unwrap();
    assert!(at("controller.render.aa") < at("controller.render.ok"));
    assert!(at("controller.render.ok") < at("controller.render.zz"));
    let again = loaded(parse(&written, &rp(1, 21, 100)));
    assert_eq!(again.value(), document.value());
}

/// A `materials` number is the empty text to the game; written as a string it would fail the
/// whole file, so it is written as a number again.
#[test]
fn a_numeric_material_is_written_as_a_number() {
    let text = file(&format!(
        r#""controller.render.test": {{"geometry": "geometry.default", "textures": ["texture.default"], "materials": [{{"*": 7}}]}}, {OK}"#
    ));
    for cx in [rp(1, 21, 100), rp(1, 16, 0), unchecked()] {
        let document = loaded(parse(&text, &cx));
        let written = document.to_json().unwrap();
        assert!(written.contains(r#""*": 0"#), "{written}");
        let again = loaded(parse(&written, &cx));
        assert_eq!(again.value(), document.value());
        assert_eq!(again.to_json().unwrap(), written);
    }
}

#[test]
fn a_file_without_any_controller_is_refused_with_its_path() {
    let error = RenderControllerFile::new().to_json().unwrap_err();
    let EncodeError::NotRepresentable { at, .. } = error else {
        panic!("{error:?}");
    };
    assert_eq!(at.to_string(), "render_controllers");
}

/// A controller of `geometry` with the default texture, as a caller builds one.
fn controller(geometry: &str) -> RenderController {
    RenderController::new(
        MolangSource::string(geometry, 13),
        vec![MolangSource::string("texture.default", 13)],
    )
}

/// A file built by hand may hold one key as a loaded and as a dropped controller; a JSON object
/// has the key once, so one of the two would be lost.
#[test]
fn a_key_both_loaded_and_dropped_is_refused_with_its_path() {
    let mut file = RenderControllerFile::new();
    for key in ["controller.render.a", "controller.render.both"] {
        file.render_controllers
            .insert(key.to_owned(), controller("geometry.kept"));
    }
    file.dropped.insert(
        "controller.render.z".to_owned(),
        controller("geometry.dropped"),
    );
    // Different keys: written.
    file.to_json().unwrap();
    file.dropped.insert(
        "controller.render.both".to_owned(),
        controller("geometry.dropped"),
    );
    let error = file.to_json().unwrap_err();
    let EncodeError::NotRepresentable { at, .. } = error else {
        panic!("{error:?}");
    };
    assert_eq!(at.to_string(), "render_controllers/controller.render.both");
}

/// A number beyond `f32`, read as the largest finite float, is written as that float: the
/// file reads back to the same value, without the information.
#[test]
fn a_molang_number_beyond_f32_is_written_as_a_float_that_reads_back_without_an_info() {
    let text = with(r#""light_color_multiplier": 1e39, "color": {"r": -1e999, "g": 1}"#);
    let document = loaded(parse(&text, &rp(1, 21, 100)));
    round_trip(&document, |text| parse(text, &rp(1, 21, 100)));
    let written = document.to_json().unwrap();
    let again = loaded(parse(&written, &rp(1, 21, 100)));
    assert!(
        again
            .diagnostics()
            .iter()
            .all(|f| !(f.code.kind() == Kind::InvalidValue && f.severity == Severity::Info))
    );
}

#[test]
fn a_file_is_placed_after_its_first_controller() {
    let mut file = RenderControllerFile::new();
    assert_eq!(
        file.default_path().as_str(),
        "render_controllers/unnamed.json"
    );
    let controller = controller("geometry.default");
    file.render_controllers
        .insert("controller.render.cow".to_owned(), controller.clone());
    file.render_controllers
        .insert("controller.render.a".to_owned(), controller);
    assert_eq!(
        file.default_path().as_str(),
        "render_controllers/controller.render.cow.json"
    );
}

#[test]
fn a_file_whose_controllers_were_all_dropped_is_placed_after_its_first_dropped_one() {
    let text = r#"{"format_version": "1.8.0", "render_controllers": {
        "controller.render.pig": {"geometry": "geometry.pig"},
        "controller.render.cow": {"geometry": "geometry.cow"}}}"#;
    let document = loaded(parse(text, &rp(1, 21, 100)));
    assert!(document.render_controllers.is_empty());
    assert_eq!(document.dropped.len(), 2);
    assert_eq!(
        document.default_path().as_str(),
        "render_controllers/controller.render.cow.json"
    );
    // A loaded controller names the file before any dropped one.
    let mut file = document.value().clone();
    let pig = file.dropped.shift_remove("controller.render.pig").unwrap();
    file.render_controllers
        .insert("controller.render.pig".to_owned(), pig);
    assert_eq!(
        file.default_path().as_str(),
        "render_controllers/controller.render.pig.json"
    );
}

/// A few thousand generated files ([`crate::generate`]), with a fixed seed: every one that
/// loads either writes text that loads again to an equal value (and writes the same text
/// again), or is refused with `NotRepresentable` and a path.
#[test]
fn every_generated_file_that_loads_is_written_back_or_refused_with_a_path() {
    let mut rng = Rng(0x5EED_0FC0_FFEE);
    let contexts: [LoadContext; 3] = [rp(1, 21, 100), rp(1, 16, 0), unchecked()];
    let (mut loaded, mut with_dropped, mut refused, mut dropped_after_loaded) = (0, 0, 0, 0);
    for n in 0..8000 {
        let text = document(&mut rng);
        let cx = &contexts[n % contexts.len()];
        let Ok(document) = parse(&text, cx) else {
            continue;
        };
        loaded += 1;
        with_dropped += usize::from(!document.dropped.is_empty());
        match document.to_json() {
            Ok(written) => {
                let again = parse(&written, cx).unwrap_or_else(|rejected| {
                    panic!(
                        "document {n} loads and is written as text that does not load:\n{text}\n{written}\n{:?}",
                        lines(&rejected.diagnostics)
                    )
                });
                assert_eq!(
                    again.value(),
                    document.value(),
                    "document {n}:\n{text}\n{written}"
                );
                assert_eq!(again.to_json().unwrap(), written, "document {n}:\n{text}");
                // The written members are the loaded and the dropped controllers together, in
                // the game's order (sorted keys).
                let mut keys: Vec<&str> = document
                    .render_controllers
                    .keys()
                    .chain(document.dropped.keys())
                    .map(String::as_str)
                    .collect();
                keys.sort_unstable();
                assert_eq!(written_keys(&written), keys, "document {n}:\n{written}");
                dropped_after_loaded += usize::from(
                    document.dropped.keys().next_back() > document.render_controllers.keys().next(),
                );
            }
            Err(EncodeError::NotRepresentable { at, .. }) => {
                refused += 1;
                assert!(
                    !at.is_empty(),
                    "document {n} refused without a path:\n{text}"
                );
            }
            Err(other) => panic!("document {n}: {other:?}\n{text}"),
        }
    }
    eprintln!(
        "generated render controller files: {loaded} of 8000 load, {with_dropped} with a dropped controller, {refused} refused"
    );
    // The generator is not vacuous: many files load, and many of those carry a dropped
    // controller.
    assert!(loaded > 800, "{loaded}");
    assert!(with_dropped > 100, "{with_dropped}");
    // The order was seen where it matters: a dropped controller sorted after a loaded one.
    assert!(dropped_after_loaded > 50, "{dropped_after_loaded}");
}
