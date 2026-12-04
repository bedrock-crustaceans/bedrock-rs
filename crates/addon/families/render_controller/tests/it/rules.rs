//! The findings of a render controller file beyond the schema's: references to arrays a
//! controller does not declare, names the game cannot resolve, a number where `materials` wants
//! text, the order errors are told in, and the file and pack every finding carries.

use std::fmt::Write as _;

use bedrock_addon_core::diagnostic::{Diagnostic, Kind, Severity};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::test_cost::{assert_linear_timed_at, timed};
use bedrock_addon_family_render_controller::RenderControllerFile;
use bedrock_addon_test_support::{assert_located, read_alone};

use crate::common::{
    OK, UNFOLDED, count, esc, expect_at, file, find, lines, loaded, parse, rejected, rp, unchecked,
};

#[test]
fn a_reference_to_an_undeclared_array_is_an_info_at_the_member() {
    let text = file(
        r#""controller.render.test": {"geometry": "Geometry.default", "textures": ["Array.skins[0]"]}"#,
    );
    let document = loaded(parse(&text, &rp(1, 21, 100)));
    let warning = find(
        document.diagnostics(),
        "core/unresolved_reference",
        Severity::Info,
    )
    .unwrap();
    assert_eq!(
        warning.location.json_path.to_string(),
        "render_controllers/controller.render.test/textures"
    );
    assert!(
        warning.to_string().contains("array 'array.skins'"),
        "{warning}"
    );
    assert_eq!(
        count(
            document.diagnostics(),
            "core/unresolved_reference",
            Severity::Info
        ),
        1
    );
    assert_eq!(document.render_controllers.len(), 1);
}

/// An array declared in another kind does not count; one declared in the member's own does.
#[test]
fn an_array_declared_for_another_kind_does_not_resolve_a_reference() {
    let wrong_kind = file(
        r#""controller.render.test": {"arrays": {"geometries": {"Array.skins": ["Geometry.a"]}},
            "geometry": "Array.skins[0]", "textures": ["Array.skins[0]"],
            "materials": [{"*": "Array.mats[0]"}]}"#,
    );
    let document = loaded(parse(&wrong_kind, &rp(1, 21, 100)));
    let at: Vec<String> = document
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() == "core/unresolved_reference")
        .map(|f| f.location.json_path.to_string())
        .collect();
    assert_eq!(
        at,
        [
            "render_controllers/controller.render.test/textures",
            "render_controllers/controller.render.test/materials"
        ]
    );
}

/// An array reference is compared with the declared names ignoring case, as the game's Molang
/// reads identifiers: after an apostrophe both sides can keep capitals of their own.
#[test]
fn an_array_reference_matches_its_declaration_ignoring_case() {
    let text = "{\"format_version\": \"1.8.0\", \"render_controllers\": {\n// it's\n\"controller.render.a\": {\n\"arrays\": {\"textures\": {\"array.Skins\": [\"texture.a\"]}},\n\"geometry\": \"geometry.default\",\n\"textures\": [\"Array.SKINS[0]\", \"array.Other[0]\"]}}}";
    let document = loaded(parse(text, &rp(1, 21, 100)));
    let unresolved: Vec<String> = document
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() == "core/unresolved_reference")
        .map(ToString::to_string)
        .collect();
    assert_eq!(unresolved.len(), 1, "{unresolved:?}");
    assert!(
        unresolved[0].contains("array 'array.other'"),
        "{unresolved:?}"
    );
}

