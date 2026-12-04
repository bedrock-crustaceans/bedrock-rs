//! The Molang members of an animation: how each is read, which version it compiles at, and
//! what a failure does. Without the `molang` feature a document with expressions gets one
//! `MolangNotChecked` info.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::molang::{Molang, RawVersion};
use bedrock_addon_core::version::MinEngineVersion;

use crate::common::{
    TYPE_ERROR, anim, animation, bp, clean, expect_prefix, lines, loaded, pack_molang, rejected,
    rp, the,
};

#[test]
fn a_molang_member_reads_a_number_a_boolean_or_an_expression() {
    let cx = bp(1, 16, 0);
    for (json, check) in [
        (
            "0.5",
            (|m: &Molang| matches!(m, Molang::Const(x) if (*x - 0.5).abs() < f32::EPSILON))
                as fn(&Molang) -> bool,
        ),
        ("true", |m| matches!(m, Molang::Bool(true))),
        (
            r#""q.anim_time * 2""#,
            |m| matches!(m, Molang::Expr(s) if s.raw_version() == Some(RawVersion::from(MinEngineVersion::new(1, 16, 0).molang_version()))),
        ),
    ] {
        let file = loaded(animation(
            &anim(&format!(r#"{{"blend_weight": {json}}}"#)),
            &cx,
        ));
        let weight = file.animations["animation.x"]
            .blend_weight
            .as_ref()
            .unwrap();
        assert!(check(weight), "{json}: {weight:?}");
        assert!(
            file.diagnostics()
                .at_least(Severity::Info)
                .all(|d| d.code.id() != "core/invalid_molang" && d.code.id() != "core/molang_lint"),
            "{json}: {:?}",
            lines(file.diagnostics())
        );
    }
}

#[test]
fn a_molang_object_or_null_is_a_type_error_not_a_compile_error() {
    for json in [r#"{"expression": "1", "version": 13}"#, "null"] {
        let d = rejected(animation(
            &anim(&format!(r#"{{"blend_weight": {json}}}"#)),
            &bp(1, 16, 0),
        ));
        expect_prefix(&d, "core/unknown_child_option", Severity::Error, TYPE_ERROR);
        assert!(
            d.iter().all(|f| f.code.id() != "core/invalid_molang"),
            "{json}"
        );
    }
}

#[test]
fn the_molang_version_of_an_expression_follows_the_pack() {
    let body = anim(r#"{"blend_weight": "q.anim_time"}"#);
    let version = |cx| match &the(&loaded(animation(&body, &cx))).blend_weight {
        Some(Molang::Expr(s)) => s.raw_version(),
        _ => None,
    };
    let old = version(rp(1, 16, 0));
    let new = version(rp(1, 21, 0));
    assert_ne!(old, new);
    assert_eq!(new, Some(pack_molang(1, 21, 0)));
    assert_eq!(old, Some(pack_molang(1, 16, 0)));
}

#[test]
fn a_client_only_query_is_clean_in_a_resource_pack() {
    clean(
        loaded(animation(
            &anim(r#"{"blend_weight": "query.distance_from_camera < 16"}"#),
            &rp(1, 21, 0),
        ))
        .diagnostics(),
    );
}

#[test]
fn is_on_screen_is_clean_in_a_resource_pack() {
    clean(
        loaded(animation(
            &anim(r#"{"blend_weight": "query.is_on_screen ? 1 : 0"}"#),
            &rp(1, 21, 0),
        ))
        .diagnostics(),
    );
}

#[cfg(not(feature = "molang"))]
#[test]
fn without_the_feature_a_document_with_expressions_is_not_checked() {
    let file = loaded(animation(
        &anim(r#"{"blend_weight": "1 +"}"#),
        &bp(1, 16, 0),
    ));
    assert!(
        file.diagnostics()
            .iter()
            .any(|d| d.code.id() == "core/molang_not_checked" && d.severity == Severity::Info),
        "{:?}",
        lines(file.diagnostics())
    );
}

#[cfg(feature = "molang")]
mod compiled {
    use std::sync::Arc;

    use bedrock_addon_core::diagnostic::{DiagnosticDetail, Diagnostics, Severity};
    use bedrock_addon_core::molang::{DiagCode, MolangCheck};
    use bedrock_addon_family_animation::{EventString, OneOrMany};

    use crate::common::{anim, animation, bp, clean, expect_at, lines, loaded, rejected, rp, the};

    /// The `InvalidMolang` findings: the compiler's code and the severity.
    fn invalid(d: &Diagnostics) -> Vec<(DiagCode, Severity)> {
        d.iter()
            .filter(|f| f.code.id() == "core/invalid_molang")
            .map(|f| match f.detail.as_deref() {
                Some(DiagnosticDetail::Molang(m)) => (m.code(), f.severity),
                _ => (DiagCode::Syntax, f.severity),
            })
            .collect()
    }

    /// The Molang lints of `d` as `<severity> <molang code> <path>`.
    fn lints(d: &Diagnostics) -> Vec<String> {
        d.iter()
            .filter(|f| matches!(f.code.id(), "core/molang_lint"))
            .map(|f| {
                let code = match f.detail.as_deref() {
                    Some(DiagnosticDetail::Molang(m)) => format!("{:?}", m.code()),
                    _ => "-".to_owned(),
                };
                format!("{:?} {code} {}", f.severity, f.location.json_path)
            })
            .collect()
    }

    #[test]
    fn a_typed_member_that_does_not_parse_refuses_the_file() {
        let d = rejected(animation(
            &anim(r#"{"blend_weight": "query.("}"#),
            &rp(1, 21, 0),
        ));
        expect_at(
            &d,
            "core/invalid_molang",
            Severity::Error,
            "animations/animation.x/blend_weight",
        );
    }

    #[test]
    fn a_typed_member_that_fails_to_compile_refuses_the_file() {
        let d = rejected(animation(&anim(r#"{"loop_delay": "1 +"}"#), &bp(1, 16, 0)));
        assert_eq!(
            invalid(&d),
            [(DiagCode::StatementForm, Severity::Error)],
            "{:?}",
            lines(&d)
        );
    }

    #[test]
    fn an_unknown_query_refuses_the_file() {
        let d = rejected(animation(
            &anim(r#"{"blend_weight": "query.does_not_exist"}"#),
            &rp(1, 21, 0),
        ));
        assert_eq!(
            invalid(&d),
            [
                (DiagCode::UnknownQuery, Severity::Error),
                (DiagCode::Syntax, Severity::Error)
            ],
            "{:?}",
            lines(&d)
        );
    }

    #[test]
    fn a_client_query_in_a_behavior_pack_refuses_the_file() {
        for text in ["q.noise(1, 2)", "q.is_on_screen"] {
            let d = rejected(animation(
                &anim(&format!(r#"{{"blend_weight": "{text}"}}"#)),
                &bp(1, 16, 0),
            ));
            assert_eq!(
                invalid(&d),
                [
                    (DiagCode::UnknownQuery, Severity::Error),
                    (DiagCode::Syntax, Severity::Error)
                ],
                "{text}: {:?}",
                lines(&d)
            );
            let messages: Vec<String> = d
                .iter()
                .filter_map(|f| match f.detail.as_deref() {
                    Some(DiagnosticDetail::Molang(m)) => Some(m.message().to_string()),
                    _ => None,
                })
                .collect();
            let query = text.split('(').next().unwrap().replacen("q.", "query.", 1);
            assert_eq!(
                messages,
                [
                    format!(
                        "Failed to resolve query {query}.  Either the query does not exist or it is not supported in this context."
                    ),
                    format!("unrecognized token: {text}"),
                ],
                "{text}"
            );
        }
    }

    #[test]
    fn the_compile_check_takes_the_pack_s_molang_version() {
        let body = anim(r#"{"start_delay": "'a' + 1"}"#);
        clean(loaded(animation(&body, &rp(1, 16, 0))).diagnostics());
        let d = rejected(animation(&body, &rp(1, 21, 0)));
        expect_at(
            &d,
            "core/invalid_molang",
            Severity::Error,
            "animations/animation.x/start_delay",
        );
    }

    #[test]
    fn a_timeline_expression_that_does_not_parse_is_a_kept_error() {
        let document = loaded(animation(
            &anim(r#"{"timeline": {"0.0": "v.x = ("}}"#),
            &rp(1, 21, 0),
        ));
        expect_at(
            document.diagnostics(),
            "core/invalid_molang",
            Severity::Error,
            "animations/animation.x/timeline/0.0",
        );
        // the parser's content-log error, kept: nothing rejects the file
        assert!(document.diagnostics().iter().all(|f| !f.rejects()));
    }

    #[test]
    fn a_timeline_expression_that_fails_to_compile_is_a_kept_error() {
        let file = loaded(animation(
            &anim(r#"{"timeline": {"0.0": "1 +"}}"#),
            &bp(1, 16, 0),
        ));
        assert_eq!(
            invalid(file.diagnostics()),
            [(DiagCode::StatementForm, Severity::Error)]
        );
        assert!(file.diagnostics().iter().all(|d| !d.rejects()));
        let timeline = the(&file).timeline.as_ref().unwrap();
        assert!(matches!(&timeline["0.0"], OneOrMany::One(_)));
    }

    #[test]
    fn only_the_molang_events_of_a_timeline_are_compiled() {
        let body =
            r#"{"timeline": {"0.0": ["", "/say hi", "@s minecraft:foo", "@sfoo", "v.x = 1;"]}}"#;
        let document = loaded(animation(&anim(body), &rp(1, 21, 0)));
        assert!(
            document
                .diagnostics()
                .iter()
                .all(|f| f.code.id() != "core/invalid_molang" && f.code.id() != "core/molang_lint"),
            "{:?}",
            lines(document.diagnostics())
        );
        let OneOrMany::Many(events) = &the(&document).timeline.as_ref().unwrap()["0.0"] else {
            panic!()
        };
        let molang: Vec<_> = events
            .iter()
            .filter_map(|e| match e {
                EventString::Molang(source) => Some(source.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(molang, ["v.x = 1;"]);
    }

    #[test]
    fn the_default_anim_time_update_is_compiled_once_for_every_animation() {
        let mut cx = bp(1, 16, 0);
        let check = Arc::new(MolangCheck::new());
        cx.molang = Some(Arc::clone(&check));
        let text = r#"{"format_version": "1.8.0", "animations": {"animation.a": {}, "animation.b": {"loop": true}}}"#;
        let file = loaded(animation(text, &cx));
        assert!(invalid(file.diagnostics()).is_empty());
        assert_eq!(check.cache().misses(), 1);
        assert_eq!(check.cache().hits(), 1);
    }

    #[test]
    fn a_resource_name_in_a_behavior_pack_is_an_info() {
        let file = loaded(animation(
            &anim(r#"{"blend_weight": "geometry.default"}"#),
            &bp(1, 16, 0),
        ));
        assert!(
            file.diagnostics()
                .iter()
                .any(|f| f.code.id() == "core/invalid_molang" && f.severity == Severity::Info),
            "{:?}",
            lines(file.diagnostics())
        );
    }

    /// A pack-setting query in a behaviour pack's animation is one info of the expression, as it
    /// is in any other behaviour-pack Molang.
    #[test]
    fn a_pack_setting_query_in_a_behavior_pack_is_one_info_of_the_expression() {
        // The queries exist from 1.21.130.
        let file = loaded(animation(
            &anim(r#"{"blend_weight": "query.get_pack_setting('demo:slider')"}"#),
            &bp(1, 21, 130),
        ));
        assert_eq!(
            lints(file.diagnostics()),
            ["Info QueryClientOnly animations/animation.x/blend_weight"]
        );
    }

    /// The family's own rule beside the load's: an animation keeps molang's argument-count lint
    /// for the calls the load passes over in vanilla's files (`query.anger_level(this)`).
    #[test]
    fn an_animation_keeps_the_argument_count_lint_the_load_passes_over() {
        let file = loaded(animation(
            &anim(r#"{"blend_weight": "query.anger_level(this)"}"#),
            &bp(1, 21, 130),
        ));
        assert_eq!(
            lints(file.diagnostics()),
            ["Info QueryArity animations/animation.x/blend_weight"],
            "{:?}",
            lines(file.diagnostics())
        );
    }
}
