//! The Molang members of the description but `item`: which are Molang, at which version,
//! where they compile and what a rejected one does. Resource pack at `min_engine_version`
//! 1.21.0 unless a test says otherwise.

use bedrock_addon_core::diagnostic::{Disposition, Kind, Severity};
use bedrock_addon_core::molang::{Molang, RawVersion, pack_molang_version};
use bedrock_addon_core::version::{FormatVersion, MinEngineVersion};
use bedrock_addon_shared_visual::HeldItemScale;

use crate::common::*;
use bedrock_addon_test_support::none_of_kind;

/// The Molang version of a pack at `min_engine_version` `a.b.c`.
fn pack_version(a: u16, b: u16, c: u16) -> RawVersion {
    pack_molang_version(Some(&MinEngineVersion::new(a, b, c)))
}

const INVALID: &str = "core/invalid_molang";

#[test]
fn number_and_boolean_conditions_are_constants() {
    let members = r#""animations": {"walk": "animation.walk", "idle": "animation.idle"}, "scripts": {"animate": [{"walk": 1}, {"idle": true}]}, "render_controllers": [{"controller.render.x": false}]"#;
    let document = loaded(attachable(&ghost("1.10.0", members), &cx()));
    silent(document.diagnostics());
    let scripts = document.description.slots.scripts.as_ref().unwrap();
    let animate = scripts.animate.as_ref().unwrap();
    assert_eq!(animate[0].condition(), Some(&Molang::Const(1.0)));
    assert_eq!(animate[1].condition(), Some(&Molang::Bool(true)));
    let controllers = document
        .description
        .slots
        .render_controllers
        .as_ref()
        .unwrap();
    assert_eq!(controllers[0].condition(), Some(&Molang::Bool(false)));
}

#[test]
fn a_number_named_script_is_a_constant_without_a_source() {
    let document = loaded(attachable(
        &ghost(
            "1.10.0",
            r#""scripts": {"scale": 0.9375, "scaleX": 2, "scalex": "3.0"}"#,
        ),
        &cx(),
    ));
    // Nothing at warning level (without the `molang` feature the string script is noted as
    // not checked).
    clean(document.diagnostics());
    let scripts = document.description.slots.scripts.as_ref().unwrap();
    assert_eq!(scripts.scale, Some(Molang::Const(0.9375)));
    // A number builds no script.
    assert!(scripts.scale.as_ref().unwrap().source().is_none());
}

/// Of `scaleX` and `scalex` the lower-case spelling is the effective scale.
#[test]
fn of_scale_x_written_in_both_cases_the_lower_case_one_is_effective() {
    let document = loaded(attachable(
        &ghost(
            "1.10.0",
            r#""scripts": {"scale": 0.9375, "scaleX": 2, "scalex": "3.0"}"#,
        ),
        &cx(),
    ));
    let scripts = document.description.slots.scripts.as_ref().unwrap();
    assert_eq!(scripts.effective_scale_x().unwrap().as_str(), "3.0");
}

#[test]
fn every_expression_takes_the_pack_s_molang_version() {
    let members = r#""animations": {"walk": "animation.walk"}, "held_item_scale": "query.is_baby ? 0.5 : 1.0", "render_controllers": [{"controller.render.x": "query.is_baby"}], "scripts": {"scale": "1.5", "animate": [{"walk": "query.is_moving"}]}"#;
    for (a, b, c) in [(1, 13, 0), (1, 21, 0), (1, 26, 50)] {
        let document = loaded(attachable(&ghost("1.26.0", members), &rp(a, b, c)));
        let expected = Some(pack_version(a, b, c));
        let d = &document.description;
        let scripts = d.slots.scripts.as_ref().unwrap();
        let sources = [
            scripts.scale.as_ref().unwrap().source().unwrap(),
            scripts.animate.as_ref().unwrap()[0]
                .condition()
                .unwrap()
                .source()
                .unwrap(),
            d.slots.render_controllers.as_ref().unwrap()[0]
                .condition()
                .unwrap()
                .source()
                .unwrap(),
        ];
        for source in sources {
            assert_eq!(source.raw_version(), expected, "{}", source.as_str());
        }
        // `held_item_scale` is built without a version by its reader; the load gives
        // it the pack's.
        let Some(HeldItemScale::Molang(Molang::Expr(scale))) = &d.slots.held_item_scale else {
            panic!("{:?}", d.slots.held_item_scale);
        };
        assert_eq!(scale.raw_version(), expected);
    }
}

