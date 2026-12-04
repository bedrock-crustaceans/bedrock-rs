//! The Molang members of a block: permutation conditions (a string, a number or an object with
//! a version), the version each is read at, and the findings of the compile check.

#[cfg(feature = "molang")]
use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::molang::Molang;
use bedrock_addon_core::molang::MolangVersion;
use bedrock_addon_core::molang::RawVersion;
use bedrock_addon_family_block_server::Block;
use bedrock_addon_family_block_server::component::Geometry;

#[allow(unused_imports)]
use crate::common::*;

/// A number condition of a 1.26.20 document is a constant.
#[test]
fn a_number_condition_of_a_1_26_20_document_is_a_constant() {
    let block = loads(
        &modern(
            r#"{"description": {"identifier": "demo:x"}, "components": {},
        "permutations": [{"condition": 1, "components": {}}]}"#,
        ),
        &context(),
    );
    assert_eq!(block.permutations[0].condition, Molang::Const(1.0));
    assert!(block.diagnostics().is_empty(), "{:#?}", block.diagnostics());
}

/// Below 1.26.20 a condition must be a string.
#[test]
fn a_legacy_number_condition_refuses_the_block() {
    let d = rejected(
        &document(
            "1.21.0",
            r#"{"description": {"identifier": "demo:x"}, "components": {},
        "permutations": [{"condition": 1, "components": {}}]}"#,
        ),
        &context(),
    );
    expect(
        &d,
        |c| matches!(c.id(), "block_server/condition_not_string"),
        Severity::Error,
        "permutation condition must be a string value",
    );
}

/// The raw version a permutation condition was read at.
fn condition_version(block: &Block, index: usize) -> Option<RawVersion> {
    block.permutations[index]
        .condition
        .source()
        .and_then(bedrock_addon_core::molang::MolangSource::raw_version)
}

/// The compiler's diagnostic kinds behind the `InvalidMolang` / `MolangLint` findings, with
/// their severities.
#[cfg(feature = "molang")]
fn molang_kinds(d: &Diagnostics) -> Vec<(bedrock_addon_core::molang::DiagCode, Severity)> {
    d.iter()
        .filter_map(|f| match f.detail.as_deref() {
            Some(bedrock_addon_core::diagnostic::DiagnosticDetail::Molang(m)) => {
                Some((m.code(), f.severity))
            }
            _ => None,
        })
        .collect()
}

/// A string condition is read at Molang version 13, whatever the pack's.
#[test]
fn a_string_condition_is_read_at_molang_version_13() {
    let text = modern(
        r#"{"description": {"identifier": "demo:x", "states": {"demo:lit": [false, true]}}, "components": {},
        "permutations": [{"condition": "q.block_state('demo:lit')", "components": {}}]}"#,
    );
    let block = loads(&text, &molang(pack_version(1, 16, 0)));
    assert_eq!(
        condition_version(&block, 0),
        Some(RawVersion::from(MolangVersion::V13)),
        "13, not the pack's 0"
    );
    assert!(
        warnings(block.diagnostics()).is_empty(),
        "{:#?}",
        brief(block.diagnostics())
    );
}

/// A 1.21.0 block whose one permutation has `condition`.
fn legacy_condition(condition: &str) -> String {
    document(
        "1.21.0",
        &format!(
            r#"{{"description": {{"identifier": "demo:x"}}, "components": {{}},
            "permutations": [{{"condition": "{condition}", "components": {{}}}}]}}"#
        ),
    )
}

/// A legacy condition the compile check refuses refuses the block, with the compiler's kinds
/// and the game's line.
#[cfg(feature = "molang")]
#[test]
fn a_legacy_condition_that_does_not_compile_refuses_the_block() {
    use bedrock_addon_core::molang::DiagCode;
    let legacy = legacy_condition;
    let cx = molang(pack_version(1, 21, 0));
    for (condition, kinds) in [
        ("math.random(0, 1) > 0.5", &[DiagCode::InvalidOperation][..]),
        ("q.is_baby", &[DiagCode::UnknownQuery, DiagCode::Syntax][..]),
    ] {
        let d = rejected(&legacy(condition), &cx);
        let found = molang_kinds(&d);
        for kind in kinds {
            assert!(
                found.contains(&(*kind, Severity::Error)),
                "{condition}: {kind:?} in {found:?}"
            );
        }
        expect(
            &d,
            invalid_value,
            Severity::Error,
            "permutation condition failed to parse",
        );
    }
}