/// The array check is ours, on a controller that loaded: a controller the game drops raises no
/// array finding, whatever its expressions index.
#[test]
fn a_dropped_controller_raises_no_array_finding() {
    let text = file(&format!(
        r#""controller.render.test": {{"geometry": "array.missing[0]", "materials": [{{"*": "array.none[0]"}}]}}, {OK}"#
    ));
    let document = loaded(parse(&text, &rp(1, 21, 100)));
    assert_eq!(
        document
            .diagnostics()
            .iter()
            .filter(|f| f.code.kind() == Kind::UnresolvedReference && f.severity == Severity::Info)
            .count(),
        0,
        "{:?}",
        lines(document.diagnostics())
    );
    assert_eq!(
        document
            .diagnostics()
            .iter()
            .filter(|f| f.code.kind() == Kind::MissingRequired && f.severity == Severity::Error)
            .count(),
        1,
        "{:?}",
        lines(document.diagnostics())
    );
    assert_eq!(
        count(
            document.diagnostics(),
            "render_controller/must_contain_textures",
            Severity::Error
        ),
        1
    );
}

/// A controller key or an array name that kept capitals after an apostrophe is registered by
/// the game under a name no lower-cased reference reaches; we say so every time, without an
/// error beside it.
#[test]
fn a_name_that_kept_capitals_after_an_apostrophe_is_reported_as_unresolvable() {
    let document = loaded(parse(UNFOLDED, &rp(1, 21, 100)));
    let warnings: Vec<(String, String)> = document
        .diagnostics()
        .iter()
        .filter(|f| {
            f.code.id() == "core/case_folding_disabled_at_line_unresolvable"
                && f.severity == Severity::Info
        })
        .map(|f| (f.location.json_path.to_string(), f.code.to_string()))
        .collect();
    let text = "an apostrophe at line 2 disabled case folding; the game resolves no reference to this name";
    assert_eq!(
        warnings,
        [
            (
                "render_controllers/controller.render.Foo".to_owned(),
                text.to_owned()
            ),
            (
                "render_controllers/controller.render.Foo/arrays/textures/array.Skins".to_owned(),
                text.to_owned()
            ),
        ]
    );
}

/// A capital from an escape has no apostrophe to name.
#[test]
fn a_name_that_kept_a_capital_from_an_escape_is_reported_as_unresolvable() {
    let escaped = file(&esc(
        r#""controller.render.Foo": {"geometry": "geometry.default", "textures": ["texture.default"]}"#,
    ));
    let document = loaded(parse(&escaped, &rp(1, 21, 100)));
    let warning = find(
        document.diagnostics(),
        "core/case_folding_disabled_unresolvable",
        Severity::Info,
    )
    .unwrap();
    assert_eq!(
        warning.code.to_string(),
        "a capital letter the game's case folding does not reach; the game resolves no reference to this name"
    );
}

/// A bone pattern or an expression with capitals is no name others refer to: no warning of
/// either kind, from an apostrophe or from an escape.
#[test]
fn a_bone_pattern_with_capitals_is_not_reported_as_unresolvable() {
    let pattern = file(&esc(
        r#""controller.render.a": {"geometry": "Geometry.default", "textures": ["texture.default"], "materials": [{"Head": "material.default"}]}"#,
    ));
    let document = loaded(parse(&pattern, &rp(1, 21, 100)));
    for code in [
        "core/case_folding_disabled_at_line_unresolvable",
        "core/case_folding_disabled_unresolvable",
    ] {
        assert!(
            find(document.diagnostics(), code, Severity::Info).is_none(),
            "{code}: {:?}",
            lines(document.diagnostics())
        );
    }
}

/// The schema takes a number as a `materials` value and the controller parser reads it as the
/// empty text, which the file is written with as `0`: told at the member, as the file spells
/// its key.
#[test]
fn a_materials_number_is_told_at_the_member_as_the_file_spells_it() {
    let text = file(
        r#""controller.render.test": {"geometry": "Geometry.default", "materials": [{"*": "Material.default"}, {"bodyLayer_*": 7}], "textures": ["Texture.default"]}"#,
    );
    // Without the Molang check the controller loads (with it, the empty text fails it).
    let parsed = parse(&text, &LoadContext::detached());
    let document = parsed.expect("the file loads");
    let told: Vec<(String, Severity, String)> = document
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() == "core/invalid_type")
        .map(|f| {
            (
                f.code.id().to_owned(),
                f.severity,
                f.location.json_path.to_string(),
            )
        })
        .collect();
    assert_eq!(
        told,
        [(
            "core/invalid_type".to_owned(),
            Severity::Info,
            "render_controllers/controller.render.test/materials/1/bodyLayer_*".to_owned()
        )]
    );
}

