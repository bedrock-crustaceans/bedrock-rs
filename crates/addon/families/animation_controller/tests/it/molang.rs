//! The Molang members of a controller: how each is read, which version it compiles at (the
//! file's or the pack's), and what a failure does.

use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::molang::{Molang, MolangVersion, RawVersion};
use bedrock_addon_core::version::MinEngineVersion;
use bedrock_addon_family_animation_controller::{AnimationControllerFile, StateAnimation};

use crate::common::{bp, clean, controller, ctrl, loaded, pack_molang, rp, state};

/// A state `default` with a transition and a variable `v` with an input.
const TRANSITION_AND_INPUT: &str = r#"{"transitions": [{"idle": "query.is_sneaking"}], "variables": {"v": {"input": "q.life_time"}}}"#;

/// The context version of the first transition of state `default`.
fn transition_version(file: &AnimationControllerFile) -> Option<RawVersion> {
    state(file).transitions.as_ref()?[0].condition.raw_version()
}

/// The context version of variable `v`'s `input` in state `default`.
fn input_version(file: &AnimationControllerFile) -> Option<RawVersion> {
    state(file).variables.as_ref()?["v"]
        .input
        .source()?
        .raw_version()
}

/// [`TRANSITION_AND_INPUT`] in a 1.10.0 file read in `cx`.
fn transition_and_input(cx: &LoadContext) -> AnimationControllerFile {
    loaded(controller(&ctrl("1.10.0", TRANSITION_AND_INPUT), cx)).into_value()
}

// ---- the version an expression compiles at ----

#[test]
fn a_pack_s_molang_version_is_its_engine_version_s() {
    // The mapping the tests below rely on: 1.10.0 and 1.20.50 are different Molang versions.
    assert_eq!(
        pack_molang(1, 20, 50),
        RawVersion::from(MolangVersion::from(
            &MinEngineVersion::new(1, 20, 50).engine_version()
        ))
    );
}

#[test]
fn below_1_20_50_a_controller_s_molang_takes_the_file_s_version() {
    let file = transition_and_input(&bp(1, 16, 0));
    assert_eq!(transition_version(&file), Some(pack_molang(1, 10, 0)));
    assert_eq!(input_version(&file), Some(pack_molang(1, 10, 0)));
}

#[test]
fn at_1_20_40_an_input_still_takes_the_file_s_version() {
    // Just below the 1.20.50 fix the pack's own version differs from the file's.
    assert_ne!(pack_molang(1, 20, 40), pack_molang(1, 10, 0));
    let file = transition_and_input(&bp(1, 20, 40));
    assert_eq!(input_version(&file), Some(pack_molang(1, 10, 0)));
}

#[test]
fn from_1_20_50_a_controller_s_molang_takes_the_pack_s_version() {
    assert_ne!(pack_molang(1, 20, 50), pack_molang(1, 10, 0));
    let file = transition_and_input(&bp(1, 20, 50));
    assert_eq!(transition_version(&file), Some(pack_molang(1, 20, 50)));
    assert_eq!(input_version(&file), Some(pack_molang(1, 20, 50)));
    for (a, b, c) in [(1, 21, 0), (1, 26, 10)] {
        let file = transition_and_input(&rp(a, b, c));
        assert_eq!(transition_version(&file), Some(pack_molang(a, b, c)));
    }
}

// ---- the forms of a member ----

#[test]
fn a_number_and_a_boolean_are_constants_in_an_input_and_an_animation_weight() {
    let document = loaded(controller(
        &ctrl(
            "1.10.0",
            r#"{"variables": {"a": {"input": 2}}, "animations": [{"walk": true}]}"#,
        ),
        &rp(1, 21, 0),
    ));
    let s = state(&document);
    assert!(matches!(
        s.variables.as_ref().unwrap()["a"].input,
        Molang::Const(_)
    ));
    assert!(
        matches!(&s.animations.as_ref().unwrap()[0], StateAnimation::Weighted(w) if matches!(w["walk"], Molang::Bool(true)))
    );
    clean(document.diagnostics());
}

#[test]
fn a_query_in_an_input_is_clean() {
    clean(
        loaded(controller(
            &ctrl(
                "1.10.0",
                r#"{"variables": {"speed": {"input": "query.modified_move_speed"}}}"#,
            ),
            &rp(1, 21, 0),
        ))
        .diagnostics(),
    );
}

#[test]
fn a_client_only_query_is_clean_in_a_resource_pack() {
    clean(
        loaded(controller(
            &ctrl(
                "1.10.0",
                r#"{"animations": [{"walk": "query.distance_from_camera < 32"}]}"#,
            ),
            &rp(1, 21, 0),
        ))
        .diagnostics(),
    );
}

