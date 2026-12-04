//! Rules: the AI goals. The findings of a goal's checks: the bounds of its members, deprecated
//! members, unknown sounds and filter tests, the legacy reader's texts, and the generic goal's
//! suffix.

mod memory;

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Code, Diagnostics, Severity};
use bedrock_addon_core::document::Component;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_family_entity_server::codes as entity_codes;
use bedrock_addon_family_entity_server::component::EntityComponent;
use bedrock_addon_family_entity_server::goal::{self, Panic};

use crate::common::goal::{
    OUT_OF_BOUNDS, assert_finding, at_version, entity_with_components, errors, finding,
    fixture_member, goal, strict,
};

/// The goal of type `T` the strict parse reads from fixture `name`'s member `key`.
fn strict_fixture<T: Component<Set = EntityComponent>>(name: &str, key: &str) -> (T, Diagnostics) {
    let (value, d) = goal::<T>(key, &fixture_member(name, key), ConvertMode::Strict);
    (value.unwrap_or_else(|| panic!("{key} is kept: {d:?}")), d)
}

/// `delayed_attack.cooldown_time`, `stomp_attack.melee_fov` and `hurt_by_target.must_see` are
/// `DeprecatedMember` with vanilla's text and are dropped: errors in a typed read (in both
/// masks), which reject the document.
#[test]
fn a_deprecated_inherited_member_is_an_error_with_vanillas_text_and_dropped() {
    const NAME: &str = "deprecated_inherited_names";
    let deprecated = |d: &Diagnostics, member: &str, text: &'static str| {
        let found = finding(d, "core/deprecated_member_worded", member)
            .unwrap_or_else(|| panic!("{member}: {d:?}"));
        assert_eq!(found.severity, Severity::Error);
        assert_eq!(
            found.code,
            core_codes::DEPRECATED_MEMBER_WORDED.with([text])
        );
        assert_eq!(d.len(), 1, "only the deprecated member is reported: {d:?}");
        assert!(
            d.unknown()
                .members_at(&bedrock_addon_json::JsonPath::new())
                .next()
                .is_none(),
            "the deprecated member is dropped"
        );
    };

    let (delayed, d) =
        strict_fixture::<goal::DelayedAttack>(NAME, "minecraft:behavior.delayed_attack");
    deprecated(
        &d,
        "cooldown_time",
        "member \"cooldown_time\" is deprecated",
    );
    assert_eq!(delayed.attack_duration(), 0.5);

    let (stomp, d) = strict_fixture::<goal::StompAttack>(NAME, "minecraft:behavior.stomp_attack");
    deprecated(&d, "melee_fov", "member \"melee_fov\" is deprecated");
    assert_eq!(stomp.stomp_range_multiplier(), 2.5);

    let (hurt, d) = strict_fixture::<goal::HurtByTarget>(NAME, "minecraft:behavior.hurt_by_target");
    deprecated(&d, "must_see", "member \"must_see\" is deprecated");
    assert!(hurt.hurt_owner());
}

/// `move_outdoors.search_count`, deprecated and re-bound, is an ordinary member.
#[test]
fn a_deprecated_and_rebound_member_is_an_ordinary_member() {
    let (outdoors, d) = strict_fixture::<goal::MoveOutdoors>(
        "deprecated_inherited_names",
        "minecraft:behavior.move_outdoors",
    );
    assert!(d.is_empty(), "a re-bound name is not reported: {d:?}");
    assert_eq!(outdoors.search_count(), 12);
}

/// `move_outdoors`'s own binding of `speed_multiplier` and `search_count` replaces the base's,
/// which carries no bound.
#[test]
fn move_outdoors_has_no_base_bound() {
    let (g, d) = goal::<goal::MoveOutdoors>(
        "minecraft:behavior.move_outdoors",
        r#"{"speed_multiplier": -1, "search_count": -1}"#,
        ConvertMode::Strict,
    );
    assert!(d.is_empty(), "{d:?}");
    let g = g.expect("kept");
    assert_eq!((g.speed_multiplier(), g.search_count()), (-1.0, -1));
}

/// `charge_speed_multiplier` at or above 1.26.0 is a deprecated
/// member, an error that rejects the document (in both masks); the goal value itself is still
/// read, the old member copied into `charge_speed` when that is absent.
#[test]
fn a_typed_charge_speed_multiplier_is_deprecated_and_copied_into_charge_speed() {
    const KEY: &str = "minecraft:behavior.aquatic_charge_attack";
    let old = fixture_member("converted_members", "aquatic_charge_old_name");
    let (g, d) = goal::<goal::AquaticChargeAttack>(KEY, &old, ConvertMode::Strict);
    let g = g.expect("kept");
    assert_finding(
        &d,
        "core/deprecated_member_worded",
        "charge_speed_multiplier",
        Severity::Error,
    );
    assert_eq!(g.charge_speed(), 0.5, "copied when charge_speed is absent");
    assert!(
        d.unknown()
            .members_at(&bedrock_addon_json::JsonPath::new())
            .next()
            .is_none()
    );
}

