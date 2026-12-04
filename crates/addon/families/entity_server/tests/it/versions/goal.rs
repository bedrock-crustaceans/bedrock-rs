//! Versions: the AI goals. Which read a goal gets by the document's format version: the typed
//! struct from the goal's typed version, the typed → typed conversions and member gates up to
//! the newest struct.

use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_core::document::{Component, ComponentRef};
use bedrock_addon_family_entity_server::component::EntityComponent;
use bedrock_addon_family_entity_server::goal::{self, FloatTempt, Panic, SendEvent, Tempt};

use crate::common::goal::{
    RAM_AND_JUMP_BRAIN_KEYS, assert_finding, at_version, brain_context, entity_with_components,
    errors, event, fixture_member, goal, ram_and_jump_brain_goals_at_1_26_50, strict,
};

/// The adjacent versions of the four goals' typed slice: at 1.26.59 the legacy goal parser
/// reads each (a wrong type keeps the default with an information), at 1.26.60 the typed
/// struct does (the same member refuses the entity).
#[test]
fn the_four_goals_are_typed_at_1_26_60_and_not_at_1_26_59() {
    fn bound<T: Component<Set = EntityComponent>>(key: &str, json: &str, member: &str) {
        let (goal, d) = at_version::<T>(key, json, (1, 26, 59));
        assert!(goal.is_some(), "{key} 1.26.59: {d:#?}");
        assert!(errors(&d).is_empty(), "{key} 1.26.59: {d:#?}");
        assert!(
            // An information: the four goals' legacy reader is hand-written.
            d.iter().any(|f| f.code.id() == "core/invalid_value"
                && f.severity == Severity::Info
                && f.location.json_path.to_string() == member),
            "{key} 1.26.59: {d:#?}"
        );
        let (goal, d) = at_version::<T>(key, json, (1, 26, 60));
        assert!(goal.is_none(), "{key} 1.26.60");
        let told: Vec<String> = errors(&d)
            .iter()
            .map(|f| format!("{} {}", f.code.id(), f.location.json_path))
            .collect();
        assert_eq!(
            told,
            [format!("core/invalid_type {member}")],
            "{key} 1.26.60: {d:#?}"
        );
    }
    bound::<Panic>("minecraft:behavior.panic", r#"{"force": "yes"}"#, "force");
    bound::<Tempt>(
        "minecraft:behavior.tempt",
        r#"{"within_radius": "near"}"#,
        "within_radius",
    );
    bound::<FloatTempt>(
        "minecraft:behavior.float_tempt",
        r#"{"within_radius": "near"}"#,
        "within_radius",
    );
    bound::<SendEvent>(
        "minecraft:behavior.send_event",
        r#"{"event_choices": [{"weight": "heavy"}]}"#,
        "event_choices/0/weight",
    );
}

/// At the typed version the panic goal's reader has no rule on its damage sources: an empty
/// list and `all` beside other causes read without a finding.
#[test]
fn a_1_26_60_panic_has_no_damage_sources_rule() {
    for json in [
        r#"{"damage_sources": []}"#,
        r#"{"damage_sources": ["fire", "all"]}"#,
    ] {
        let (goal, d) = at_version::<Panic>("minecraft:behavior.panic", json, (1, 26, 60));
        assert!(goal.is_some() && d.is_empty(), "{json}: {d:#?}");
    }
}

/// The ram and jump memory goals and the ram charge sensor are typed entries from 1.26.50
/// with the Brain Prototype, read without a warning.
#[test]
fn the_ram_and_jump_brain_keys_are_typed_at_1_26_50() {
    let (entity, found) = ram_and_jump_brain_goals_at_1_26_50();
    let warned: Vec<_> = found
        .iter()
        .filter(|f| f.severity >= Severity::Warning)
        .collect();
    assert!(warned.is_empty(), "{warned:#?}");
    let typed: Vec<&str> = entity
        .components
        .iter()
        .filter_map(|entry| match entry {
            ComponentRef::Typed { name, .. } => Some(name),
            _ => None,
        })
        .collect();
    for key in RAM_AND_JUMP_BRAIN_KEYS {
        assert!(typed.contains(&key), "{key} is not typed: {typed:?}");
    }
}

/// Below 1.26.50 no slice binds the ram and jump brain keys: an unknown component, refused
/// from 1.21.89. The adjacent version 1.26.49 refuses each key.
#[test]
fn the_ram_and_jump_brain_keys_are_unknown_components_at_1_26_49() {
    let said = |found: &Diagnostics, code: &str| -> Vec<String> {
        found
            .iter()
            .filter(|f| f.code.id() == code)
            .map(|f| format!("{:?} {} {}", f.severity, f.kept, f.location.json_path))
            .collect()
    };
    for (key, json) in [
        (
            "minecraft:memory_behavior.jump_to_block.hop",
            r#"{"priority": 1}"#,
        ),
        (
            "minecraft:memory_behavior.prepare_ram_attack.ram",
            r#"{"priority": 1}"#,
        ),
        (
            "minecraft:memory_behavior.ram_attack.ram",
            r#"{"priority": 1}"#,
        ),
        (
            "minecraft:memory_sensor.find_ram_charge_position",
            r#"{"sensor_entries": []}"#,
        ),
    ] {
        let older =
            entity_with_components("1.26.49", &format!(r#""{key}": {json}"#), &brain_context());
        assert!(older.value.is_none(), "{key}: {:#?}", older.diagnostics);
        assert_eq!(
            said(&older.diagnostics, "core/unrecognized_component"),
            [format!("Error false minecraft:entity/components/{key}")],
            "{key}: {:#?}",
            older.diagnostics
        );
    }
}

/// The `(on_attack, on_kill)` events of a melee goal `key` read at `version`.
fn melee_events_at(
    key: &str,
    json: &str,
    version: (u16, u16, u16),
) -> (Option<(String, Option<String>)>, Diagnostics) {
    macro_rules! events {
        ($t:ty) => {{
            let (g, d) = at_version::<$t>(key, json, version);
            (
                g.map(|g| {
                    (
                        event(g.on_attack.as_ref()).unwrap_or_default().to_owned(),
                        event(g.on_kill.as_ref()).map(str::to_owned),
                    )
                }),
                d,
            )
        }};
    }
    match key {
        "minecraft:behavior.melee_attack" => events!(goal::MeleeAttack),
        "minecraft:behavior.melee_box_attack" => events!(goal::MeleeBoxAttack),
        "minecraft:behavior.delayed_attack" => events!(goal::DelayedAttack),
        "minecraft:behavior.stomp_attack" => events!(goal::StompAttack),
        _ => events!(goal::UseKineticWeapon),
    }
}

/// The 1.26.40 split of `on_kill` from `on_attack`, the typed path: a melee goal of a document at or above its
/// typed version and below 1.26.40 (read strictly) folds `on_kill` into `on_attack`; at
/// 1.26.40 the two are separate members.
#[test]
fn a_strict_melee_goal_below_1_26_40_folds_on_kill_into_on_attack() {
    let both = fixture_member("on_kill_overlap", "both");
    for (key, typed) in [
        ("minecraft:behavior.melee_attack", (1, 26, 0)),
        ("minecraft:behavior.melee_box_attack", (1, 26, 0)),
        ("minecraft:behavior.delayed_attack", (1, 26, 0)),
        ("minecraft:behavior.stomp_attack", (1, 26, 0)),
        ("minecraft:behavior.use_kinetic_weapon", (1, 21, 120)),
    ] {
        for version in [typed, (1, 26, 30)] {
            let (value, d) = melee_events_at(key, &both, version);
            assert!(errors(&d).is_empty(), "{key} {version:?}: {d:?}");
            assert_eq!(
                value,
                Some(("x:killed".to_owned(), None)),
                "{key} {version:?}"
            );
        }
        let (value, _) = melee_events_at(key, &both, (1, 26, 40));
        assert_eq!(
            value,
            Some(("x:hit".to_owned(), Some("x:killed".to_owned()))),
            "{key} at 1.26.40"
        );
    }
}

/// The 1.26.0 rename of `charge_speed_multiplier`, the typed path: `aquatic_charge_attack` is typed from
/// 1.21.120, where `charge_speed_multiplier` is the live name: a 1.21.130 document gets no
/// `DeprecatedMember` and the value becomes `charge_speed`; from 1.26.0 it is deprecated: an
/// error that rejects the document (in both masks).
#[test]
fn charge_speed_multiplier_is_live_below_1_26_0() {
    const KEY: &str = "minecraft:behavior.aquatic_charge_attack";
    let old = fixture_member("converted_members", "aquatic_charge_old_name");
    let (g, d) = at_version::<goal::AquaticChargeAttack>(KEY, &old, (1, 21, 130));
    assert!(d.is_empty(), "{d:?}");
    let g = g.expect("kept");
    assert_eq!(g.charge_speed(), 0.5);
    assert!(
        d.unknown()
            .members_at(&bedrock_addon_json::JsonPath::new())
            .next()
            .is_none()
    );
    let (g, d) = at_version::<goal::AquaticChargeAttack>(KEY, &old, (1, 26, 0));
    assert_finding(
        &d,
        "core/deprecated_member_worded",
        "charge_speed_multiplier",
        Severity::Error,
    );
    assert!(g.is_none(), "the document is rejected");
}

/// `pickup_items.stop_if_holding_item` exists from 1.26.30; a 1.26.20 document that writes it
/// gets `UnrecognizedField`, an error of the strict slice that refuses the document.
#[test]
fn stop_if_holding_item_is_refused_below_1_26_30() {
    const KEY: &str = "minecraft:behavior.pickup_items";
    let json = r#"{"priority": 2, "stop_if_holding_item": true}"#;
    let (g, d) = at_version::<goal::PickupItems>(KEY, json, (1, 26, 20));
    assert_finding(
        &d,
        "core/unrecognized_field",
        "stop_if_holding_item",
        Severity::Error,
    );
    assert!(g.is_none());
    let (g, d) = at_version::<goal::PickupItems>(KEY, json, (1, 26, 30));
    assert!(d.is_empty(), "{d:?}");
    assert!(g.expect("kept").stop_if_holding_item());
}

/// The older interval shapes (`ranged_attack`'s `attack_interval_min` / `_max` pair,
/// `beg.look_time` and `float_wander.float_duration` arrays) are strict errors from 1.26.40.
#[test]
fn the_older_interval_shapes_are_refused_strictly() {
    const NAME: &str = "interval_shapes_before_1_26_40";
    const RANGED: &str = "minecraft:behavior.ranged_attack";
    for (key, case, member) in [
        (RANGED, "ranged_attack_pair", "attack_interval_min"),
        (RANGED, "ranged_attack_max_only", "attack_interval_max"),
        ("minecraft:behavior.beg", "beg", "look_time"),
        (
            "minecraft:behavior.float_wander",
            "float_wander",
            "float_duration",
        ),
    ] {
        let (value, d) = strict(key, &fixture_member(NAME, case));
        assert!(value.is_none(), "{key} {case}: dropped at 1.26.40");
        assert_finding(&d, "core/invalid_value", member, Severity::Error);
    }
}

const RANGED: &str = "minecraft:behavior.ranged_attack";
const RANGED_SHAPES: &str = "ranged_attack_radius";

/// The 1.26.40 `ranged_attack` has neither `attack_range` nor `in_range_movement_mode`: a
/// strict slice refuses them.
#[test]
fn the_1_26_40_ranged_attack_refuses_attack_range_and_in_range_movement_mode() {
    let (g, d) = at_version::<goal::RangedAttack>(
        RANGED,
        &fixture_member(RANGED_SHAPES, "new_shape"),
        (1, 26, 40),
    );
    assert_finding(
        &d,
        "core/unrecognized_field",
        "attack_range",
        Severity::Error,
    );
    assert_finding(
        &d,
        "core/unrecognized_field",
        "in_range_movement_mode",
        Severity::Error,
    );
    assert!(g.is_none(), "the document is refused");
}

/// The interval pair is an error at 1.26.40, not converted.
#[test]
fn the_1_26_40_ranged_attack_refuses_the_interval_pair() {
    let (g, d) = at_version::<goal::RangedAttack>(
        RANGED,
        r#"{"attack_interval_min": 1, "attack_interval_max": 3, "attack_radius": 9}"#,
        (1, 26, 40),
    );
    assert!(g.is_none());
    assert_finding(
        &d,
        "core/invalid_value",
        "attack_interval_min",
        Severity::Error,
    );
}

/// From 1.26.50 `ranged_attack` reads `attack_range` and `in_range_movement_mode` strictly.
#[test]
fn the_1_26_50_ranged_attack_reads_attack_range() {
    let json = fixture_member(RANGED_SHAPES, "new_shape");
    let (g, d) = at_version::<goal::RangedAttack>(RANGED, &json, (1, 26, 50));
    assert!(d.is_empty(), "{d:?}");
    assert_eq!(g.expect("kept").attack_range(), (4.0, 15.0));
    let (g, d) = goal::<goal::RangedAttack>(
        RANGED,
        &json,
        bedrock_addon_core::versioning::ConvertMode::Strict,
    );
    assert!(d.is_empty(), "{d:?}");
    assert_eq!(g.expect("kept").attack_range(), (4.0, 15.0));
}

/// At 1.26.50 the old `attack_radius` is an unknown member that refuses the document.
#[test]
fn the_1_26_50_ranged_attack_refuses_attack_radius() {
    let (g, d) = at_version::<goal::RangedAttack>(RANGED, r#"{"attack_radius": 9}"#, (1, 26, 50));
    assert_finding(
        &d,
        "core/unrecognized_field",
        "attack_radius",
        Severity::Error,
    );
    assert!(g.is_none(), "the document is refused");
}