/// The members of an object are validated in sorted key order and validation goes on after a
/// failing member, so one file tells several errors, in key order whatever order the file wrote
/// them in.
#[test]
fn schema_errors_are_told_in_sorted_key_order() {
    // Written: an unknown member `zzz`, a `rebuild_animation_matrices` of the wrong type, an
    // unknown member `aaa`; and the failing controller behind a valid one of a later name.
    let text = file(
        r#""controller.render.zebra": {"geometry": "Geometry.default", "textures": ["Texture.default"]},
           "controller.render.ant": {"zzz": 1, "geometry": "Geometry.default", "rebuild_animation_matrices": 3, "textures": ["Texture.default"], "aaa": 1}"#,
    );
    let d = rejected(parse(&text, &rp(1, 21, 100)));
    let errors: Vec<(&str, String)> = d
        .iter()
        .filter(|f| f.severity >= Severity::Error && f.code.id() != "core/document_rejected")
        .map(|f| (f.code.id(), f.location.json_path.to_string()))
        .collect();
    assert_eq!(
        errors,
        [
            (
                "core/child_not_valid",
                "render_controllers/controller.render.ant/aaa".to_owned()
            ),
            (
                "core/unknown_child_option",
                "render_controllers/controller.render.ant/rebuild_animation_matrices".to_owned()
            ),
            (
                "core/child_not_valid",
                "render_controllers/controller.render.ant/zzz".to_owned()
            ),
        ],
        "{:?}",
        lines(&d)
    );
    expect_at(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'aaa' not valid here.",
        "render_controllers/controller.render.ant/aaa",
    );
}

const PATH: &str = "render_controllers/x.json";

/// Whether `text` loaded, and its findings.
fn read(text: &str) -> (bool, Vec<Diagnostic>) {
    read_alone::<RenderControllerFile>(PATH, text)
}

#[test]
fn the_findings_of_an_unknown_member_carry_the_file_and_pack() {
    // Loaded or refused, as the family grades an unknown member.
    let (_, findings) = read(
        r#"{"format_version": "1.8.0", "render_controllers": {"controller.render.a": {"geometry": "Geometry.default", "textures": ["Texture.default"], "extra": 1}}}"#,
    );
    assert_located(&findings, PATH);
}

#[test]
fn the_findings_of_a_refused_file_carry_the_file_and_pack() {
    let (loaded, findings) = read("{");
    assert!(!loaded);
    assert_located(&findings, PATH);
}

/// The reference check costs time linear in the size of the file: one controller with 5 000
/// and with 20 000 arrays and as many references, every other one to an undeclared array.
#[test]
fn many_array_references_are_checked_in_linear_time() {
    assert_linear_timed_at("references over as many arrays", 5_000, |entries| {
        let mut arrays = String::new();
        let mut textures = String::new();
        for n in 0..entries {
            write!(arrays, r#""Array.a{n}": ["texture.t"],"#).unwrap();
            // Every other reference names an array that is not declared.
            write!(textures, r#""array.a{}[0]","#, n * 2).unwrap();
        }
        arrays.pop();
        textures.pop();
        let text = file(&format!(
            r#""controller.render.big": {{"geometry": "geometry.default", "arrays": {{"textures": {{{arrays}}}}}, "textures": [{textures}]}}"#
        ));
        let cx = unchecked();
        let (document, took) = timed(|| loaded(parse(&text, &cx)));
        assert_eq!(
            count(
                document.diagnostics(),
                "core/unresolved_reference",
                Severity::Info
            ),
            entries / 2
        );
        took
    });
}
