//! The checks of the components of a section: generic goals and their suffixes, two versions
//! of one component, the table's `requires` and `deprecated_since`, and the entity validation
//! functions (timer, preferred path, spawn egg interaction).

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Code, Kind, Severity};
use bedrock_addon_core::versioning::Loaded;
use bedrock_addon_family_entity_server::codes as entity_codes;

use crate::common::{
    codes, component_keys, cx, doc, outcome, reparse, stable, with_code, with_components,
};

#[test]
fn spawn_egg_interaction_without_offspring_is_kept_with_the_game_line() {
    let text = r#"{ "description": { "identifier": "demo:x" }, "components": { "minecraft:spawn_egg_interaction": {} } }"#;
    let (entity, found) = stable(&doc("1.26.50", text), &cx());
    // The game logs at `initialize` and keeps the definition: so does the crate.
    assert_eq!(entity.components.len(), 1, "{found:#?}");
    assert!(
        with_code(&found, "DroppedComponent").is_empty(),
        "{found:#?}"
    );
    let told = with_code(&found, "entity_server/spawn_egg_needs_offspring");
    assert_eq!(told.len(), 1, "{found:#?}");
    assert_eq!(
        told[0].code,
        Code::from(&entity_codes::SPAWN_EGG_NEEDS_OFFSPRING)
    );
    assert_eq!(
        told[0].location.json_path.to_string(),
        "minecraft:entity/components/minecraft:spawn_egg_interaction"
    );
    // The game's level-3 line, and the entity loads: a kept error.
    assert_eq!((told[0].severity, told[0].kept), (Severity::Error, true));
    let with_offspring = r#"{ "description": { "identifier": "demo:x" }, "components": { "minecraft:spawn_egg_interaction": {} },
        "component_groups": { "g": { "minecraft:offspring": {} } } }"#;
    let (entity, found) = stable(&doc("1.26.50", with_offspring), &cx());
    assert_eq!(entity.components.len(), 1);
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn a_null_group_from_1_21_90_is_dropped() {
    let text = r#"{ "description": { "identifier": "demo:x" }, "components": {}, "component_groups": { "g": null, "h": {} } }"#;
    let (entity, found) = stable(&doc("1.26.50", text), &cx());
    // A `null` member is absent, so the group
    // is not there, without a line of the game's: an information of the crate's own.
    assert!(codes(&found, Severity::Warning).is_empty(), "{found:#?}");
    assert_eq!(codes(&found, Severity::Info), ["core/invalid_value"]);
    assert_eq!(entity.component_groups.len(), 1);
}

