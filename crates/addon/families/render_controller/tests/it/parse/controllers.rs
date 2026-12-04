//! The controllers a file keeps, the ones the game drops, and two keys of one name.

use std::fmt::Write as _;

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::test_cost::{assert_linear_timed_at, timed};

use crate::common::{OK, count, expect_at, file, loaded, parse, rp, unchecked};

#[test]
fn a_controller_without_textures_is_dropped_and_its_sibling_kept() {
    let text = file(&format!(
        r#""controller.render.test": {{"geometry": "Geometry.default"}}, {OK}"#
    ));
    let document = loaded(parse(&text, &rp(1, 21, 100)));
    expect_at(
        document.diagnostics(),
        "render_controller/must_contain_textures",
        Severity::Error,
        "Render controller must contain textures.",
        "render_controllers/controller.render.test/textures",
    );
    assert_eq!(
        document.render_controllers.keys().collect::<Vec<_>>(),
        ["controller.render.ok"]
    );
}

#[test]
fn of_two_keys_differing_in_case_the_later_controller_stands() {
    let text = file(
        r#""controller.render.a": {"geometry": "geometry.first", "textures": ["texture.default"]},
           "controller.render.A": {"geometry": "geometry.second", "textures": ["texture.default"]}"#,
    );
    let document = loaded(parse(&text, &rp(1, 21, 100)));
    assert_eq!(document.render_controllers.len(), 1);
    assert_eq!(
        document.render_controllers["controller.render.a"]
            .geometry
            .as_str(),
        "geometry.second"
    );
}

/// A controller the game drops is kept apart in the file, under its key, and is no controller
/// of the file.
#[test]
fn a_dropped_controller_is_kept_apart_from_the_loaded_ones() {
    let text = file(
        r#""controller.render.b": {"geometry": "geometry.b", "color": {"r": 1}},
           "controller.render.a": {"geometry": "geometry.a", "materials": [{"*": "material.default"}]}"#,
    );
    let document = loaded(parse(&text, &rp(1, 21, 100)));
    assert!(document.render_controllers.is_empty());
    assert_eq!(
        document.dropped.keys().collect::<Vec<_>>(),
        ["controller.render.a", "controller.render.b"]
    );
    assert_eq!(
        document.dropped["controller.render.a"].geometry.as_str(),
        "geometry.a"
    );
    assert!(document.get("controller.render.a").is_none());
}

/// One large file costs time linear in its size: loaded at 5 000 and at 20 000 controllers
/// without textures, the texts built before the clock starts and what was loaded checked after
/// it stops.
#[test]
fn many_controllers_without_textures_are_dropped_in_linear_time() {
    assert_linear_timed_at("controllers without textures", 5_000, |entries| {
        let mut controllers = String::new();
        for n in 0..entries {
            write!(
                controllers,
                r#""controller.render.c{n}": {{"geometry": "geometry.default"}},"#
            )
            .unwrap();
        }
        controllers.push_str(OK);
        let text = file(&controllers);
        let cx = unchecked();
        let (document, took) = timed(|| loaded(parse(&text, &cx)));
        assert_eq!(document.render_controllers.len(), 1);
        assert_eq!(
            count(
                document.diagnostics(),
                "render_controller/must_contain_textures",
                Severity::Error
            ),
            entries
        );
        // In the file's (sorted) order, as before.
        let first = document
            .diagnostics()
            .iter()
            .find(|f| f.severity == Severity::Error)
            .unwrap();
        assert_eq!(
            first.location.json_path.to_string(),
            "render_controllers/controller.render.c0/textures"
        );
        took
    });
}