/// An explicit `charge_speed` wins over the deprecated `charge_speed_multiplier`.
#[test]
fn an_explicit_charge_speed_wins_over_charge_speed_multiplier() {
    let both = fixture_member("converted_members", "aquatic_charge_both_names");
    let (g, _) = goal::<goal::AquaticChargeAttack>(
        "minecraft:behavior.aquatic_charge_attack",
        &both,
        ConvertMode::Strict,
    );
    assert_eq!(
        g.expect("kept").charge_speed(),
        0.2,
        "an explicit charge_speed wins"
    );
}

/// The panic goal's damage sources in an older document: an empty list and `all` beside other
/// causes are told with the legacy texts, and the goal loads. An empty list is a level-3 line,
/// a kept error; `all` beside other causes a level-2 line, a warning.
#[test]
fn the_legacy_panic_reader_tells_an_empty_or_redundant_damage_sources_list() {
    for (json, severity, text) in [
        (
            r#"{"damage_sources": []}"#,
            "Error",
            "No damage source provided in \"damage_sources\".",
        ),
        (
            r#"{"damage_sources": ["fire", "all"]}"#,
            "Warning",
            "\"all\" is not the only damage source in the list. The other damage sources can be removed because \"all\" covers every damage source.",
        ),
    ] {
        let (goal, d) = at_version::<Panic>("minecraft:behavior.panic", json, (1, 26, 50));
        assert!(goal.is_some(), "{json}");
        let found: Vec<String> = d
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
            found,
            [format!(
                "core/invalid_value_worded {severity} damage_sources {text}"
            )],
            "{json}"
        );
    }
}

