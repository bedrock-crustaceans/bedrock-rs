//! A `render_controllers` entry: a controller's name, drawn always, or an object of names to
//! conditions, of which the game reads one member.

use bedrock_addon_core::id::RenderControllerId;
use bedrock_addon_core::molang::Molang;
use bedrock_addon_shared_visual::ControllerUse;
use indexmap::IndexMap;

use crate::common::*;

#[test]
fn the_string_form_is_always_drawn() {
    let entry: ControllerUse = parse(r#""controller.render.pig""#);
    assert_eq!(
        entry,
        ControllerUse::Always(RenderControllerId::parse("controller.render.pig"))
    );
    assert_eq!(
        entry.controller(),
        Some(RenderControllerId::parse("controller.render.pig"))
    );
    assert!(entry.condition().is_none());
    assert_eq!(entry.ignored().count(), 0);
}

#[test]
fn the_object_form_draws_its_first_member_on_its_condition() {
    let entry: ControllerUse =
        parse(r#"{"controller.render.a":"q.is_baby","controller.render.b":"1"}"#);
    assert_eq!(
        entry.controller(),
        Some(RenderControllerId::parse("controller.render.a"))
    );
    assert_eq!(expression(entry.condition()), Some("q.is_baby"));
    assert_eq!(entry.ignored().collect::<Vec<_>>(), ["controller.render.b"]);
}

#[test]
fn the_object_form_reads_the_smallest_key_not_the_first_written() {
    let entry: ControllerUse =
        parse(r#"{ "controller.render.b": "1", "controller.render.a": "q.is_baby" }"#);
    assert_eq!(
        entry.controller(),
        Some(RenderControllerId::parse("controller.render.a"))
    );
    assert_eq!(expression(entry.condition()), Some("q.is_baby"));
    assert_eq!(entry.ignored().collect::<Vec<_>>(), ["controller.render.b"]);
}

#[test]
fn an_empty_object_names_no_controller() {
    let entry: ControllerUse = parse("{}");
    assert_eq!(entry, ControllerUse::Conditional(IndexMap::new()));
    assert!(entry.controller().is_none());
    assert!(entry.condition().is_none());
}

#[test]
#[expect(clippy::float_cmp, reason = "the reader gives exact values")]
fn a_number_or_boolean_condition_is_kept_as_written() {
    let entry: ControllerUse = parse(r#"{ "controller.render.x": false }"#);
    assert!(matches!(entry.condition(), Some(Molang::Bool(false))));
    let entry: ControllerUse = parse(r#"{ "controller.render.x": 1 }"#);
    assert!(matches!(entry.condition(), Some(Molang::Const(c)) if *c == 1.0));
}

#[test]
fn only_a_string_or_an_object_is_an_entry() {
    for json in [
        "5",
        "-1",
        "1.5",
        "true",
        "null",
        r#"["controller.render.x"]"#,
    ] {
        assert!(
            read::<ControllerUse>(json).is_none(),
            "{json} is not an entry"
        );
    }
}

#[test]
fn a_list_mixes_both_forms() {
    let list: Vec<ControllerUse> =
        parse(r#"["controller.render.a", { "controller.render.b": "q.is_baby" }]"#);
    let controllers: Vec<_> = list.iter().filter_map(ControllerUse::controller).collect();
    assert_eq!(
        controllers,
        [
            RenderControllerId::parse("controller.render.a"),
            RenderControllerId::parse("controller.render.b")
        ]
    );
}