#[test]
fn neither_format_version_nor_the_description_s_min_engine_version_selects_a_molang_version() {
    let old = loaded(attachable(
        &ghost(
            "1.10.0",
            r#""min_engine_version": "1.8.0", "scripts": {"scale": "1.5"}"#,
        ),
        &rp(1, 21, 0),
    ));
    let scale = old
        .description
        .slots
        .scripts
        .as_ref()
        .unwrap()
        .scale
        .as_ref();
    assert_eq!(
        scale.unwrap().source().unwrap().raw_version(),
        Some(pack_version(1, 21, 0))
    );
}

#[test]
fn an_object_form_expression_is_a_wrong_type() {
    // No member takes `{expression, version}`: the schema's node is a number, a boolean or a
    // string.
    for (members, at) in [
        (
            r#""scripts": {"scale": {"expression": "1.0", "version": 5}}"#,
            "scripts/scale",
        ),
        (
            r#""scripts": {"pre_animation": [{"expression": "1.0", "version": 5}]}"#,
            "scripts/pre_animation/0",
        ),
        (
            r#""render_controllers": [{"controller.render.x": {"expression": "1.0", "version": 5}}]"#,
            "render_controllers/0/controller.render.x",
        ),
    ] {
        let d = rejected(attachable(&ghost("1.10.0", members), &cx()));
        expect_at(
            &d,
            "core/invalid_type",
            Severity::Error,
            &format!("minecraft:attachable/description/{at}"),
        );
        assert_eq!(d.len(), 1, "{members}: {}", lines(&d).join("\n"));
    }
}

/// A string `held_item_scale` is Molang from engine 1.26.30, and a Molang scale has no
/// constant value.
#[test]
fn a_string_held_item_scale_is_a_molang_expression_without_a_constant_value() {
    let string = r#""held_item_scale": "query.is_on_screen ? 1.5 : 1.0""#;
    let document = loaded(attachable(&ghost("1.26.0", string), &cx()));
    assert!(matches!(
        document.description.slots.held_item_scale,
        Some(HeldItemScale::Molang(Molang::Expr(_)))
    ));
    assert_eq!(document.held_item_scale(), 1.0);
    none_of_kind(document.diagnostics(), Kind::InvalidValue);
}

