//! A document read on each engine's control catalogue: the types a later catalogue adds are
//! refused by an earlier engine with the engine that has them as a hint, a type a later
//! catalogue drops is refused with the last engine that had it.

use bedrock_addon_core::diagnostic::{CodeDef, Diagnostics, Severity, codes};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_ddui::Component;

use crate::common::*;

const C12: &str = r#"{ "component": "Panel", "children": [
    { "component": "ScrollableGridLayout", "attribs": { "data": 1 }, "children": [ { "component": "Container.Slot" } ] },
    { "component": "Visibility", "children": [ { "component": "Form.Image", "attribs": { "src": "x" } } ] } ] }"#;

/// The engines each finding's hint names, of the hint `code`.
fn hinted(d: &Diagnostics, code: &CodeDef<1>) -> Vec<String> {
    d.iter()
        .filter_map(|f| f.code.args_of(code))
        .map(|args| args[0].clone())
        .collect()
}

#[test]
fn the_1_26_45_catalogue_reads_the_types_it_adds() {
    let text = root_json("demo:screen", C12);
    let document = loads(root_in(&text, &cx(E45, false)));
    let panel = &document.layout.markup[0];
    assert_eq!(
        panel.children()[0].component,
        Component::ScrollableGridLayout
    );
    assert_eq!(
        panel.children()[0].children()[0].component,
        Component::ContainerSlot
    );
    assert_eq!(
        panel.children()[1].children()[0].component,
        Component::FormImage
    );
}

/// The engine the crate tracks is past 1.26.45.
#[test]
fn the_tracked_engine_reads_the_1_26_45_types() {
    loads(root_in(
        &root_json("demo:screen", C12),
        &LoadContext::detached(),
    ));
}

#[test]
fn container_item_is_refused_from_1_26_45_naming_the_last_engine_that_had_it() {
    for markup in [
        r#"{ "component": "Panel", "children": [ { "component": "Context.List", "children": [ { "component": "Container.Item" } ] } ] }"#,
        r#"{ "component": "Panel", "children": [ { "component": "Container.FixedGridLayout", "children": [ { "component": "Container.Item" } ] } ] }"#,
    ] {
        let text = root_json("demo:screen", markup);
        let at = format!("{}/children/0/component", child(0));
        // The type is refused, with the last engine known to have it as a hint.
        assert_eq!(
            refused_on(&text, E45),
            [
                error_at("core/invalid_value", &at),
                (Severity::Info, "core/field_until_engine", at.clone())
            ]
        );
        assert_eq!(
            hinted(
                &rejects(root_in(&text, &cx(E45, false))),
                &codes::FIELD_UNTIL_ENGINE
            ),
            [E20.to_string()],
            "the 1.26.20 catalogue is the last with the type"
        );
        loads(root(&text));
    }
}