/// A generic memory goal under each key of `keys`, in a document of `version`.
fn generic_goals(version: &str, keys: &[&str]) -> String {
    let goals: Vec<String> = keys
        .iter()
        .enumerate()
        .map(|(i, key)| format!(r#""{key}": {{"priority": {i}}}"#))
        .collect();
    doc(
        version,
        &format!(
            r#"{{"description": {{"identifier": "x:a"}}, "components": {{{}}}}}"#,
            goals.join(", ")
        ),
    )
}

const MOVE_TO: &str = "minecraft:memory_behavior.move_to_position";

/// From 1.26.20 a generic memory goal without a suffix, or with
/// one outside `[A-Za-z0-9_]{1,32}`, is `GenericGoalSuffixMissing` (an information of the crate's own: the game logs no line, the component is dropped and the
/// entity loads) and dropped; each named goal
/// is its own entry under its written key, and writes back under it.
#[test]
fn each_suffixed_generic_goal_is_its_own_entry() {
    let long = format!("{MOVE_TO}.{}", "a".repeat(33));
    let gold = format!("{MOVE_TO}.gold");
    let iron = format!("{MOVE_TO}.iron_2");
    let outcome = outcome(
        &generic_goals("1.26.20", &[MOVE_TO, &long, &gold, &iron]),
        &cx(),
    );
    let missing: Vec<String> = outcome
        .diagnostics
        .iter()
        .filter(|d| d.code == Code::from(&core_codes::GENERIC_GOAL_SUFFIX_MISSING))
        .inspect(|d| assert_eq!(d.severity, Severity::Info))
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(
        missing,
        [
            format!("minecraft:entity/components/{MOVE_TO}"),
            format!("minecraft:entity/components/{long}"),
        ]
    );
    let Some(Loaded::Stable(entity)) = outcome.value else {
        panic!("the entity loads: {:#?}", outcome.diagnostics);
    };
    // The 1.26.50 step adds `uses_legacy_ambient_sounds` behind them.
    let ambient = "minecraft:uses_legacy_ambient_sounds".to_owned();
    assert_eq!(
        component_keys(&entity),
        [gold.clone(), iron.clone(), ambient.clone()]
    );
    assert_eq!(component_keys(&reparse(&entity)), [gold, iron, ambient]);
}

/// below 1.26.20 the bare key is a legacy key and gets the suffix `.legacy` on
/// upgrade (ours).
#[test]
fn a_bare_generic_goal_below_1_26_20_gets_the_legacy_suffix() {
    let (entity, found) = stable(&generic_goals("1.26.10", &[MOVE_TO]), &cx());
    assert!(codes(&found, Severity::Error).is_empty(), "{found:#?}");
    // Section A of the 1.26.20 step adds `uses_legacy_friction` after it.
    assert_eq!(
        component_keys(&entity),
        [
            format!("{MOVE_TO}.legacy"),
            "minecraft:uses_legacy_friction".to_owned(),
            // The 1.26.50 step's.
            "minecraft:uses_legacy_ambient_sounds".to_owned(),
        ]
    );
}

/// two versions of one component in a section (`looked_at` supersedes `lookat`):
/// `DuplicateComponentVersion`, and the superseded one is dropped.
#[test]
fn two_versions_of_one_component_keep_the_newer() {
    // in the legacy slice; from 1.21.89 the old key alone rejects the entity
    // (strict).
    let (entity, found) = stable(
        &with_components(
            "1.21.50",
            r#""minecraft:lookat": {}, "minecraft:looked_at": {}"#,
        ),
        &cx(),
    );
    assert!(
        with_code(&found, "core/duplicate_component_version").len() == 1,
        "{found:#?}"
    );
    let keys = component_keys(&entity);
    assert!(keys.contains(&"minecraft:looked_at".to_owned()), "{keys:?}");
    assert!(!keys.contains(&"minecraft:lookat".to_owned()), "{keys:?}");
}

/// The game binds `bounciness` and `air_drag_modifier` in its 1.26.30 slice onward: in a document
/// below it they are unknown components whatever is turned on, the Beta APIs and a base-game pack
/// included.
#[test]
fn bounciness_and_air_drag_modifier_are_unknown_components_below_1_26_30() {
    let mut beta = cx();
    beta.beta_apis = true;
    let mut base_game = cx();
    base_game.is_base_game_pack = true;
    for key in ["minecraft:bounciness", "minecraft:air_drag_modifier"] {
        let text = with_components("1.26.20", &format!(r#""{key}": {{}}"#));
        for (name, load) in [
            ("default", cx()),
            ("beta APIs", beta.clone()),
            ("base game", base_game.clone()),
        ] {
            let refused = outcome(&text, &load);
            assert!(
                refused.value.is_none(),
                "{key} {name}: {:#?}",
                refused.diagnostics
            );
            let unknown = with_code(&refused.diagnostics, "core/unrecognized_component");
            assert_eq!(unknown.len(), 1, "{key} {name}: {:#?}", refused.diagnostics);
            assert_eq!(
                unknown[0].location.json_path.to_string(),
                format!("minecraft:entity/components/{key}")
            );
            assert!(
                refused
                    .diagnostics
                    .iter()
                    .all(|f| f.code.kind() != Kind::Toggle),
                "{key} {name}: {:#?}",
                refused.diagnostics
            );
        }
        // From 1.26.30 the game binds it.
        let (_, found) = stable(
            &with_components("1.26.30", &format!(r#""{key}": {{}}"#)),
            &cx(),
        );
        assert!(found.is_empty(), "{key}: {found:#?}");
    }
}

/// From its deprecation `behavior.enderman_take_block` is no component of the schema: an error
/// in the strict slice of 1.21.100 that refuses the entity, and no finding of a deprecated member.
#[test]
fn enderman_take_block_from_1_21_100_is_no_component_of_the_schema() {
    let refused = outcome(
        &with_components(
            "1.21.100",
            r#""minecraft:behavior.enderman_take_block": {"priority": 1}"#,
        ),
        &cx(),
    );
    assert!(refused.value.is_none(), "{:#?}", refused.diagnostics);
    let unknown = with_code(&refused.diagnostics, "core/component_not_in_schema");
    assert_eq!(unknown.len(), 1, "{:#?}", refused.diagnostics);
    assert_eq!(unknown[0].severity, Severity::Error);
    assert!(
        !refused
            .diagnostics
            .iter()
            .any(|f| f.code.kind() == Kind::Deprecated),
        "{:#?}",
        refused.diagnostics
    );
}

/// with the goal's member gate: the step's `stop_if_holding_item: false` in a
/// document below 1.26.30 is the default the gate would leave, so it raises no finding; a value
/// the author wrote there is `UnrecognizedField`.
#[test]
fn the_stop_if_holding_item_a_step_inserts_is_not_reported_by_the_member_gate() {
    let goal = |members: &str| {
        with_components(
            "1.26.20",
            &format!(r#""minecraft:behavior.pickup_items": {{"priority": 1{members}}}"#),
        )
    };
    let (_, found) = stable(&goal(""), &cx());
    assert!(found.is_empty(), "{found:#?}");
    // The file's own `true` is a member the 1.26.20 struct lacks: the strict slice refuses
    // it.
    let refused = outcome(&goal(r#", "stop_if_holding_item": true"#), &cx());
    assert!(refused.value.is_none());
    assert_eq!(
        codes(&refused.diagnostics, Severity::Error),
        ["core/unrecognized_field"]
    );
}

/// `deprecated_since`: each superseded legacy key, alone in a
/// document at its deprecation version, is `DeprecatedMember` and dropped.
#[test]
fn each_superseded_legacy_key_is_deprecated_from_its_version() {
    for (key, version) in [
        ("minecraft:scaffolding_climber", "1.17.10"),
        ("minecraft:foot_size", "1.16.100"),
        ("minecraft:lookat", "1.21.40"),
        ("minecraft:body_rotation_axis_aligned", "1.21.100"),
        ("minecraft:input_air_controlled", "1.21.110"),
        ("minecraft:dash", "1.21.110"),
        ("minecraft:pushable", "1.26.10"),
        ("minecraft:behavior.follow_target_captain", "1.26.20"),
    ] {
        let mut no_upgrade = cx();
        no_upgrade.is_base_game_pack = false;
        let text = doc(
            version,
            &format!(
                r#"{{"description": {{"identifier": "x:a"}}, "do_not_upgrade": true, "components": {{"{key}": {{}}}}}}"#
            ),
        );
        // the key is no member of the schema at its version: at the
        // component, a warning that drops it in the legacy slice (below 1.21.89), an error that
        // rejects the entity in a strict one.
        let loaded = outcome(&text, &no_upgrade);
        let unknown = with_code(&loaded.diagnostics, "core/component_not_in_schema");
        assert_eq!(unknown.len(), 1, "{key}: {:#?}", loaded.diagnostics);
        assert_eq!(
            unknown[0].location.json_path.to_string(),
            format!("minecraft:entity/components/{key}")
        );
        assert_eq!(
            unknown[0].code.to_string(),
            "this component was found in the input, but is not present in the Schema"
        );
        assert!(
            with_code(&loaded.diagnostics, "DeprecatedMember").is_empty(),
            "{key}: {:#?}",
            loaded.diagnostics
        );
        let strict = !matches!(version, "1.17.10" | "1.16.100" | "1.21.40");
        if strict {
            assert_eq!(unknown[0].severity, Severity::Error, "{key}");
            assert!(loaded.value.is_none(), "{key} rejects the entity");
        } else {
            assert_eq!(unknown[0].severity, Severity::Warning, "{key}");
            let (entity, _) = stable(&text, &no_upgrade);
            assert!(
                !component_keys(&entity).contains(&key.to_owned()),
                "{key} is dropped"
            );
        }
    }
}

/// The timer validation: a `timer` with both `time` and
/// `random_time_choices` is told (`ValidationResultCode` 1, a warning) and keeps `time`, in
/// `components` and in each group; either alone says nothing.
#[test]
fn a_timer_with_time_and_random_time_choices_is_a_warning() {
    let text = "Both \"time\" and \"random_time_choices\" have been specified for a timer. Defaulting to \"time\".";
    let both = r#"{"time": [1, 2], "random_time_choices": [{"value": 3, "weight": 1}]}"#;
    let (_, found) = stable(
        &with_components("1.26.50", &format!(r#""minecraft:timer": {both}"#)),
        &cx(),
    );
    let warned: Vec<String> = found
        .iter()
        .filter(|f| f.severity == Severity::Warning)
        .map(|f| format!("{} {}", f.location.json_path, f.code))
        .collect();
    assert_eq!(
        warned,
        [format!(
            "minecraft:entity/components/minecraft:timer {text}"
        )]
    );
    let group = doc(
        "1.26.50",
        &format!(
            r#"{{"description": {{"identifier": "x:a"}}, "components": {{}}, "component_groups": {{"g": {{"minecraft:timer": {both}}}}}}}"#
        ),
    );
    let (_, found) = stable(&group, &cx());
    assert_eq!(
        codes(&found, Severity::Warning),
        ["entity_server/timer_both"],
        "{found:#?}"
    );
    for alone in [
        r#"{"time": [1, 2]}"#,
        r#"{"random_time_choices": [{"value": 3}]}"#,
    ] {
        let (_, found) = stable(
            &with_components("1.26.50", &format!(r#""minecraft:timer": {alone}"#)),
            &cx(),
        );
        assert!(
            codes(&found, Severity::Warning).is_empty(),
            "{alone}: {found:#?}"
        );
    }
}

/// The preferred path validation: a block in two cost groups of
/// `preferred_path` is an error (`ValidationResultCode` 2) at the second group that refuses the entity, with the
/// game's text and the block's name; the same block twice in one group says nothing.
#[test]
fn a_preferred_path_block_in_two_cost_groups_is_an_error() {
    let path = |sets: &str| {
        with_components(
            "1.26.50",
            &format!(r#""minecraft:preferred_path": {{"preferred_path_blocks": {sets}}}"#),
        )
    };
    let refused = outcome(
        &path(
            r#"[{"cost": 0, "blocks": ["minecraft:grass_path", "minecraft:stone"]}, {"cost": 3, "blocks": ["minecraft:dirt", {"name": "minecraft:stone"}]}]"#,
        ),
        &cx(),
    );
    assert!(refused.value.is_none());
    let errors: Vec<String> = refused
        .diagnostics
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .map(|f| {
            format!(
                "{} {:?} {} {}",
                f.code.id(),
                f.phase,
                f.location.json_path,
                f.code
            )
        })
        .collect();
    assert_eq!(
        errors,
        [
            "entity_server/duplicate_path_block Validate minecraft:entity/components/minecraft:preferred_path/preferred_path_blocks/1 Duplicate block descriptors in two costing groups minecraft:stone"
        ],
        "{:#?}",
        refused.diagnostics
    );
    let (_, found) = stable(
        &path(
            r#"[{"cost": 0, "blocks": ["minecraft:stone", "minecraft:stone"]}, {"cost": 3, "blocks": ["minecraft:dirt"]}]"#,
        ),
        &cx(),
    );
    assert!(codes(&found, Severity::Warning).is_empty(), "{found:#?}");
}

// The game's test for a deprecated component after its cut-off version: at 1.16.100 `minecraft:foot_size` is no component of the schema, and the log
// holds `minecraft:foot_size: this component was found in the input, but is not present in
// the Schema` (the path, then the text). The legacy slice is unstrict: a warning, kept.
#[test]
fn an_unknown_component_has_the_game_text_at_the_component() {
    let text = crate::common::fixture("engine/foot_size_1_16_100.json");
    let after = outcome(&text, &cx());
    assert!(after.value.is_some(), "{:#?}", after.diagnostics);
    let found: Vec<_> = after
        .diagnostics
        .iter()
        .filter(|f| matches!(f.code.id(), "core/component_not_in_schema"))
        .map(|f| {
            (
                f.severity,
                f.location.json_path.to_string(),
                f.code.to_string(),
            )
        })
        .collect();
    assert_eq!(
        found,
        [(
            Severity::Warning,
            "minecraft:entity/components/minecraft:foot_size".to_owned(),
            "this component was found in the input, but is not present in the Schema".to_owned()
        )]
    );
    // Before the cut-off (`..._BeforeCutOffVersion_NoContentErrors`): no such line.
    let before = crate::common::fixture("engine/foot_size_1_16_0.json");
    let earlier = outcome(&before, &cx());
    assert!(
        earlier.diagnostics.iter().all(|f| !matches!(
            f.code.id(),
            "core/component_not_in_schema"
                | "core/unrecognized_component"
                | "core/unrecognized_component_worded"
        )),
        "{:#?}",
        earlier.diagnostics
    );
}

// The split at the strict slices' edge itself.
#[test]
fn a_deprecated_component_is_a_warning_at_1_21_88_and_rejects_at_1_21_89() {
    let text = |version: &str| {
        doc(
            version,
            r#"{"description": {"identifier": "x:a"}, "components": {"minecraft:lookat": {}}}"#,
        )
    };
    let legacy = outcome(&text("1.21.88"), &cx());
    assert!(legacy.value.is_some(), "{:#?}", legacy.diagnostics);
    let found = with_code(&legacy.diagnostics, "core/component_not_in_schema");
    assert_eq!(found.len(), 1, "{:#?}", legacy.diagnostics);
    assert_eq!(found[0].severity, Severity::Warning);
    let strict = outcome(&text("1.21.89"), &cx());
    assert!(strict.value.is_none(), "{:#?}", strict.diagnostics);
    let found = with_code(&strict.diagnostics, "core/component_not_in_schema");
    assert_eq!(found.len(), 1, "{:#?}", strict.diagnostics);
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!(
        found[0].code.to_string(),
        "this component was found in the input, but is not present in the Schema"
    );
}