/// A legacy condition the compile check takes loads without a finding.
#[test]
fn a_legacy_condition_that_compiles_loads() {
    let legacy = legacy_condition;
    let cx = molang(pack_version(1, 21, 0));
    let block = loads(&legacy("math.die_roll(1, 1, 2) > 1"), &cx);
    #[cfg(feature = "molang")]
    assert!(block.diagnostics().is_empty(), "{:#?}", block.diagnostics());
    #[cfg(not(feature = "molang"))]
    let _ = block;
}

#[test]
fn a_condition_object_is_read_at_its_own_version() {
    let text = modern(
        r#"{"description": {"identifier": "demo:x", "states": {"demo:lit": [false, true]}}, "components": {},
        "permutations": [{"condition": {"expression": "q.block_state('demo:lit') && 1 || 0", "version": 5}, "components": {}}]}"#,
    );
    let block = loads(&text, &molang(context()));
    assert_eq!(condition_version(&block, 0), Some(RawVersion(5)));
    #[cfg(feature = "molang")]
    assert!(block.diagnostics().is_empty(), "{:#?}", block.diagnostics());
}

/// A condition of an invalid version, or an empty one, is dropped with an information of
/// ours and not compiled.
#[test]
fn a_condition_of_an_invalid_version_or_an_empty_one_is_dropped() {
    for condition in [
        r#"{"expression": "q.block_state('demo:lit')", "version": -1}"#,
        r#""""#,
    ] {
        let text = modern(&format!(
            r#"{{"description": {{"identifier": "demo:x"}}, "components": {{}},
            "permutations": [{{"condition": {condition}, "components": {{}}}}]}}"#
        ));
        let block = loads(&text, &molang(context()));
        // The game says nothing of the empty node: an information of ours.
        expect_at(
            block.diagnostics(),
            |c| matches!(c.id(), "core/dropped_field"),
            Severity::Info,
            "permutations/0/condition",
        );
        assert!(
            !block
                .diagnostics()
                .iter()
                .any(|f| matches!(f.code.id(), "core/invalid_molang")),
            "{condition}: not compiled"
        );
    }
}

/// A condition of version 14, above the newest, is kept and never matches; the parser's
/// findings are kept errors and the block loads.
#[test]
fn a_condition_above_the_newest_molang_version_is_kept() {
    let text = modern(
        r#"{"description": {"identifier": "demo:x"}, "components": {},
        "permutations": [{"condition": {"expression": "q.block_state('demo:lit')", "version": 14}, "components": {}}]}"#,
    );
    let block = loads(&text, &molang(context()));
    assert_eq!(block.permutations.len(), 1, "kept; it never matches");
    #[cfg(feature = "molang")]
    {
        use bedrock_addon_core::molang::DiagCode;
        let found = molang_kinds(block.diagnostics());
        // The rejecting kinds are the parser's level-3 lines, after which the
        // game's Molang loader goes on: kept errors, and the block loads.
        for expected in [
            // molang's own version lint, an information.
            (DiagCode::InvalidVersion, Severity::Info),
            (DiagCode::QueryDeprecated, Severity::Info),
            (DiagCode::UnknownQuery, Severity::Error),
            (DiagCode::Syntax, Severity::Error),
        ] {
            assert!(found.contains(&expected), "{expected:?} in {found:?}");
        }
        assert!(
            block
                .diagnostics()
                .iter()
                .filter(|f| f.severity == Severity::Error)
                .all(|f| f.kept),
            "kept: {:#?}",
            block.diagnostics()
        );
    }
}