/// A name no catalogue has is refused without a hint, by either engine.
#[test]
fn a_type_of_no_catalogue_is_refused_without_a_hint() {
    let text = panel(r#"{ "component": "Container.Gone" }"#);
    for engine in [E20, E45] {
        assert_eq!(
            refused_on(&text, engine),
            [error_at(
                "core/invalid_value",
                &format!("{}/component", child(0))
            )],
            "{engine:?}"
        );
    }
}

/// The same file on a 1.26.20 client: each later type is refused, with the engine that has it
/// as a hint.
#[test]
fn the_1_26_20_catalogue_refuses_the_later_types_and_names_their_engine() {
    let text = root_json("demo:screen", C12);
    let d = rejects(root(&text));
    let hint = |path: &str| (Severity::Info, "core/field_since_engine", path.to_owned());
    assert_eq!(
        code_paths(&d),
        [
            error_at("core/invalid_value", &format!("{}/component", child(0))),
            hint(&format!("{}/component", child(0))),
            error_at(
                "core/invalid_value",
                &format!("{}/children/0/component", child(1))
            ),
            hint(&format!("{}/children/0/component", child(1))),
        ]
    );
    assert_eq!(
        hinted(&d, &codes::FIELD_SINCE_ENGINE),
        [E45.to_string(), E45.to_string()]
    );
}

/// The engine just below 1.26.45 still reads with the 1.26.20 catalogue.
#[test]
fn the_engine_below_1_26_45_reads_with_the_1_26_20_catalogue() {
    let text = root_json("demo:screen", C12);
    assert_eq!(refused_on(&text, FormatVersion::new(1, 26, 44)).len(), 4);
}

#[test]
fn the_types_1_26_45_adds_bind_what_the_retail_client_binds() {
    let cases = [
        (
            r#"{ "component": "Form.Image", "children": [] }"#,
            "core/unrecognized_field",
            "children",
        ),
        (
            r#"{ "component": "Container.TextField", "children": [] }"#,
            "core/unrecognized_field",
            "children",
        ),
        (
            r#"{ "component": "ScrollableGridLayout", "attribs": {} }"#,
            "core/missing_required_field",
            "children",
        ),
    ];
    for (control, code, member) in cases {
        assert_eq!(
            refused_on(&panel(control), E45),
            [error_at(code, &format!("{}/{member}", child(0)))],
            "{control}"
        );
    }
    // `Container.Slot` is a leaf too.
    let slot = panel(
        r#"{ "component": "Context.List", "children": [ { "component": "Container.Slot", "children": [] } ] }"#,
    );
    assert_eq!(
        refused_on(&slot, E45),
        [error_at(
            "core/unrecognized_field",
            &format!("{}/children/0/children", child(0))
        )]
    );
}

/// The `attribs` of the four types 1.26.45 adds are optional.
#[test]
fn the_attribs_of_the_types_1_26_45_adds_are_optional() {
    let text = panel(
        r#"{ "component": "Form.Image" }, { "component": "Container.TextField" },
           { "component": "ScrollableGridLayout", "children": [ { "component": "Container.Slot" } ] }"#,
    );
    loads(root_in(&text, &cx(E45, false)));
}

#[test]
fn a_scrollable_grid_takes_list_content() {
    let text = panel(
        r#"{ "component": "ScrollableGridLayout", "children": [
              { "component": "Container.Slot" }, { "component": "Form.Button" },
              { "component": "Panel.Text", "attribs": {} },
              { "component": "Context.List", "children": [] },
              { "component": "ScrollableGridLayout", "children": [] } ] }"#,
    );
    let document = loads(root_in(&text, &cx(E45, false)));
    assert_eq!(document.layout.markup[0].children()[0].children().len(), 5);
}

/// On 1.26.45 neither an `ExtensionPoint` nor a `Panel.CloseButton` is list content.
#[test]
fn a_scrollable_grid_refuses_what_is_no_list_content_on_1_26_45() {
    for outside in [
        r#"{ "component": "ExtensionPoint", "attribs": { "name": "x" } }"#,
        r#"{ "component": "Panel.CloseButton" }"#,
    ] {
        let text = panel(&format!(
            r#"{{ "component": "ScrollableGridLayout", "children": [ {outside} ] }}"#
        ));
        assert_eq!(
            refused_on(&text, E45),
            [error_at(
                "core/invalid_value",
                &format!("{}/children/0/component", child(0))
            )],
            "{outside}"
        );
    }
}

/// A 1.26.45 engine refuses an `ExtensionPoint` below `Context.List` or
/// `ScrollableGridLayout`, which 1.26.60 reads and declares.
#[test]
fn a_point_below_a_context_list_is_refused_on_1_26_45() {
    let text = panel(&format!(
        r#"{{ "component": "Context.List", "children": [ {} ] }},
           {{ "component": "ScrollableGridLayout", "children": [ {} ] }}"#,
        point("demo:listed"),
        point("demo:grid")
    ));
    let d = rejects(root_in(&text, &cx(E45, false)));
    let refused: Vec<_> = found(&d)
        .into_iter()
        .filter(|f| f.0 == Severity::Error && f.1 == "core/invalid_value")
        .map(|f| f.2)
        .collect();
    assert_eq!(
        refused,
        [
            "minecraft:ui-root/layout/markup/0/children/0/children/0/component",
            "minecraft:ui-root/layout/markup/0/children/1/children/0/component"
        ]
    );
}

/// The 1.26.45 copies of the vanilla roots on a 1.26.20 engine: only `message_box` loads,
/// and every error of the others is a type the 1.26.20 catalogue lacks.
// Source: GDK Retail-1.26.4501 `data/resource_packs/vanilla_1.21.130/ddui/root/`.
#[test]
fn the_1_26_45_vanilla_roots_are_refused_on_1_26_20_only_for_the_types_it_lacks() {
    let files = fixture_files("vanilla_1_26_45/root");
    assert_eq!(files.len(), 8);
    let mut loaded = Vec::new();
    for (name, text) in &files {
        match root_in(text, &cx(E20, true)) {
            Ok(_) => loaded.push(name.as_str()),
            Err(rejected) => {
                let errors: Vec<_> = rejected
                    .diagnostics
                    .iter()
                    .filter(|f| f.severity == Severity::Error)
                    .filter(|f| f.code.id() != "ddui/failed_to_load")
                    .collect();
                assert!(!errors.is_empty(), "{name}");
                for error in errors {
                    assert_eq!(error.code.id(), "core/invalid_value", "{name}");
                    let written = spanned(text, error);
                    assert!(
                        [
                            r#""Container.Slot""#,
                            r#""ScrollableGridLayout""#,
                            r#""Form.Image""#
                        ]
                        .contains(&written),
                        "{name}: {written}"
                    );
                }
            }
        }
    }
    assert_eq!(loaded, ["message_box.json"]);
}

