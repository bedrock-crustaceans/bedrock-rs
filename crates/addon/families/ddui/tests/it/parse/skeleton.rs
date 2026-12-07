//! The members of a root's and a composition's skeleton (`description`, `attribs`, `layout`)
//! under the strict error mask: every finding is an error and the file is not loaded.

use crate::common::*;

#[test]
fn every_required_member_of_a_root_is_required() {
    let text = r#"{ "format_version": "1.21.130", "minecraft:ui-root": {} }"#;
    assert_eq!(
        refused(text),
        [
            error_at(
                "core/missing_required_field",
                "minecraft:ui-root/description"
            ),
            error_at("core/missing_required_field", "minecraft:ui-root/attribs"),
            error_at("core/missing_required_field", "minecraft:ui-root/layout"),
        ]
    );
    let text = r#"{ "format_version": "1.21.130", "minecraft:ui-root": { "description": {}, "attribs": {}, "layout": {} } }"#;
    assert_eq!(
        refused(text),
        [
            error_at(
                "core/missing_required_field",
                "minecraft:ui-root/description/identifier"
            ),
            error_at(
                "core/missing_required_field",
                "minecraft:ui-root/attribs/root_point"
            ),
            error_at(
                "core/missing_required_field",
                "minecraft:ui-root/layout/markup"
            ),
        ]
    );
}

#[test]
fn every_required_member_of_a_composition_is_required() {
    let text = r#"{ "format_version": "1.21.130", "minecraft:ui-composition": { "description": {}, "layout": {} } }"#;
    let d = rejects(composition(text));
    assert_eq!(
        code_paths(&d),
        [
            error_at(
                "core/missing_required_field",
                "minecraft:ui-composition/description/identifier"
            ),
            error_at(
                "core/missing_required_field",
                "minecraft:ui-composition/layout/markup"
            ),
            error_at(
                "core/missing_required_field",
                "minecraft:ui-composition/attribs"
            ),
        ]
    );
}

#[test]
fn a_root_identifier_without_a_namespace_is_refused() {
    for identifier in ["screen", ":screen", "demo:", ":", ""] {
        let d = rejects(root(&root_json(identifier, TEXT_PANEL)));
        assert_eq!(
            found(&d),
            [
                error("ddui/not_namespaced", ROOT_ID, NAMESPACE_TEXT),
                failed_to_load()
            ],
            "{identifier:?}"
        );
    }
    let text = root_json("screen", TEXT_PANEL);
    let d = rejects(root(&text));
    assert_eq!(spanned(&text, d.iter().next().unwrap()), r#""screen""#);
}

#[test]
fn a_composition_identifier_without_a_namespace_is_refused() {
    let d = rejects(composition(&composition_json("extra", "", DIVIDER)));
    assert_eq!(
        found(&d)[0],
        error("ddui/not_namespaced", COMPOSITION_ID, NAMESPACE_TEXT)
    );
}

/// The shortest names the constraint takes, and a name with a second `:`.
#[test]
fn one_character_each_side_of_the_colon_is_an_identifier() {
    for identifier in ["a:b", "a:b:c", "a::b", "a: "] {
        let document = loads(root(&root_json(identifier, TEXT_PANEL)));
        assert_eq!(document.description.identifier.as_str(), identifier);
    }
}

#[test]
fn an_empty_root_point_is_refused() {
    let text = demo_screen().replace("minecraft:screen", "");
    assert_eq!(
        refused(&text),
        [error_at(
            "core/invalid_value",
            "minecraft:ui-root/attribs/root_point"
        )]
    );
}

/// One character is not empty.
#[test]
fn a_root_point_of_one_character_loads() {
    let document = loads(root(&demo_screen().replace("minecraft:screen", " ")));
    assert_eq!(document.attribs.root_point, " ");
}

#[test]
fn a_root_point_other_than_the_screen_loads() {
    let document = loads(root(&demo_screen().replace("minecraft:screen", "demo:hud")));
    assert_eq!(document.attribs.root_point, "demo:hud");
    assert!(document.diagnostics().is_empty());
}

#[test]
fn an_empty_root_markup_is_refused() {
    assert_eq!(
        refused(&root_json("demo:screen", "")),
        [error_at(
            "core/invalid_value",
            "minecraft:ui-root/layout/markup"
        )]
    );
}

/// A composition's markup holds one control at least; one is enough.
#[test]
fn an_empty_composition_markup_is_refused() {
    let d = rejects(composition(&composition_json("demo:c", "", "")));
    assert_eq!(
        code_paths(&d),
        [error_at(
            "core/invalid_value",
            "minecraft:ui-composition/layout/markup"
        )]
    );
    let one = composition_json("demo:c", "", DIVIDER);
    assert_eq!(loads(composition(&one)).layout.len(), 1);
}

#[test]
fn an_unknown_member_of_the_payload_is_refused() {
    let text = demo_screen().replace(
        r#""attribs": { "root_point""#,
        r#""extra": 1, "attribs": { "root_point""#,
    );
    let d = rejects(root(&text));
    assert_eq!(
        code_paths(&d),
        [error_at(
            "core/unrecognized_field",
            "minecraft:ui-root/extra"
        )]
    );
    assert_eq!(spanned(&text, d.iter().next().unwrap()), "1");
}

/// Unknown members at every level of the skeleton, several at once: each is reported.
#[test]
fn unknown_members_at_every_level_are_each_refused() {
    let text = r#"{ "format_version": "1.21.130", "minecraft:ui-root": {
  "description": { "identifier": "demo:screen", "a": 1 },
  "attribs": { "root_point": "minecraft:screen", "b": {}, "c": [] },
  "layout": { "markup": [ { "component": "Panel", "children": [], "d": null } ], "e": true },
  "f": "x" } }"#;
    assert_eq!(
        refused(text),
        [
            error_at("core/unrecognized_field", "minecraft:ui-root/description/a"),
            error_at("core/unrecognized_field", "minecraft:ui-root/attribs/b"),
            error_at("core/unrecognized_field", "minecraft:ui-root/attribs/c"),
            error_at(
                "core/unrecognized_field",
                "minecraft:ui-root/layout/markup/0/d"
            ),
            error_at("core/unrecognized_field", "minecraft:ui-root/layout/e"),
            error_at("core/unrecognized_field", "minecraft:ui-root/f"),
        ]
    );
}