/// A pre-1.19.70 condition that compiles under the older rules drops its permutation, with an
/// information of ours; the findings are kept errors.
#[test]
fn a_pre_1_19_70_condition_that_compiles_under_the_older_rules_drops_its_permutation() {
    let text = |condition: &str| {
        document(
            "1.19.60",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{}},
            "permutations": [{{"condition": "{condition}", "components": {{}}}}]}}"#
            ),
        )
    };
    let cx = molang(allow_listed());
    let block = loads(&text("q.is_baby"), &cx);
    #[cfg(feature = "molang")]
    {
        assert!(block.permutations.is_empty(), "compiles under B0: dropped");
        // The drop is silent in the game: an information of ours.
        expect_at(
            block.diagnostics(),
            |c| matches!(c.id(), "core/dropped_field"),
            Severity::Info,
            "permutations/0",
        );
        let found = molang_kinds(block.diagnostics());
        assert!(!found.is_empty(), "the findings are reported");
        // The parse logs its lines at level 3 and the component load goes on:
        // kept errors.
        assert!(
            found
                .iter()
                .all(|(_, severity)| *severity == Severity::Error),
            "{found:?}"
        );
        assert!(
            block
                .diagnostics()
                .iter()
                .filter(|f| f.severity == Severity::Error)
                .all(|f| f.kept),
            "{:#?}",
            block.diagnostics()
        );
    }
    #[cfg(not(feature = "molang"))]
    let _ = &block;
}

/// A pre-1.19.70 condition that fails both compiles is kept, with kept errors.
#[test]
fn a_pre_1_19_70_condition_that_fails_both_compiles_is_kept() {
    let text = |condition: &str| {
        document(
            "1.19.60",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{}},
            "permutations": [{{"condition": "{condition}", "components": {{}}}}]}}"#
            ),
        )
    };
    let cx = molang(allow_listed());
    let block = loads(&text("q.block_state("), &cx);
    assert_eq!(block.permutations.len(), 1, "fails both: kept");
    #[cfg(feature = "molang")]
    {
        let found = molang_kinds(block.diagnostics());
        assert!(
            found.contains(&(
                bedrock_addon_core::molang::DiagCode::StatementForm,
                Severity::Error
            )),
            "{found:?}"
        );
        assert!(block.diagnostics().iter().all(|f| f.kept), "kept errors");
    }
}

#[test]
fn bone_visibility_and_block_filter_tags_are_compiled_as_kept_errors() {
    let text = modern(
        r#"{"description": {"identifier": "demo:x", "states": {"demo:open": [false, true]}},
        "components": {
          "minecraft:geometry": {"identifier": "geometry.x", "bone_visibility": {"lid": "q.block_state('demo:open')", "lock": true, "hinge": "math.random(0, 1)"}},
          "minecraft:material_instances": {"*": {"texture": "x"}},
          "minecraft:placement_filter": {"conditions": [{"block_filter": [{"tags": "query.any_tag('stone')"}, {"tags": "q.block_state('x')"}]}]}}}"#,
    );
    let block = loads(&text, &molang(context()));
    let Some(Geometry::Params(geometry)) = block.components.get::<Geometry>() else {
        panic!()
    };
    assert_eq!(
        geometry.bone_visibility.as_ref().unwrap().get("lock"),
        Some(&Molang::Bool(true))
    );
    assert_eq!(geometry.bone_visibility_len(), 3, "values kept");
    #[cfg(feature = "molang")]
    {
        use bedrock_addon_core::molang::DiagCode;
        let at = |suffix: &str| -> Vec<DiagCode> {
            block
                .diagnostics()
                .iter()
                .filter(|f| f.location.json_path.to_string().ends_with(suffix))
                .filter_map(|f| match f.detail.as_deref() {
                    Some(bedrock_addon_core::diagnostic::DiagnosticDetail::Molang(m)) => {
                        Some(m.code())
                    }
                    _ => None,
                })
                .collect()
        };
        assert!(at("bone_visibility/hinge").contains(&DiagCode::InvalidOperation));
        let tags = at("block_filter/1/tags");
        assert!(
            tags.contains(&DiagCode::UnknownQuery) && tags.contains(&DiagCode::Syntax),
            "{tags:?}"
        );
        assert!(at("bone_visibility/lid").is_empty() && at("block_filter/0/tags").is_empty());
    }
    // The parser's line is level 3 and the block loads on: kept errors.
    #[cfg(feature = "molang")]
    {
        let molang_findings: Vec<_> = block
            .diagnostics()
            .iter()
            .filter(|f| {
                matches!(
                    f.detail.as_deref(),
                    Some(bedrock_addon_core::diagnostic::DiagnosticDetail::Molang(_))
                ) && (f
                    .location
                    .json_path
                    .to_string()
                    .ends_with("bone_visibility/hinge")
                    || f.location
                        .json_path
                        .to_string()
                        .ends_with("block_filter/1/tags"))
            })
            .collect();
        assert!(!molang_findings.is_empty());
        for f in molang_findings {
            assert!(
                f.severity == Severity::Error && f.kept,
                "{}: {:?} kept={}",
                f.location.json_path,
                f.severity,
                f.kept
            );
        }
    }
}