#[test]
fn a_boolean_held_item_scale_is_molang() {
    let boolean = loaded(attachable(
        &ghost("1.26.0", r#""held_item_scale": true"#),
        &cx(),
    ));
    assert_eq!(
        boolean.description.slots.held_item_scale,
        Some(HeldItemScale::Molang(Molang::Bool(true)))
    );
}

/// Before engine 1.26.30 the schema's `held_item_scale` is a float: a string is refused, a
/// number is a number at every engine.
#[test]
fn a_molang_held_item_scale_needs_engine_1_26_30() {
    let string = r#""held_item_scale": "query.is_on_screen ? 1.5 : 1.0""#;
    let mut first = cx();
    first.engine_version = FormatVersion::new(1, 26, 30);
    loaded(attachable(&ghost("1.26.0", string), &first));
    let mut older = cx();
    older.engine_version = FormatVersion::new(1, 26, 20);
    let d = rejected(attachable(&ghost("1.26.0", string), &older));
    expect(
        &d,
        "core/unknown_child_option",
        Severity::Error,
        "unknown child schema option type.  Allowed types: float",
    );
    loaded(attachable(
        &ghost("1.26.0", r#""held_item_scale": 2"#),
        &older,
    ));
}

/// An array and an object are no scale. (A `null` is no scale either: `parse/nulls.rs`.)
#[test]
fn an_array_or_an_object_is_no_held_item_scale() {
    for value in ["[1]", "{}"] {
        let members = format!(r#""held_item_scale": {value}"#);
        let d = rejected(attachable(&ghost("1.26.0", &members), &cx()));
        assert_eq!(
            lines(&d),
            [
                "Error core/unknown_child_option minecraft:attachable/description/held_item_scale unknown child schema option type.  Allowed types: float"
            ],
            "{value}"
        );
    }
}

#[test]
fn the_statements_of_a_list_are_joined_into_one_script() {
    let members = r#""scripts": {"pre_animation": ["variable.a = 1;", "variable.b = query.is_local_player;"], "initialize": ["variable.c = 2;"]}"#;
    let document = loaded(attachable(&ghost("1.26.0", members), &cx()));
    assert_eq!(
        document.pre_animation().as_deref(),
        Some("variable.a = 1;variable.b = query.is_local_player;")
    );
    assert_eq!(document.initialize().as_deref(), Some("variable.c = 2;"));
    clean(document.diagnostics());
}

/// Absent, or nothing but empty strings: no script.
#[test]
fn a_statement_list_of_empty_strings_is_no_script() {
    let none = loaded(attachable(
        &ghost("1.26.0", r#""scripts": {"initialize": [""]}"#),
        &cx(),
    ));
    assert_eq!(none.initialize(), None);
    assert_eq!(none.pre_animation(), None);
}

#[cfg(feature = "molang")]
mod compiled {
    use super::*;

    #[test]
    fn every_named_script_is_compiled_at_its_schema_position() {
        // The eleven members the schema types as Molang, each on its own: a text the parser
        // rejects fails the file at that member (found by a mutant that left one unwalked).
        for name in [
            "scale",
            "scaleX",
            "scalex",
            "scaleY",
            "scaley",
            "scaleZ",
            "scalez",
            "parent_setup",
            "should_update_bones_and_effects_offscreen",
            "should_update_effects_offscreen",
            "hide_held_items",
        ] {
            let members = format!(r#""scripts": {{"{name}": "query.is_baby +"}}"#);
            let d = rejected(attachable(&ghost("1.26.0", &members), &cx()));
            expect_at(
                &d,
                INVALID,
                Severity::Error,
                &format!("minecraft:attachable/description/scripts/{name}"),
            );
            let members = format!(r#""scripts": {{"{name}": "query.is_baby"}}"#);
            silent(loaded(attachable(&ghost("1.26.0", &members), &cx())).diagnostics());
        }
    }

    #[test]
    fn a_named_script_with_a_client_only_query_compiles_clean() {
        let members = r#""scripts": {"scale": "query.distance_from_camera > 16 ? 0.5 : 1.0"}"#;
        let document = loaded(attachable(&ghost("1.10.0", members), &cx()));
        silent(document.diagnostics());
    }

    #[test]
    fn a_named_script_on_is_on_screen_compiles_clean() {
        let members = r#""scripts": {"should_update_effects_offscreen": "!query.is_on_screen"}"#;
        let document = loaded(attachable(&ghost("1.26.0", members), &cx()));
        silent(document.diagnostics());
    }

    #[test]
    fn the_joined_statements_compile_clean() {
        let members = r#""scripts": {"pre_animation": ["variable.a = 1;", "variable.b = query.is_local_player;"]}"#;
        silent(loaded(attachable(&ghost("1.26.0", members), &cx())).diagnostics());
    }

    #[test]
    fn before_1_26_0_each_statement_is_compiled_on_its_own() {
        let members = r#""scripts": {"pre_animation": ["{ variable.a = 1;", "};"]}"#;
        // 1.10.0: each element is parsed on its own, and the first is no expression.
        let d = rejected(attachable(&ghost("1.10.0", members), &cx()));
        expect_at(
            &d,
            INVALID,
            Severity::Error,
            "minecraft:attachable/description/scripts/pre_animation/0",
        );
        none_of_kind(&d, Kind::UnknownMember(Disposition::Dropped));
        // So is a 1.8.0 one, which passes the same schema node.
        let d = rejected(attachable(&ghost("1.8.0", members), &cx()));
        expect_at(
            &d,
            INVALID,
            Severity::Error,
            "minecraft:attachable/description/scripts/pre_animation/0",
        );
    }

    /// From 1.26.0 the elements are plain strings, joined into one block before the compile.
    #[test]
    fn from_1_26_0_the_statements_are_compiled_joined() {
        let members = r#""scripts": {"pre_animation": ["{ variable.a = 1;", "};"]}"#;
        let document = loaded(attachable(&ghost("1.26.0", members), &cx()));
        clean(document.diagnostics());
        assert_eq!(
            document.pre_animation().as_deref(),
            Some("{ variable.a = 1;};")
        );
    }

    #[test]
    fn a_condition_that_does_not_compile_fails_the_file_at_its_member() {
        let members = r#""animations": {"walk": "animation.walk"}, "scripts": {"animate": [{"walk": "q.is_baby +"}]}"#;
        for version in ["1.10.0", "1.26.0"] {
            let d = rejected(attachable(&ghost(version, members), &cx()));
            expect_at(
                &d,
                INVALID,
                Severity::Error,
                "minecraft:attachable/description/scripts/animate/0/walk",
            );
            // The schema rejects it: the loader's "Failed to parse" line never comes.
            none_of_kind(&d, Kind::UnknownMember(Disposition::Dropped));
        }
        let members = r#""render_controllers": [{"controller.render.x": "q.is_baby +"}]"#;
        let d = rejected(attachable(&ghost("1.10.0", members), &cx()));
        expect_at(
            &d,
            INVALID,
            Severity::Error,
            "minecraft:attachable/description/render_controllers/0/controller.render.x",
        );
    }

    /// Two `InvalidMolang` at one path are two lines of the parser, each told once: every
    /// error line becomes one finding with its own message (the severity mapping).
    #[test]
    fn a_rejected_condition_is_told_once_per_parser_line() {
        let members = r#""render_controllers": [{"controller.render.x": "q.not_a_query"}]"#;
        let d = rejected(attachable(&ghost("1.10.0", members), &cx()));
        let told: Vec<String> = d
            .iter()
            .filter(|f| f.code.id() == INVALID)
            .map(|f| {
                assert_eq!(
                    f.location.json_path.to_string(),
                    "minecraft:attachable/description/render_controllers/0/controller.render.x"
                );
                f.to_string()
            })
            .collect();
        assert_eq!(told.len(), 2, "{told:?}");
        assert!(told[0].contains(
            "Failed to resolve query query.not_a_query.  Either the query does not exist or it is not supported in this context."
        ));
        assert!(told[1].contains("unrecognized token: q.not_a_query"));
        // No line is told twice.
        assert_ne!(told[0], told[1]);
    }

    #[test]
    fn a_statement_list_with_an_unknown_query_is_dropped_with_its_findings() {
        let members = r#""scripts": {"pre_animation": ["variable.x = query.not_a_query;"], "initialize": ["variable.y = 1;"], "scale": "2.0"}"#;
        let document = loaded(attachable(&ghost("1.26.0", members), &cx()));
        let d = document.diagnostics();
        // The parser's lines first, as kept errors (the file loads), then the
        // loader's line.
        let invalid: Vec<_> = d.iter().filter(|f| f.code.id() == INVALID).collect();
        assert!(!invalid.is_empty());
        assert!(
            invalid
                .iter()
                .all(|f| f.severity == Severity::Error && f.kept)
        );
        assert!(
            invalid.iter().any(|f| f.to_string().contains(
                "Failed to resolve query query.not_a_query.  Either the query does not exist or it is not supported in this context."
            )),
            "{}",
            lines(d).join("\n")
        );
        expect(
            d,
            "visual/failed_to_parse",
            Severity::Error,
            "Failed to parse 'pre_animation'!",
        );
        let dropped = d
            .iter()
            .position(|f| f.code.id() == "visual/failed_to_parse")
            .unwrap();
        let first_invalid = d.iter().position(|f| f.code.id() == INVALID).unwrap();
        assert!(first_invalid < dropped);
        // That script is dropped; the others stay.
        let scripts = document.description.slots.scripts.as_ref().unwrap();
        assert_eq!(scripts.pre_animation, None);
        assert_eq!(document.pre_animation(), None);
        assert_eq!(document.initialize().as_deref(), Some("variable.y = 1;"));
        assert!(scripts.scale.is_some());
    }

    #[test]
    fn from_1_26_0_a_statement_list_that_does_not_parse_is_dropped() {
        let members = r#""scripts": {"pre_animation": ["1 +"], "initialize": ["1 +"], "parent_setup": "variable.a = 1;"}"#;
        let document = loaded(attachable(&ghost("1.26.0", members), &cx()));
        let d = document.diagnostics();
        expect(
            d,
            "visual/failed_to_parse",
            Severity::Error,
            "Failed to parse 'pre_animation'!",
        );
        expect(
            d,
            "visual/failed_to_parse",
            Severity::Error,
            "Failed to parse 'initialize'!",
        );
        expect_at(
            d,
            "visual/failed_to_parse",
            Severity::Error,
            "minecraft:attachable/description/scripts/pre_animation",
        );
        // The parser's own lines before "Failed to parse": content-log errors the load goes
        // past, kept errors.
        let parser: Vec<(Severity, bool)> = d
            .iter()
            .filter(|f| f.code.id() == "core/invalid_molang")
            .map(|f| (f.severity, f.kept))
            .collect();
        assert_eq!(
            parser,
            [(Severity::Error, true); 2],
            "{}",
            lines(d).join("\n")
        );
        let scripts = document.description.slots.scripts.as_ref().unwrap();
        assert_eq!(scripts.pre_animation, None);
        assert_eq!(scripts.initialize, None);
        assert!(scripts.parent_setup.is_some());
    }

    #[test]
    fn a_pack_below_the_first_molang_version_compiles_at_version_0() {
        let members = r#""scripts": {"scale": "query.distance_from_camera > 16 ? 0.5 : 1.0"}"#;
        let document = loaded(attachable(&ghost("1.10.0", members), &rp(1, 13, 0)));
        silent(document.diagnostics());
        let scale = document
            .description
            .slots
            .scripts
            .as_ref()
            .unwrap()
            .scale
            .as_ref();
        assert_eq!(
            scale.unwrap().source().unwrap().raw_version(),
            Some(RawVersion(0))
        );
    }

    #[test]
    fn the_held_item_scale_expression_is_compiled_at_its_member() {
        let good = r#""held_item_scale": "query.is_on_screen ? 1.5 : 1.0""#;
        silent(loaded(attachable(&ghost("1.26.0", good), &cx())).diagnostics());
        // A text the parser rejects fails the v1_26 schema's typed `ExpressionNode` child
        // and the loader skips the file: a refusal.
        let bad = r#""held_item_scale": "1 +""#;
        let d = rejected(attachable(&ghost("1.26.0", bad), &cx()));
        expect_at(
            &d,
            INVALID,
            Severity::Error,
            "minecraft:attachable/description/held_item_scale",
        );
    }
}

#[cfg(not(feature = "molang"))]
#[test]
fn without_the_molang_feature_nothing_compiles() {
    // Without the `molang` feature nothing is compiled: a text the parser would reject is
    // kept, and noted as not checked.
    let members = r#""scripts": {"pre_animation": ["1 +"], "scale": "1 +"}"#;
    for version in ["1.10.0", "1.26.0"] {
        let document = loaded(attachable(&ghost(version, members), &cx()));
        none(document.diagnostics(), INVALID);
        none_of_kind(
            document.diagnostics(),
            Kind::UnknownMember(Disposition::Dropped),
        );
        assert!(
            find(
                document.diagnostics(),
                "core/molang_not_checked",
                Severity::Info
            )
            .is_some()
        );
        assert!(document.pre_animation().is_some());
    }
}