/// A sound event name the crate does not know (vanilla adds names over time) is kept with an
/// `UnknownSound` information in both modes. The string-typed sound members of the samples
/// schema are sound events too.
#[test]
fn an_unknown_sound_name_is_kept_with_an_information() {
    for mode in [ConvertMode::Strict, ConvertMode::Lenient] {
        let (g, d) = goal::<goal::Celebrate>(
            "minecraft:behavior.celebrate",
            r#"{"celebration_sound": "party"}"#,
            mode,
        );
        assert_eq!(g.expect("kept").celebration_sound(), "party");
        assert_finding(
            &d,
            "core/unknown_sound",
            "celebration_sound",
            Severity::Info,
        );
        assert!(errors(&d).is_empty());
    }
    for (key, json, member) in [
        (
            "minecraft:behavior.admire_item",
            r#"{"admire_item_sound": "nope"}"#,
            "admire_item_sound",
        ),
        (
            "minecraft:behavior.eat_mob",
            r#"{"eat_mob_sound": "nope"}"#,
            "eat_mob_sound",
        ),
        (
            "minecraft:behavior.sonic_boom",
            r#"{"attack_sound": "nope"}"#,
            "attack_sound",
        ),
        (
            "minecraft:behavior.sonic_boom",
            r#"{"charge_sound": "nope"}"#,
            "charge_sound",
        ),
        (
            "minecraft:behavior.sneeze",
            r#"{"prepare_sound": "nope"}"#,
            "prepare_sound",
        ),
        ("minecraft:behavior.sneeze", r#"{"sound": "nope"}"#, "sound"),
    ] {
        let (g, d) = strict(key, json);
        assert!(g.is_some(), "{key}");
        assert_finding(&d, "core/unknown_sound", member, Severity::Info);
    }
}

/// The sound event names the crate knows (the panda's `sneeze` and `presneeze`) read with no
/// finding.
#[test]
fn a_known_sound_name_has_no_finding() {
    let (g, d) = goal::<goal::Sneeze>(
        "minecraft:behavior.sneeze",
        r#"{"sound": "sneeze", "prepare_sound": "presneeze"}"#,
        ConvertMode::Strict,
    );
    let g = g.expect("kept");
    assert!(d.is_empty(), "{d:?}");
    assert_eq!(g.sound(), "sneeze");
}

/// The schema bounds of every typed member: a violation is an error that drops the goal in a
/// strict parse.
#[test]
fn a_value_outside_its_bound_drops_the_goal_in_a_strict_parse() {
    for (key, json, member) in OUT_OF_BOUNDS {
        let (value, d) = strict(key, json);
        assert!(value.is_none(), "{key} {json}: dropped");
        assert_finding(&d, "core/invalid_value", member, Severity::Error);
    }
}

/// Bounds apply to written values only: `work.work_in_rain_tolerance` defaults to −1, below its
/// minimum 0, with no finding.
#[test]
fn a_default_outside_its_bound_has_no_finding() {
    let (g, d) = goal::<goal::Work>("minecraft:behavior.work", "{}", ConvertMode::Strict);
    assert!(d.is_empty());
    assert_eq!(g.expect("kept").work_in_rain_tolerance(), -1);
}

/// `speed_multiplier` and `search_count` of `BaseMoveToGoal` / `BaseMoveToBlockGoal` are each
/// at least 0, for every goal deriving from them.
#[test]
fn the_move_to_goal_base_bounds_hold_for_derived_goals() {
    for (member, json) in [
        ("speed_multiplier", r#"{"speed_multiplier": -1}"#),
        ("search_count", r#"{"search_count": -1}"#),
    ] {
        let (g, d) = strict("minecraft:behavior.harvest_farm_block", json);
        assert!(g.is_none());
        assert_finding(&d, "core/invalid_value", member, Severity::Error);
    }
}

/// The `TargetGoal` bounds hold for the goals deriving from `nearest_attackable_target`.
#[test]
fn target_goal_bounds_hold_for_derived_goals() {
    for key in [
        "minecraft:behavior.nearest_prioritized_attackable_target",
        "minecraft:behavior.defend_trusted_target",
    ] {
        for member in ["within_radius", "must_see_forget_duration"] {
            let json = format!(r#"{{"{member}": -1}}"#);
            let (g, d) = strict(key, &json);
            assert!(g.is_none(), "{key} {member}");
            assert_finding(&d, "core/invalid_value", member, Severity::Error);
        }
    }
    let (g, d) = strict(
        "minecraft:behavior.nearest_prioritized_attackable_target",
        r#"{"persist_time": -1}"#,
    );
    assert!(g.is_none());
    assert_finding(&d, "core/invalid_value", "persist_time", Severity::Error);
}

/// `transport_items.search_distance: 0`: vanilla's retail text; the default is used. An error
/// in a strict parse and in a lenient one.
#[test]
fn a_transport_items_search_distance_of_0_is_an_error_and_takes_its_default() {
    let key = "minecraft:behavior.transport_items";
    let json = r#"{"search_distance": [0, 32]}"#;
    for (mode, severity) in [
        (ConvertMode::Strict, Severity::Error),
        (ConvertMode::Lenient, Severity::Error),
    ] {
        let (g, d) = goal::<goal::TransportItems>(key, json, mode);
        let found =
            finding(&d, "entity_server/search_distance", "search_distance").expect("reported");
        assert_eq!(found.severity, severity);
        assert_eq!(found.code, Code::from(&entity_codes::SEARCH_DISTANCE));
        let g = g.expect("the goal is kept");
        assert_eq!(g.search_distance(), [64.0, 32.0], "the default is used");
    }
}

/// The generic goal through a document load: a missing suffix and a 33-character suffix are
/// `GenericGoalSuffixMissing` informations and the goal is dropped; a valid suffix loads the
/// goal. Needs the component map's key routing (`goal::versioned`,
/// `goal::GenericGoal::finding`, unit-tested in `src/goal/memory.rs`).
#[test]
fn a_generic_goal_without_a_valid_suffix_is_dropped_with_an_information() {
    let long = "a".repeat(33);
    let outcome = entity_with_components(
        "1.26.20",
        &format!(
            r#""minecraft:memory_behavior.move_to_position": {{"priority": 1}},
               "minecraft:memory_behavior.move_to_position.{long}": {{"priority": 1}},
               "minecraft:memory_behavior.move_to_position.gold": {{"priority": 1}}"#
        ),
        &LoadContext::detached(),
    );
    let missing: Vec<String> = outcome
        .diagnostics
        .iter()
        .filter(|f| f.code == Code::from(&core_codes::GENERIC_GOAL_SUFFIX_MISSING))
        // an information of the crate's own (no game line), the entity loads
        .inspect(|f| assert_eq!(f.severity, Severity::Info))
        .map(|f| f.location.json_path.to_string())
        .collect();
    assert_eq!(
        missing,
        [
            "minecraft:entity/components/minecraft:memory_behavior.move_to_position".to_owned(),
            format!(
                "minecraft:entity/components/minecraft:memory_behavior.move_to_position.{long}"
            ),
        ]
    );
    let Some(bedrock_addon_core::versioning::Loaded::Stable(entity)) = outcome.value else {
        panic!("the entity loads: {:?}", outcome.diagnostics);
    };
    let goals = entity
        .components
        .iter()
        .filter(|c| {
            matches!(
                c,
                bedrock_addon_core::document::ComponentRef::Typed {
                    value: EntityComponent::MemoryBehaviorMoveToPosition(_),
                    ..
                }
            )
        })
        .count();
    assert_eq!(goals, 1, "only the suffixed goal loads");
}

/// An unknown filter test name in a goal's filters ("Filter test not found -> %s") is a kept
/// error; the goal is kept.
#[test]
fn an_unknown_filter_test_in_a_goal_is_a_kept_error() {
    let json = r#"{"filters": {"all_of": [{"test": "is_teapot", "value": true}]}}"#;
    let (value, d) = strict("minecraft:behavior.drink_milk", json);
    assert!(value.is_some());
    assert!(errors(&d).is_empty(), "{d:?}");
    let found = d
        .iter()
        .find(|f| {
            f.location
                .json_path
                .to_string()
                .starts_with("filters/all_of/0")
        })
        .unwrap_or_else(|| panic!("{d:?}"));
    assert_eq!(found.severity, Severity::Error);
    assert!(found.kept, "the goal is kept: a kept error");
    assert_eq!(
        found.code,
        core_codes::FILTER_TEST_NOT_FOUND.with(["is_teapot"])
    );
}