#[test]
fn an_unknown_member_of_a_composition_s_attribs_is_refused() {
    let text = composition_json("demo:c", r#""other": 1"#, DIVIDER);
    let d = rejects(composition(&text));
    assert_eq!(
        code_paths(&d),
        [error_at(
            "core/unrecognized_field",
            "minecraft:ui-composition/attribs/other"
        )]
    );
}

#[test]
fn a_composition_without_attribs_is_refused() {
    let without = composition_json("demo:c", "", DIVIDER).replace(r#""attribs": {  },"#, "");
    assert!(!without.contains("attribs"), "{without}");
    let d = rejects(composition(&without));
    assert_eq!(
        code_paths(&d),
        [error_at(
            "core/missing_required_field",
            "minecraft:ui-composition/attribs"
        )]
    );
}

#[test]
fn a_composition_with_empty_attribs_loads_without_an_extension_point() {
    let document = loads(composition(&composition_json("demo:c", "", DIVIDER)));
    assert_eq!(document.attribs.extension_point, None);
    assert_eq!(document.description.identifier.as_str(), "demo:c");
}

#[test]
fn an_empty_extension_point_is_refused() {
    let text = composition_json("minecraft:c", r#""extension_point": """#, DIVIDER);
    let d = rejects(composition_in(&text, &cx(E20, true)));
    assert_eq!(code_paths(&d), [error_at("core/invalid_value", POINT_AT)]);
}

/// One character is a name (whether a root declares it is the stack's to say).
#[test]
fn an_extension_point_of_one_character_loads() {
    let text = composition_json("minecraft:c", r#""extension_point": " ""#, DIVIDER);
    let document = loads(composition_in(&text, &cx(E20, true)));
    assert_eq!(document.attribs.extension_point.as_deref(), Some(" "));
}

/// A wrong JSON type for a bound member, at every member of the skeleton.
#[test]
fn a_wrong_type_for_a_bound_member_is_refused() {
    let cases = [
        (
            r#""description": { "identifier": "demo:screen" }"#,
            r#""description": []"#,
            "description",
        ),
        (
            r#""identifier": "demo:screen""#,
            r#""identifier": 5"#,
            "description/identifier",
        ),
        (
            r#""attribs": { "root_point": "minecraft:screen" }"#,
            r#""attribs": "x""#,
            "attribs",
        ),
        (
            r#""root_point": "minecraft:screen""#,
            r#""root_point": null"#,
            "attribs/root_point",
        ),
        (
            r#""root_point": "minecraft:screen""#,
            r#""root_point": ["minecraft:screen"]"#,
            "attribs/root_point",
        ),
    ];
    for (from, to, path) in cases {
        let text = demo_screen().replace(from, to);
        assert_ne!(text, demo_screen());
        assert_eq!(
            refused(&text),
            [error_at("core/invalid_type", &format!("{ROOT_KEY}/{path}"))],
            "{to}"
        );
    }
    let text = r#"{ "format_version": "1.21.130", "minecraft:ui-root": { "description": { "identifier": "demo:screen" }, "attribs": { "root_point": "minecraft:screen" }, "layout": { "markup": {} } } }"#;
    assert_eq!(
        refused(text),
        [error_at(
            "core/invalid_type",
            "minecraft:ui-root/layout/markup"
        )]
    );
    let text = text.replace(r#"{ "markup": {} }"#, "null");
    assert_eq!(
        refused(&text),
        [error_at("core/invalid_type", "minecraft:ui-root/layout")]
    );
    let text = r#"{ "format_version": "1.21.130", "minecraft:ui-root": [] }"#;
    assert_eq!(
        refused(text),
        [error_at("core/invalid_type", "minecraft:ui-root")]
    );
}

/// A written `extension_point` is a string: `null` is not "absent" (the text would otherwise
/// be rewritten on the way back).
#[test]
fn a_null_extension_point_is_a_wrong_type() {
    let text = composition_json("demo:c", r#""extension_point": null"#, DIVIDER);
    let d = rejects(composition(&text));
    assert_eq!(code_paths(&d), [error_at("core/invalid_type", POINT_AT)]);
}

/// Mojang's table of invalid layouts (`DocumentLayoutCerealUnitTests`), each as the suffix of a
/// root and of a composition: the code and the path below the payload each is refused with.
#[test]
fn invalid_layouts_are_refused_for_roots_and_compositions() {
    let panel = r#"{ "component": "Panel", "children": [] }"#;
    let cases: [(String, &str, &str); 6] = [
        (String::new(), "core/missing_required_field", "layout"),
        (
            r#", "layout": []"#.to_owned(),
            "core/invalid_value",
            "layout",
        ),
        (
            r#", "layout": null"#.to_owned(),
            "core/invalid_type",
            "layout",
        ),
        (
            format!(r#", "layout": {{ "markup": [ {panel} ] }}"#),
            "core/invalid_type",
            "layout",
        ),
        (
            format!(r#", "layout": {panel}"#),
            "core/invalid_type",
            "layout",
        ),
        (
            r#", "layout": [42]"#.to_owned(),
            "core/invalid_type",
            "layout/0",
        ),
    ];
    for (suffix, code, below) in cases {
        let root = format!(
            r#"{{ "format_version": "1.21.130", "minecraft:ui-root": {{ "description": {{ "identifier": "demo:layout" }}, "attribs": {{ "root_point": "minecraft:screen" }}{suffix} }} }}"#
        );
        assert_eq!(
            refused_on(&root, E70),
            [error_at(code, &format!("{ROOT_KEY}/{below}"))],
            "root{suffix}"
        );
        let composition_text = format!(
            r#"{{ "format_version": "1.21.130", "minecraft:ui-composition": {{ "description": {{ "identifier": "demo:layout" }}, "attribs": {{}}{suffix} }} }}"#
        );
        let d = rejects(composition_in(&composition_text, &cx(E70, false)));
        assert_eq!(
            code_paths(&d),
            [error_at(code, &format!("{COMPOSITION_KEY}/{below}"))],
            "composition{suffix}"
        );
    }
}

/// Mojang's `RootWithLayoutArray_LoadAndSave_PreservesPanels`: the `McForm` panel stands at the
/// top of a root's layout.
#[test]
fn an_mc_form_panel_reads_at_the_top_of_a_root_s_layout() {
    let text = root_json70(
        "minecraft:layout",
        r#"{ "component": "minecraft:form.panel", "children": [ { "component": "minecraft:form.text", "text": "Title" } ] }"#,
    );
    let document = loads(root_in(&text, &cx(E70, true)));
    assert!(document.diagnostics().is_empty());
}

/// Mojang's two mixed rows: the old form controls and the `McForm` ones do not stand below each
/// other, either way.
#[test]
fn the_form_controls_and_the_mc_form_controls_are_not_mixed() {
    for layout in [
        r#"{ "component": "minecraft:form.panel", "children": [ { "component": "minecraft:form_text", "attribs": { "type": "header", "text": "Title" } } ] }"#,
        r#"{ "component": "minecraft:form_panel", "children": [ { "component": "minecraft:form.text", "text": "Title" } ] }"#,
    ] {
        assert_eq!(
            refused_on(&root_json70("demo:layout", layout), E70),
            [error_at(
                "core/invalid_value",
                &format!("{ROOT_KEY}/layout/0/children/0/component")
            )],
            "{layout}"
        );
    }
}

/// `minecraft:form.panel` stands only at the top of a root's layout: not in a composition, not
/// below a `minecraft:context`.
#[test]
fn an_mc_form_panel_stands_nowhere_but_the_top_of_a_root_s_layout() {
    let panel = r#"{ "component": "minecraft:form.panel", "children": [] }"#;
    let below_context =
        format!(r#"{{ "component": "minecraft:context", "children": [ {panel} ] }}"#);
    assert_eq!(
        refused_on(&root_json70("demo:layout", &below_context), E70),
        [error_at(
            "core/invalid_value",
            &format!("{ROOT_KEY}/layout/0/children/0/component")
        )]
    );
    let d = rejects(composition70(&composition_json70("demo:c", "", panel)));
    assert_eq!(
        code_paths(&d),
        [error_at(
            "core/invalid_value",
            &format!("{COMPOSITION_KEY}/layout/0/component")
        )]
    );
}