/// `custom_form` of 1.26.45 on a 1.26.20 engine: the first refusal is its `Form.Image`.
#[test]
fn the_1_26_45_custom_form_is_first_refused_at_its_form_image_on_1_26_20() {
    let files = fixture_files("vanilla_1_26_45/root");
    let custom_form = fixture_text(&files, "custom_form.json");
    let d = rejects(root_in(custom_form, &cx(E20, true)));
    assert_eq!(
        spanned(custom_form, d.iter().next().unwrap()),
        r#""Form.Image""#
    );
}

/// The two script-UI roots of 1.26.60 (`custom_form` has all five types of 1.26.60,
/// `message_box` all but `Form.CloseButton`) on a 1.26.45 engine: each later type is an
/// `InvalidValue` with a `FieldSinceEngine` hint naming 1.26.60.
// Source: 1.26.60 `resource_packs/script_ui/ddui/root/`.
#[test]
fn the_1_26_60_script_ui_roots_are_refused_on_1_26_45_at_their_first_later_type() {
    for (name, text) in &fixture_files("script_ui_1_26_60/root") {
        let d = rejects(root_in(text, &cx(E45, true)));
        let first = d.iter().next().unwrap();
        assert_eq!(first.severity, Severity::Error);
        assert_eq!(first.code.id(), "core/invalid_value", "{name}");
        assert_eq!(spanned(text, first), r#""Form.Panel""#, "{name}");
        let at = first.location.json_path.to_string();
        assert_eq!(
            code_paths(&d)[1],
            (Severity::Info, "core/field_since_engine", at),
            "{name}"
        );
        assert_eq!(
            hinted(&d, &codes::FIELD_SINCE_ENGINE)[0],
            E60.to_string(),
            "{name}"
        );
    }
}

/// Which of the five types of 1.26.60 each script-UI root uses.
#[test]
fn the_1_26_60_script_ui_roots_use_the_types_1_26_60_adds() {
    let files = fixture_files("script_ui_1_26_60/root");
    let names: Vec<&str> = files.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["custom_form.json", "message_box.json"]);
    let later = [
        "Form.HorizontalStack",
        "Form.Panel",
        "Form.Text",
        "Form.Spacing",
        "Form.CloseButton",
    ];
    for (name, text) in &files {
        let used: Vec<&str> = later
            .into_iter()
            .filter(|component| text.contains(&format!(r#""component":"{component}""#)))
            .collect();
        let expected: &[&str] = if name == "custom_form.json" {
            &later
        } else {
            &[
                "Form.HorizontalStack",
                "Form.Panel",
                "Form.Text",
                "Form.Spacing",
            ]
        };
        assert_eq!(used, expected, "{name}");
    }
}

/// The two script-UI roots of 1.26.60 load on their own engine with no finding.
#[test]
fn the_1_26_60_script_ui_roots_load_on_1_26_60_without_a_finding() {
    for (name, text) in &fixture_files("script_ui_1_26_60/root") {
        let document = loads(root_in(text, &cx(E60, true)));
        assert!(document.diagnostics().is_empty(), "{name}");
    }
}

/// The eight roots of the 1.26.20 base game load on a 1.26.20 engine with no finding; none
/// declares an extension point and each stands at the screen.
// Source: GDK Dev-1.26.2004 `data/resource_packs/vanilla_1.21.130/ddui/root/`.
#[test]
fn the_1_26_20_vanilla_roots_load_on_1_26_20_without_a_finding() {
    let files = fixture_files("vanilla_1_26_20/root");
    let names: Vec<&str> = files.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            "barrel_screen.json",
            "chest_screen.json",
            "copper_chest_screen.json",
            "custom_form.json",
            "default_chest_screen.json",
            "ender_chest_screen.json",
            "message_box.json",
            "shulker_box_screen.json"
        ]
    );
    for (name, text) in &files {
        let document = loads(root_in(text, &cx(E20, true)));
        assert!(document.diagnostics().is_empty(), "{name}");
        assert!(document.extension_points().is_empty(), "{name}");
        assert_eq!(document.attribs.root_point, "minecraft:screen", "{name}");
    }
}