/// An item descriptor's `tags` of `item_specific_speeds` is its own spec, a kept
/// error.
#[cfg(feature = "molang")]
#[test]
fn item_specific_speeds_tags_is_a_kept_error() {
    let text = modern_components(
        r#"{"minecraft:destructible_by_mining": {"seconds_to_destroy": 1, "item_specific_speeds": [{"item": {"tags": "q.block_state('x')"}, "destroy_speed": 2}]}}"#,
    );
    let block = loads(&text, &molang(context()));
    let found: Vec<_> = block
        .diagnostics()
        .iter()
        .filter(|f| {
            matches!(
                f.detail.as_deref(),
                Some(bedrock_addon_core::diagnostic::DiagnosticDetail::Molang(_))
            ) && f.location.json_path.to_string().ends_with("item/tags")
        })
        .collect();
    assert!(!found.is_empty(), "{:#?}", brief(block.diagnostics()));
    for f in found {
        assert!(f.severity == Severity::Error && f.kept, "{f:?}");
    }
}

/// The `condition` of a legacy trigger and of a legacy event is a kept error
/// (the parsed result is dropped).
#[cfg(feature = "molang")]
#[test]
fn a_legacy_trigger_and_event_condition_is_a_kept_error() {
    let text = document(
        "1.19.40",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:on_interact": {"event": "e", "condition": "'a' + 1"}}, "events": {"e": {"condition": "'a' + 1", "responses": [{"run_command": {"command": ["say hi"]}}]}}}"#,
    );
    let mut cx = allow_listed();
    cx = molang(cx);
    let block = loads(&text, &cx);
    let found: Vec<_> = block
        .diagnostics()
        .iter()
        .filter(|f| {
            matches!(
                f.detail.as_deref(),
                Some(bedrock_addon_core::diagnostic::DiagnosticDetail::Molang(_))
            ) && f.location.json_path.to_string().ends_with("condition")
        })
        .collect();
    assert!(
        found.len() >= 2,
        "trigger and event: {:#?}",
        brief(block.diagnostics())
    );
    for f in found {
        assert!(f.severity == Severity::Error && f.kept, "{f:?}");
    }
}

/// The same loader as the item's logs the level-2
/// "Item event has both randomize and sequence tags. Sequence will be ignored."
/// for a block's legacy event: a warning at its `sequence`, the `sequence` not evaluated.
#[test]
fn a_block_event_with_randomize_and_sequence_warns_and_ignores_the_sequence() {
    let text = document(
        "1.19.40",
        r#"{"description": {"identifier": "demo:x"}, "components": {}, "events": {
            "e": {"randomize": [{"weight": 1, "run_command": {"command": ["say a"]}}], "sequence": [{"condition": "'a' + 1", "run_command": {"command": ["say b"]}}]},
            "ok": {"sequence": [{"run_command": {"command": ["say c"]}}]}}}"#,
    );
    let block = loads(&text, &molang(allow_listed()));
    let told: Vec<(String, Severity, String)> = block
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() == "shapes/event_both_randomize_and_sequence")
        .map(|f| {
            (
                f.location.json_path.to_string(),
                f.severity,
                f.code.to_string(),
            )
        })
        .collect();
    assert_eq!(
        told,
        [(
            "minecraft:block/events/e/sequence".to_owned(),
            Severity::Warning,
            "Item event has both randomize and sequence tags. Sequence will be ignored.".to_owned()
        )],
        "{:#?}",
        brief(block.diagnostics())
    );
    // no condition of the ignored sequence is compiled
    assert!(
        block
            .diagnostics()
            .iter()
            .all(|f| f.code.id() != "core/invalid_molang"),
        "{:#?}",
        brief(block.diagnostics())
    );
}

#[cfg(not(feature = "molang"))]
#[test]
fn without_the_molang_feature_expressions_are_counted_not_checked() {
    let text = block(
        "",
        r#"{}, "permutations": [{"condition": "q.block_state('demo:a')", "components": {}}]"#,
    );
    let loaded = loads(&text, &context());
    assert!(
        loaded
            .diagnostics()
            .iter()
            .any(|f| matches!(f.code.id(), "core/molang_not_checked")
                && f.severity == Severity::Info)
    );
}
