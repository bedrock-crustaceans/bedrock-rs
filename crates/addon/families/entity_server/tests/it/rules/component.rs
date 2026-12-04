//! Rules: the findings of the components (severity, code, path, and the game's text where the
//! game logs one).

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_family_entity_server::component::{
    IgnoreCannotBeAttacked, Insomnia, Projectile, RotationLockedToVehicle,
    WitherTargetHighestDamage,
};

use crate::common::component::*;
use crate::common::{cx, outcome};

/// At 1.26.50 a `days_until_insomnia` of another type than a number is an
/// `insomnia_not_a_number` error at the member, with the game's text
/// `days_until_insomnia: invalid numeric value`.
#[test]
fn a_wrong_typed_insomnia_threshold_carries_the_game_s_text() {
    let (value, d) =
        read_as::<Insomnia>(r#"{ "days_until_insomnia": "three" }"#, ConvertMode::Strict);
    assert!(value.is_none(), "{d:?}");
    let found: Vec<_> = d
        .iter()
        .filter(|f| {
            matches!(f.code.id(), "entity_server/insomnia_not_a_number")
                && f.severity == Severity::Error
                && f.location.json_path.to_string() == "days_until_insomnia"
        })
        .collect();
    assert_eq!(found.len(), 1, "{d:?}");
    assert!(
        found[0].is(&bedrock_addon_family_entity_server::codes::INSOMNIA_NOT_A_NUMBER),
        "{d:?}"
    );
    assert_eq!(
        found[0].code.to_string(),
        "days_until_insomnia: invalid numeric value"
    );
}

#[test]
fn an_unknown_filter_test_of_ignore_cannot_be_attacked_is_reported() {
    let (_, d) = strict::<IgnoreCannotBeAttacked>(r#"{"filters": {"test": "is_bogus"}}"#);
    assert!(
        has(
            &d,
            |c| c.id() == "core/filter_test_not_found",
            Severity::Error,
            "filters"
        ),
        "{d:?}"
    );
}

/// A marker with a stray member keeps it and reports it as an unrecognized field.
#[test]
fn a_marker_s_stray_member_is_an_unrecognized_field_warning() {
    let (_, d) = strict::<RotationLockedToVehicle>(&fixture("marker_stray_member.json"));
    assert!(has(
        &d,
        |c| c.id() == "core/unrecognized_field",
        Severity::Warning,
        "stray"
    ));
}

/// Every `TargetGoal` name is deprecated in `wither_target_highest_damage` and `entity_types`
/// bound again: each deprecated name is a `DeprecatedMember` error in both masks, which rejects
/// the document.
#[test]
fn the_target_goal_names_of_wither_target_highest_damage_are_deprecated_errors() {
    let (value, d) = read_as::<WitherTargetHighestDamage>(
        r#"{"must_see": true, "within_radius": 5, "entity_types": []}"#,
        ConvertMode::Strict,
    );
    assert!(value.is_some(), "the member is skipped, the value read");
    for member in ["must_see", "within_radius"] {
        assert!(
            has(
                &d,
                |c| matches!(c.id(), "core/member_deprecated"),
                Severity::Error,
                member
            ),
            "{member}: {d:?}"
        );
    }
    let text = d.iter().next().map_or_default(|f| f.code.to_string());
    assert_eq!(text, "member \"must_see\" is deprecated");
}

/// A name outside `should_bounce` or `difficulty_randomization` is an error with the retail
/// text.
#[test]
fn an_unknown_projectile_enum_name_is_an_error_with_the_retail_text() {
    let (_, d) = strict::<Projectile>(&fixture("projectile_unknown_enum_names.json"));
    let texts: Vec<(&str, Severity, String, String)> = d
        .iter()
        .map(|f| {
            (
                f.code.id(),
                f.severity,
                f.location.json_path.to_string(),
                f.code.to_string(),
            )
        })
        .collect();
    assert_eq!(
        texts,
        vec![
            (
                "entity_server/not_a_valid_value",
                Severity::Error,
                "should_bounce".to_owned(),
                "'sometimes' is not a valid 'should_bounce' value.".to_owned()
            ),
            (
                "entity_server/not_a_valid_value",
                Severity::Error,
                "on_hit/impact_damage/difficulty_randomization".to_owned(),
                "'double' is not a valid 'difficulty_randomization' value.".to_owned()
            ),
        ]
    );
}

/// A legacy spawn chance the reader takes as another number than the one written (a
/// value of another type, a real or out-of-range N, an N below 1) is told where it is written
/// with an information `ValueRewritten` (the game is silent); an integer N of 1 or
/// more and a number percent are not told.
#[test]
fn a_legacy_spawn_chance_read_as_another_number_is_told_as_rewritten() {
    let told = |spawn: &str| {
        let (_, d) =
            lenient::<Projectile>(&format!(r#"{{"on_hit": {{"spawn_chance": {{{spawn}}}}}}}"#));
        let mut at: Vec<_> = d
            .iter()
            .filter(|f| matches!(f.code.id(), "core/value_rewritten"))
            .map(|f| (f.location.json_path.to_string(), f.severity))
            .collect();
        at.sort();
        at
    };
    let info = |member: &str| (format!("on_hit/spawn_chance/{member}"), Severity::Info);
    let rows: Vec<(&str, Vec<(String, Severity)>)> = vec![
        (
            r#""first_spawn_chance": "8", "second_spawn_chance": [8]"#,
            vec![info("first_spawn_chance"), info("second_spawn_chance")],
        ),
        // The camel spelling is renamed before the read, the rename told as a move (the
        // document maps the finding back to the file's spelling).
        (
            r#""first_spawn_chance": true, "secondSpawnChance": {}"#,
            vec![info("first_spawn_chance"), info("second_spawn_chance")],
        ),
        (
            r#""first_spawn_chance": 0.08, "second_spawn_chance": 1e39"#,
            vec![info("first_spawn_chance"), info("second_spawn_chance")],
        ),
        (
            r#""first_spawn_chance": 0, "second_spawn_chance": -4"#,
            vec![info("first_spawn_chance"), info("second_spawn_chance")],
        ),
        (
            r#""first_spawn_percent_chance": "50", "second_spawn_percent_chance": false"#,
            vec![
                info("first_spawn_percent_chance"),
                info("second_spawn_percent_chance"),
            ],
        ),
        (
            r#""first_spawn_chance": 8, "second_spawn_chance": 1"#,
            vec![],
        ),
        (
            r#""first_spawn_percent_chance": 5.5, "second_spawn_percent_chance": -1"#,
            vec![],
        ),
        // `null` has its own information, not a second one.
        (
            r#""first_spawn_chance": null"#,
            vec![info("first_spawn_chance")],
        ),
    ];
    let wrong: Vec<_> = rows
        .into_iter()
        .map(|(spawn, expected)| (spawn, told(spawn), expected))
        .filter(|(_, told, expected)| told != expected)
        .collect();
    assert!(wrong.is_empty(), "(row, told, expected): {wrong:#?}");
}

/// The game has no reader of `owner_launch_immunity_ticks`, typed or legacy: it is no member of
/// `projectile`, told as unknown in both reads.
#[test]
fn owner_launch_immunity_ticks_is_an_unrecognized_field_in_both_reads() {
    for mode in [ConvertMode::Strict, ConvertMode::Lenient] {
        let (value, d) = read_as::<Projectile>(r#"{"owner_launch_immunity_ticks": 5}"#, mode);
        assert!(value.is_some(), "{mode:?}: {d:?}");
        assert!(
            has(
                &d,
                |c| matches!(c.id(), "core/unrecognized_field"),
                Severity::Warning,
                "owner_launch_immunity_ticks"
            ),
            "{mode:?}: {d:?}"
        );
    }
}

/// At 1.26.40 the legacy reader ignores `trail`'s `radius` and `replaceable_blocks`, told as an
/// information since the write-back leaves them out.
#[test]
fn trail_s_ignored_members_are_told_as_dropped_below_1_26_60() {
    let (_, found) = written_components(&wrapped(
        "1.26.40",
        "minecraft:trail",
        &engine("trail_one_replaceable_block.json"),
    ));
    assert!(
        told(&found, "core/dropped_field", Severity::Info, "radius"),
        "{found:#?}"
    );
    assert!(
        told(
            &found,
            "core/dropped_field",
            Severity::Info,
            "replaceable_blocks"
        ),
        "{found:#?}"
    );
}

/// Below 1.26.60 each camel-case spelling of `teleport` is an unknown member: a kept error with
/// the game's text.
#[test]
fn teleport_s_camel_case_spellings_are_kept_errors_below_1_26_60() {
    let value = r#"{"randomTeleports": false, "minRandomTeleportTime": 1, "maxRandomTeleportTime": 2,
            "randomTeleportCube": [1, 2, 3], "targetDistance": 4, "lightTeleportChance": 0.5,
            "darkTeleportChance": 0.6}"#;
    let (_, found) = written_components(&wrapped("1.26.50", "minecraft:teleport", value));
    let lines: Vec<String> = found
        .iter()
        .filter(|f| f.kept)
        .map(|f| f.code.to_string())
        .collect();
    assert_eq!(
        lines,
        [
            "randomTeleports",
            "minRandomTeleportTime",
            "maxRandomTeleportTime",
            "randomTeleportCube",
            "targetDistance",
            "lightTeleportChance",
            "darkTeleportChance"
        ]
        .map(|name| format!("child '{name}' not valid here."))
    );
}

/// A legacy spelling written as `null` that the lenient read renames is absent, and its
/// information is told where the file has it (the projectile's legacy aliases; teleport's
/// camel-case spellings are no members of its 1.26.60 legacy reader).
#[test]
fn a_renamed_legacy_member_written_null_is_told_where_the_file_has_it() {
    for (version, key, value, written_at) in [
        (
            "1.26.40",
            "minecraft:projectile",
            r#"{"onFireTime": null}"#,
            "minecraft:projectile/onFireTime",
        ),
        // Renamed by the 1.26.30 → 1.26.40 step before the typed read.
        (
            "1.26.30",
            "minecraft:projectile",
            r#"{"onFireTime": null}"#,
            "minecraft:projectile/onFireTime",
        ),
    ] {
        let (components, found) = written_components(&wrapped(version, key, value));
        assert!(quiet(&found), "{key}: {found:#?}");
        let notes: Vec<String> = found
            .iter()
            .filter(|f| f.code.id() == "core/value_rewritten")
            .map(|f| f.location.json_path.to_string())
            .collect();
        assert_eq!(notes.len(), 1, "{key}: {found:#?}");
        assert!(notes[0].ends_with(written_at), "{key}: {notes:?}");
        assert!(member(&components, key).as_object().is_some(), "{key}");
    }
}

/// A typed component written `null` is told with an information where the file has it.
#[test]
fn a_typed_component_written_null_is_told_as_rewritten() {
    for (version, key) in [
        ("1.26.60", "minecraft:buoyant"),
        ("1.26.50", "minecraft:buoyant"),
        ("1.26.50", "minecraft:insomnia"),
        ("1.26.40", "minecraft:insomnia"),
    ] {
        let (_, found) = written_components(&wrapped(version, key, "null"));
        assert!(
            found.iter().any(|f| f.code.id() == "core/value_rewritten"
                && f.location.json_path.to_string().ends_with(key)),
            "{version} {key}: {found:#?}"
        );
    }
}

/// The game's 1.26.50 twin of its 1.26.60 template loads with an empty content log: no kept
/// error, and nothing else above an information.
#[test]
fn the_1_26_60_template_at_1_26_50_loads_with_no_kept_error() {
    let (_, found) = written_components(&engine("template_1_26_60_at_1_26_50.json"));
    assert!(!found.iter().any(|f| f.kept), "{found:#?}");
    assert!(
        !found.iter().any(|f| f.severity >= Severity::Warning),
        "{found:#?}"
    );
}

/// Below 1.26.60 the legacy reader's schema of `pushable_by_block` has no child (from 1.15.0):
/// the game logs `child 'unexpected_field' not valid here.` at error level and loads the entity.
#[test]
fn a_member_of_pushable_by_block_is_a_kept_error_below_1_26_60() {
    let (_, found) = written_components(&wrapped(
        "1.26.50",
        "minecraft:pushable_by_block",
        r#"{"unexpected_field": true}"#,
    ));
    assert!(
        found.iter().any(|f| f.kept
            && f.code.to_string() == "child 'unexpected_field' not valid here."
            && f.location
                .json_path
                .to_string()
                .ends_with("unexpected_field")),
        "{found:#?}"
    );
}

/// The vanilla 1.26.60 entity files load at the newest struct with no component finding at
/// warning level or above. Vanilla's own `ocelot` and `zombie_nautilus` name a component group in
/// an event that the file does not define (`minecraft:ocelot_leashed`,
/// `minecraft:zombie_nautilus_tame_unmounted`): that is the event rule's warning, not a
/// component's.
#[test]
fn the_vanilla_1_26_60_entities_load_without_a_component_finding() {
    for name in VANILLA_1_26_60 {
        let text = crate::common::fixture(&format!("vanilla/{name}.json"));
        assert!(text.contains(r#""format_version":"1.26.60""#), "{name}");
        let (_, found) = crate::common::stable(&text, &cx());
        let component_findings: Vec<_> = found
            .iter()
            .filter(|f| f.severity >= Severity::Warning)
            .filter(|f| {
                !(f.code.id() == "core/unresolved_reference"
                    && f.location.json_path.to_string().contains("/events/"))
            })
            .collect();
        assert!(
            component_findings.is_empty(),
            "{name}: {component_findings:#?}"
        );
    }
}

/// A vector written as an object that leaves a coordinate out is told with an information
/// (`ValueRewritten`), as every place the write-back changes: a seat's `position`,
/// `teleport.random_teleport_cube` and `trail.spawn_offset`, in both reads.
#[test]
fn a_vector_object_missing_a_coordinate_is_told() {
    for (version, key, value, member_at, _) in VECTORS_MISSING_A_COORDINATE {
        let (_, found) = written_components(&wrapped(version, key, value));
        assert!(quiet(&found), "{version} {key}: {found:#?}");
        assert!(
            found.iter().any(|f| f.code.id() == "core/value_rewritten"
                && f.severity == Severity::Info
                && f.location.json_path.to_string().ends_with(member_at)),
            "{version} {key}: {found:#?}"
        );
    }
}

/// From 1.15.0 a value no option of a schema reader takes is logged at error level with the
/// allowed types, and kept.
#[test]
fn a_bad_nested_value_of_a_schema_reader_is_logged_with_the_allowed_types() {
    for (key, value, tail, allowed) in SCHEMA_READER_NESTED {
        let (_, found) = written_components(&wrapped("1.26.50", key, value));
        let line = found
            .iter()
            .find(|f| {
                f.kept
                    && f.location
                        .json_path
                        .to_string()
                        .ends_with(&format!("{key}/{tail}"))
            })
            .unwrap_or_else(|| panic!("{key}: no kept error at {tail}: {found:#?}"));
        assert_eq!(line.severity, Severity::Error, "{key}");
        assert_eq!(line.code.id(), "core/unknown_child_option", "{key}");
        assert_eq!(
            line.code.to_string(),
            format!("unknown child schema option type.  Allowed types: {allowed}"),
            "{key}"
        );
    }
}

/// Below 1.15.0 the value no option takes is still logged.
#[test]
fn below_1_15_0_a_bad_nested_value_of_a_schema_reader_is_still_logged() {
    for (key, value, tail, allowed) in SCHEMA_READER_NESTED {
        let (_, found) = written_components(&wrapped("1.14.0", key, value));
        assert!(
            found.iter().any(|f| f.kept
                && f.code.id() == "core/unknown_child_option"
                && f.code.to_string()
                    == format!("unknown child schema option type.  Allowed types: {allowed}")
                && f.location
                    .json_path
                    .to_string()
                    .ends_with(&format!("{key}/{tail}"))),
            "{key}: {found:#?}"
        );
    }
}

/// The two members of a `{min, max}` legacy range object are dropped with an information each
/// (the game is silent).
#[test]
fn the_members_of_a_legacy_range_object_are_told_as_dropped() {
    for (key, member_key, beside) in LEGACY_RANGES {
        let (_, found) = legacy_range(key, member_key, r#"{"min": 1, "max": 3}"#, beside);
        for bound in ["min", "max"] {
            assert!(
                told(
                    &found,
                    "core/dropped_field",
                    Severity::Info,
                    &format!("{member_key}/{bound}")
                ),
                "{key} {bound}: {found:#?}"
            );
        }
    }
}

/// The game logs nothing for a legacy range bound that is no number (the node's only content-log
/// line is the array-size text): an information where the file has it.
#[test]
fn a_legacy_range_bound_that_is_no_number_is_an_information() {
    let (_, found) = written_components(&wrapped(
        "1.26.50",
        "minecraft:timer",
        r#"{"time": {"range_min": "bad", "range_max": 3}, "time_down_event": {"event": "demo:go"}}"#,
    ));
    assert!(!found.iter().any(|f| f.kept), "{found:#?}");
    assert!(
        told(
            &found,
            "core/invalid_value",
            Severity::Info,
            "time/range_min"
        ),
        "{found:#?}"
    );
}

/// A hand-written reader says nothing of a value of another type: the crate's finding is an
/// information.
#[test]
fn a_hand_written_legacy_reader_tells_a_value_of_another_type_as_an_information() {
    for (key, value, _, _, warned_at) in HAND_WRITTEN_LEGACY {
        let (_, found) = written_components(&wrapped("1.26.50", key, value));
        assert!(
            told(&found, "core/invalid_value", Severity::Info, warned_at),
            "{key}: {found:#?}"
        );
    }
}

/// The write-back writes the truncated integer bound, told with an information.
#[test]
fn a_real_bound_of_a_legacy_integer_range_is_told_as_rewritten() {
    let (_, found) = written_components(&wrapped(
        "1.26.50",
        "minecraft:economy_trade_table",
        r#"{"table": "trading/x.json", "cured_discount": {"range_min": -25.7, "range_max": -20}}"#,
    ));
    assert!(
        told(
            &found,
            "core/value_rewritten",
            Severity::Info,
            "cured_discount/range_min"
        ),
        "{found:#?}"
    );
}

/// The legacy `transformation` reader (log level 3) logs `Expected Number or Object.` for a
/// `delay` of another type, and the delay keeps its default; the entity loads below 1.26.60.
#[test]
fn a_legacy_transformation_delay_of_another_type_is_told_with_the_legacy_text() {
    let (components, found) = written_components(&wrapped(
        "1.26.50",
        "minecraft:transformation",
        TRANSFORMATION_WITH_A_STRING_DELAY,
    ));
    assert!(components.is_object(), "{found:#?}");
    let texts: Vec<String> = found
        .iter()
        .filter(|f| f.severity >= Severity::Warning)
        .map(|f| {
            format!(
                "{} {:?} {} {}",
                f.code.id(),
                f.severity,
                f.location.json_path,
                f.code
            )
        })
        .collect();
    assert_eq!(
        texts,
        [
            "entity_server/delay_not_number_or_object Error minecraft:entity/components/minecraft:transformation/delay Expected Number or Object."
        ],
        "{found:#?}"
    );
}

/// At 1.26.60 the typed reader binds the member (`Expected Number or Object.` is the legacy
/// reader's alone): the wrong type is an `InvalidType` error that refuses the entity.
#[test]
fn a_transformation_delay_of_another_type_is_an_invalid_type_error_at_1_26_60() {
    let refused = outcome(
        &wrapped(
            "1.26.60",
            "minecraft:transformation",
            TRANSFORMATION_WITH_A_STRING_DELAY,
        ),
        &cx(),
    );
    assert!(refused.value.is_none(), "{:#?}", refused.diagnostics);
    let at_delay: Vec<String> = refused
        .diagnostics
        .iter()
        .filter(|f| {
            f.location
                .json_path
                .to_string()
                .ends_with("transformation/delay")
        })
        .map(|f| format!("{} {:?}", f.code.id(), f.severity))
        .collect();
    assert_eq!(
        at_delay,
        ["core/invalid_type Error"],
        "{:#?}",
        refused.diagnostics
    );
    assert!(
        !refused
            .diagnostics
            .iter()
            .any(|f| f.code.to_string() == "Expected Number or Object."),
        "{:#?}",
        refused.diagnostics
    );
}