#[test]
fn is_on_screen_is_clean_in_a_resource_pack() {
    clean(
        loaded(controller(
            &ctrl(
                "1.10.0",
                r#"{"transitions": [{"idle": "!query.is_on_screen"}]}"#,
            ),
            &rp(1, 21, 0),
        ))
        .diagnostics(),
    );
}

#[cfg(feature = "molang")]
mod compiled {
    use bedrock_addon_core::diagnostic::{DiagnosticDetail, Diagnostics, Severity};
    use bedrock_addon_core::molang::DiagCode;
    use bedrock_addon_family_animation_controller::EventString;

    use crate::common::{
        STATE, bp, controller, ctrl, expect_at, fixture, lines, loaded, rejected, rp, state,
    };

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

    // ---- inputs ----

    #[test]
    fn an_unknown_query_in_an_input_refuses_the_file() {
        let d = rejected(controller(
            &ctrl(
                "1.10.0",
                r#"{"variables": {"a": {"input": "query.does_not_exist"}}}"#,
            ),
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
    fn an_input_that_fails_to_compile_refuses_the_file() {
        let d = rejected(controller(
            &ctrl("1.10.0", r#"{"variables": {"v": {"input": "1 +"}}}"#),
            &bp(1, 16, 0),
        ));
        assert_eq!(invalid(&d), [(DiagCode::StatementForm, Severity::Error)]);
    }

    #[test]
    fn an_empty_input_refuses_the_file_at_every_molang_version() {
        let text = ctrl("1.10.0", r#"{"variables": {"v": {"input": ""}}}"#);
        let d = rejected(controller(&text, &bp(1, 16, 0)));
        expect_at(
            &d,
            "core/invalid_molang",
            Severity::Error,
            &format!("{STATE}/variables/v/input"),
        );
        let d = rejected(controller(&text, &bp(1, 20, 50)));
        assert!(
            d.iter().any(|f| f.code.id() == "core/invalid_molang"
                && f.severity == Severity::Error
                && matches!(f.detail.as_deref(), Some(DiagnosticDetail::Molang(m)) if m.code() == DiagCode::Syntax && m.message().contains("No tokens found in expression"))),
            "{:?}",
            lines(&d)
        );
    }

    #[test]
    fn an_upgraded_1_8_0_file_compiles_clean() {
        let document = loaded(controller(
            &fixture("parameters_to_variables_from_1_8_0.before.json"),
            &rp(1, 16, 0),
        ));
        assert!(
            invalid(document.diagnostics()).is_empty(),
            "{:?}",
            lines(document.diagnostics())
        );
    }

    // ---- transitions ----

    /// The Molang parser's content-log error, and the file loads with the constant 0: a kept
    /// error.
    #[test]
    fn a_transition_that_fails_to_compile_is_a_kept_error() {
        let file = loaded(controller(
            &ctrl("1.10.0", r#"{"transitions": [{"idle": "v.x = 1"}]}"#),
            &bp(1, 16, 0),
        ));
        assert_eq!(
            invalid(file.diagnostics()),
            [(DiagCode::StatementForm, Severity::Error)]
        );
        assert!(file.diagnostics().iter().all(|d| !d.rejects()));
    }

    #[test]
    fn a_transition_that_fails_to_compile_refuses_a_1_8_0_file() {
        let d = rejected(controller(
            &ctrl("1.8.0", r#"{"transitions": [{"idle": "v.x = 1"}]}"#),
            &bp(1, 16, 0),
        ));
        assert_eq!(invalid(&d), [(DiagCode::StatementForm, Severity::Error)]);
    }

    #[test]
    fn a_transition_that_does_not_parse_refuses_a_1_8_0_file() {
        let d = rejected(controller(
            &ctrl("1.8.0", r#"{"transitions": [{"idle": "query.("}]}"#),
            &rp(1, 21, 0),
        ));
        expect_at(
            &d,
            "core/invalid_molang",
            Severity::Error,
            &format!("{STATE}/transitions/0/idle"),
        );
    }

    #[test]
    fn a_transition_compiles_at_its_effective_version() {
        let text = ctrl("1.10.0", r#"{"transitions": [{"idle": "'a' + 1"}]}"#);
        let file = loaded(controller(&text, &bp(1, 16, 0)));
        assert!(
            invalid(file.diagnostics()).is_empty(),
            "{:?}",
            lines(file.diagnostics())
        );
        let file = loaded(controller(&text, &bp(1, 20, 50)));
        assert_eq!(
            invalid(file.diagnostics()),
            [(DiagCode::StringMisuse, Severity::Error)]
        );
    }

    #[test]
    fn a_lower_cased_transition_compiles_clean_and_keeps_its_written_text() {
        let document = loaded(controller(
            &ctrl(
                "1.10.0",
                r#"{"transitions": [{"idle": "query.get_name == 'Dinnerbone'"}]}"#,
            ),
            &rp(1, 21, 0),
        ));
        assert!(invalid(document.diagnostics()).is_empty());
        let t = &state(&document).transitions.as_ref().unwrap()[0];
        assert_eq!(t.condition.as_str(), "query.get_name == 'Dinnerbone'");
        assert!(
            document
                .diagnostics()
                .iter()
                .any(|d| d.code.id() == "core/case_folded_transition"
                    && d.severity == Severity::Info)
        );
    }

    /// A lower-cased transition compiles in lower case, but its findings quote the text as
    /// written.
    #[test]
    fn the_findings_of_a_lower_cased_transition_quote_its_written_text() {
        let written = "Query.Is_Baby +";
        let document = loaded(controller(
            &ctrl(
                "1.10.0",
                &format!(r#"{{"transitions": [{{"idle": "{written}"}}]}}"#),
            ),
            &rp(1, 21, 0),
        ));
        let quoted: Vec<&str> = document
            .diagnostics()
            .iter()
            .filter_map(|d| {
                d.code
                    .args_of(&bedrock_addon_core::diagnostic::codes::INVALID_MOLANG)
                    .map(|a| a[0].as_str())
            })
            .collect();
        assert!(!quoted.is_empty(), "{:?}", lines(document.diagnostics()));
        assert!(quoted.iter().all(|e| *e == written), "{quoted:?}");
    }

    // ---- events ----

    #[test]
    fn an_on_entry_event_that_fails_to_compile_is_a_kept_error() {
        let file = loaded(controller(
            &ctrl("1.10.0", r#"{"on_entry": ["1 +"]}"#),
            &bp(1, 16, 0),
        ));
        assert_eq!(
            invalid(file.diagnostics()),
            [(DiagCode::StatementForm, Severity::Error)]
        );
    }

    #[test]
    fn only_the_molang_events_of_on_entry_are_compiled() {
        let document = loaded(controller(
            &ctrl(
                "1.10.0",
                r#"{"on_entry": ["v.x = (", "/say hi", "@s minecraft:ev"]}"#,
            ),
            &rp(1, 21, 0),
        ));
        let found = invalid(document.diagnostics());
        assert!(
            !found.is_empty() && found.iter().all(|(_, s)| *s == Severity::Error),
            "{:?}",
            lines(document.diagnostics())
        );
        // Only the Molang arm reached the compiler: every finding is at `on_entry/0`.
        assert!(
            document
                .diagnostics()
                .iter()
                .filter(|d| d.code.id() == "core/invalid_molang")
                .all(|d| d.location.json_path.to_string().ends_with("on_entry/0")),
            "{:?}",
            lines(document.diagnostics())
        );
        let entry = state(&document).on_entry.as_ref().unwrap();
        let molang = entry
            .iter()
            .filter(|e| matches!(e, EventString::Molang(_)))
            .count();
        assert_eq!(molang, 1);
    }

    // ---- client-only queries in a behaviour pack ----

    /// A pack-setting query in a behaviour pack's controller is one info of the expression, as
    /// it is in any other behaviour-pack Molang. The family's own rule stays: no other
    /// client-only note (the game's default `anim_time_update` reads `query.anim_time` on the
    /// server).
    #[test]
    fn a_pack_setting_query_in_a_behavior_pack_is_one_info_of_each_expression() {
        // The queries exist from 1.21.130. A transition calls two of them, an event the third.
        let file = loaded(controller(
            &ctrl(
                "1.10.0",
                r#"{"transitions": [{"idle": "query.get_pack_setting('demo:slider') > 0 && query.is_pack_setting_enabled('demo:toggle')"}], "on_entry": ["v.x = query.is_pack_setting_selected('demo:list', 'a');"]}"#,
            ),
            &bp(1, 21, 130),
        ));
        assert_eq!(
            lints(file.diagnostics()),
            [
                format!("Info QueryClientOnly {STATE}/transitions/0/idle"),
                format!("Info QueryClientOnly {STATE}/on_entry/0"),
            ],
            "{:?}",
            lines(file.diagnostics())
        );
    }

    #[test]
    fn another_client_only_query_in_a_behavior_pack_adds_no_info() {
        let file = loaded(controller(
            &ctrl(
                "1.10.0",
                r#"{"transitions": [{"idle": "query.anim_time > 1"}, {"idle": "query.anim_time > query.get_pack_setting('demo:slider')"}]}"#,
            ),
            &bp(1, 21, 130),
        ));
        assert_eq!(
            lints(file.diagnostics()),
            [format!("Info QueryClientOnly {STATE}/transitions/1/idle")]
        );
    }

    #[test]
    fn a_pack_setting_query_in_a_resource_pack_is_no_info() {
        let file = loaded(controller(
            &ctrl(
                "1.10.0",
                r#"{"transitions": [{"idle": "query.get_pack_setting('demo:slider') > 0"}]}"#,
            ),
            &rp(1, 21, 130),
        ));
        assert_eq!(lints(file.diagnostics()), [] as [&str; 0]);
    }
}
