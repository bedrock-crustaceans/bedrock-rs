//! Upgrade: the AI goals. What the lenient conversion of a goal (a document below the goal's
//! typed version) makes of the older shapes and of the members it cannot read.

mod descriptor;

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::shared::RangeForm;
use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_family_entity_server::goal::{self, SendEvent, Tempt};

use crate::common::goal::{
    OUT_OF_BOUNDS, assert_finding, at_version, converted, errors, event, finding, findings,
    fixture, fixture_member, goal, lenient,
};
use crate::common::{codes, cx, stable, vanilla};

/// A member of the wrong type is kept as its default, with an information, in the lenient
/// conversion; the other members are read.
#[test]
fn a_wrong_typed_member_takes_its_default_in_the_lenient_conversion() {
    let (melee, d) = goal::<goal::MeleeAttack>(
        "minecraft:behavior.melee_attack",
        r#"{"priority": 2, "speed_multiplier": "fast", "track_target": true}"#,
        ConvertMode::Lenient,
    );
    let melee = melee.expect("the lenient conversion keeps the goal");
    assert_eq!(
        melee.speed_multiplier, None,
        "the bad member takes its default"
    );
    assert_eq!(melee.speed_multiplier(), 1.0);
    assert_eq!(melee.priority(), 2);
    assert!(melee.track_target());
    assert_finding(&d, "core/invalid_value", "speed_multiplier", Severity::Info);
    assert!(errors(&d).is_empty());

    let json = fixture_member("converted_members", "breed_wrong_type");
    let (breed, d) = converted::<goal::Breed>("minecraft:behavior.breed", &json);
    assert_eq!(breed.speed_multiplier, None);
    assert_eq!(breed.speed_multiplier(), 1.0);
    assert_eq!(breed.priority(), 3);
    assert_finding(&d, "core/invalid_value", "speed_multiplier", Severity::Info);
}

/// Below 1.26.60 the legacy goal parser reads `tempt`: a wrong type keeps the default, and the
/// entity loads.
#[test]
fn a_tempt_below_1_26_60_gives_a_wrong_typed_member_its_default() {
    let (goal, d) = at_version::<Tempt>(
        "minecraft:behavior.tempt",
        r#"{"speed_multiplier": "fast", "within_radius": 4}"#,
        (1, 26, 50),
    );
    let goal = goal.expect("a tempt");
    assert_eq!(goal.speed_multiplier, None);
    assert!((goal.within_radius() - 4.0).abs() < f32::EPSILON);
    assert!(errors(&d).is_empty(), "{d:#?}");
    // The hand-written legacy reader takes the default without a word.
    assert_finding(&d, "core/invalid_value", "speed_multiplier", Severity::Info);
}

/// The legacy `send_event` reader: a negative minimum becomes 1, a negative maximum 512, a
/// minimum above the maximum is swapped, each with its text.
#[test]
fn the_legacy_send_event_reader_corrects_negative_and_swapped_ranges() {
    let json = r#"{"event_choices": [
        {"min_activation_range": -2, "max_activation_range": -3},
        {"min_activation_range": 9, "max_activation_range": 4}]}"#;
    let (goal, d) = at_version::<SendEvent>("minecraft:behavior.send_event", json, (1, 26, 50));
    let goal = goal.expect("a send_event");
    let choices = goal.event_choices.as_ref().unwrap();
    assert!((choices[0].min_activation_range() - 1.0).abs() < f32::EPSILON);
    assert!((choices[0].max_activation_range() - 512.0).abs() < f32::EPSILON);
    assert!((choices[1].min_activation_range() - 4.0).abs() < f32::EPSILON);
    assert!((choices[1].max_activation_range() - 9.0).abs() < f32::EPSILON);
    let texts: Vec<String> = d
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
            "core/invalid_value_worded Warning event_choices/0/min_activation_range 'min_activation_range' must not be negative, defaulting to 1.0",
            "core/invalid_value_worded Warning event_choices/0/max_activation_range 'max_activation_range' should not be negative, setting to 512.",
            "core/invalid_value_worded Warning event_choices/1/min_activation_range 'min_activation_range' must be less than or equal to 'max_activation_range', swapping values.",
        ]
    );
}

/// The legacy `send_event` reader takes the times through whole ticks (truncated), each
/// rewritten time told as an information.
#[test]
fn the_legacy_send_event_reader_truncates_times_to_whole_ticks() {
    let json = r#"{"event_choices": [
        {"cooldown_time": 2.03, "cast_duration": 1.5, "sequence": [{"base_delay": 0.07}]}]}"#;
    let (goal, d) = at_version::<SendEvent>("minecraft:behavior.send_event", json, (1, 26, 50));
    let goal = goal.expect("a send_event");
    let choices = goal.event_choices.as_ref().unwrap();
    assert_eq!(choices[0].cooldown_time(), 40.0_f32 / 20.0);
    assert_eq!(choices[0].cast_duration(), 1.5);
    assert_eq!(
        choices[0].sequence.as_ref().unwrap()[0].base_delay(),
        1.0_f32 / 20.0
    );
    assert_finding(
        &d,
        "core/value_rewritten",
        "event_choices/0/cooldown_time",
        Severity::Info,
    );
    assert_finding(
        &d,
        "core/value_rewritten",
        "event_choices/0/sequence/0/base_delay",
        Severity::Info,
    );
}

/// The vanilla evoker of the 1.21.50 pack (format 1.26.0) converts its `send_event` without a
/// warning.
#[test]
fn the_vanilla_1_26_0_evoker_s_send_event_converts_without_a_warning() {
    let (entity, found) = stable(&vanilla("evocation_illager_1_26_0.json"), &cx());
    assert!(codes(&found, Severity::Warning).is_empty(), "{found:#?}");
    let mut sections = std::iter::once(&entity.components)
        .chain(entity.component_groups.values().map(|g| &g.components));
    let send = sections
        .find_map(|map| map.get::<SendEvent>())
        .expect("a typed send_event");
    let choice = &send.event_choices.as_ref().unwrap()[0];
    assert_eq!(choice.cast_duration(), 3.0);
    assert_eq!(choice.start_sound_event(), "cast.spell");
}

/// In a lenient conversion a `material_type` that is no liquid material is told, the goal is
/// kept and the member reads as its default.
#[test]
fn a_swim_up_for_breath_material_that_is_no_liquid_takes_its_default() {
    let (g, d) = goal::<goal::SwimUpForBreath>(
        "minecraft:behavior.swim_up_for_breath",
        r#"{"material_type": "mud", "search_height": 9}"#,
        ConvertMode::Lenient,
    );
    let g = g.unwrap_or_else(|| panic!("kept leniently: {d:?}"));
    assert_eq!(
        g.material_type(),
        goal::LiquidMaterial::Water,
        "the default"
    );
    assert_eq!(g.search_height(), 9, "the other members are read");
    let found: Vec<_> = d
        .iter()
        .filter(|f| {
            f.location
                .json_path
                .to_string()
                .starts_with("material_type")
        })
        .collect();
    assert_eq!(found.len(), 1, "{d:?}");
    assert_eq!(found[0].severity, Severity::Info);
    assert!(errors(&d).is_empty(), "{d:?}");
    // The reset member is not written back as the bad name.
    let written = bedrock_addon_json::to_text(&g).expect("writes");
    assert!(!written.contains("mud"), "{written}");
}

/// A member outside its schema bound resets to its default in the lenient conversion; the
/// typed bound is the crate's there, so it is an information.
#[test]
fn a_value_outside_its_bound_takes_its_default_in_the_lenient_conversion() {
    for (key, json, member) in OUT_OF_BOUNDS {
        let (value, d) = lenient(key, json);
        assert!(value.is_some(), "{key} {json}: kept leniently");
        assert_finding(&d, "core/invalid_value", member, Severity::Info);
        assert!(errors(&d).is_empty());
    }
    let (g, _) = goal::<goal::TransportItems>(
        "minecraft:behavior.transport_items",
        r#"{"max_stack_size": 65}"#,
        ConvertMode::Lenient,
    );
    assert_eq!(g.expect("kept").max_stack_size(), 64, "the default");
}

/// A goal trigger is `EventTrigger`; a legacy `condition` is kept in its `extra` and reported
/// (the typed trigger has no condition).
#[test]
fn a_legacy_trigger_condition_is_kept_and_reported() {
    let json =
        r#"{"on_start": {"event": "x:dig", "target": "self", "condition": "query.is_baby"}}"#;
    let (g, d) = goal::<goal::Dig>("minecraft:behavior.dig", json, ConvertMode::Lenient);
    let g = g.expect("kept");
    assert_finding(
        &d,
        "core/unrecognized_field",
        "on_start/condition",
        Severity::Warning,
    );
    let trigger = g.on_start.expect("on_start");
    assert_eq!(trigger.event.as_deref(), Some("x:dig"));
    assert!(
        trigger.extra.get("condition").is_some(),
        "kept for write-back"
    );
}

/// The legacy `condition` of a goal trigger stays in the trigger's `extra` as it was written;
/// the Molang walk reads a copy of it (`molang::read`, where a number beyond `f32` becomes the
/// largest finite float) and that copy is never written. So such a number is kept as written,
/// and the one finding is the unknown member's: nothing is clamped in the document, and there
/// is no clamp to report.
#[test]
fn a_legacy_trigger_condition_beyond_f32_is_kept_as_written() {
    let json = r#"{"on_start": {"event": "x:dig", "target": "self", "condition": 1e39}}"#;
    let (g, d) = goal::<goal::Dig>("minecraft:behavior.dig", json, ConvertMode::Lenient);
    let g = g.expect("kept");
    assert_eq!(d.iter().count(), 1, "{d:#?}");
    assert_finding(
        &d,
        "core/unrecognized_field",
        "on_start/condition",
        Severity::Warning,
    );
    let trigger = g.on_start.expect("on_start");
    let kept = trigger.extra.get("condition").expect("kept for write-back");
    assert_eq!(kept.as_f64(), Some(1e39));
}

/// The 1.26.40 split of `on_kill` from `on_attack`, the lenient conversion: on each of the five melee goals,
/// `on_kill` alone or with `on_attack` becomes `on_attack`; `on_attack` alone is kept.
#[test]
fn on_kill_folds_into_on_attack_on_the_five_melee_goals() {
    let cases = fixture("on_kill_overlap");
    let expected = [
        ("on_kill_only", Some("x:killed")),
        ("both", Some("x:killed")),
        ("on_attack_only", Some("x:hit")),
    ];
    for (case, on_attack) in expected {
        let json = &cases.iter().find(|(k, _)| k == case).expect("case").1;
        let k = "minecraft:behavior.melee_attack";
        let (g, d) = converted::<goal::MeleeAttack>(k, json);
        assert_eq!(
            (event(g.on_attack.as_ref()), event(g.on_kill.as_ref())),
            (on_attack, None),
            "{k} {case}"
        );
        assert!(d.is_empty(), "no diagnostic: {d:?}");
        let k = "minecraft:behavior.melee_box_attack";
        let (g, _) = converted::<goal::MeleeBoxAttack>(k, json);
        assert_eq!(
            (event(g.on_attack.as_ref()), event(g.on_kill.as_ref())),
            (on_attack, None),
            "{k} {case}"
        );
        let k = "minecraft:behavior.delayed_attack";
        let (g, _) = converted::<goal::DelayedAttack>(k, json);
        assert_eq!(
            (event(g.on_attack.as_ref()), event(g.on_kill.as_ref())),
            (on_attack, None),
            "{k} {case}"
        );
        let k = "minecraft:behavior.stomp_attack";
        let (g, _) = converted::<goal::StompAttack>(k, json);
        assert_eq!(
            (event(g.on_attack.as_ref()), event(g.on_kill.as_ref())),
            (on_attack, None),
            "{k} {case}"
        );
        let k = "minecraft:behavior.use_kinetic_weapon";
        let (g, _) = converted::<goal::UseKineticWeapon>(k, json);
        assert_eq!(
            (event(g.on_attack.as_ref()), event(g.on_kill.as_ref())),
            (on_attack, None),
            "{k} {case}"
        );
    }
}

const SHAPES: &str = "interval_shapes_before_1_26_40";
const RANGED: &str = "minecraft:behavior.ranged_attack";

/// `ranged_attack`'s `attack_interval_min` / `attack_interval_max` pair becomes a `{min, max}`
/// range.
#[test]
fn a_ranged_attack_interval_pair_becomes_a_min_max_range() {
    let (g, d) =
        converted::<goal::RangedAttack>(RANGED, &fixture_member(SHAPES, "ranged_attack_pair"));
    assert!(d.is_empty());
    let interval = g.attack_interval.expect("attack_interval");
    assert_eq!(
        (interval.min, interval.max, interval.form),
        (1.0, 3.0, RangeForm::MinMax)
    );
}

/// A pair with only `attack_interval_max` takes 0 as its min.
#[test]
fn a_ranged_attack_interval_max_alone_takes_0_as_its_min() {
    let (g, _) =
        converted::<goal::RangedAttack>(RANGED, &fixture_member(SHAPES, "ranged_attack_max_only"));
    assert_eq!(g.attack_interval(), (0.0, 4.0), "a missing half takes 0");
}

/// A scalar `attack_interval` stays a scalar range.
#[test]
fn a_scalar_ranged_attack_interval_stays_a_scalar_range() {
    let (g, d) =
        converted::<goal::RangedAttack>(RANGED, &fixture_member(SHAPES, "ranged_attack_scalar"));
    assert!(d.is_empty());
    let interval = g.attack_interval.expect("attack_interval");
    assert_eq!(
        (interval.min, interval.max, interval.form),
        (2.5, 2.5, RangeForm::Scalar)
    );
}

/// The pair wins over a scalar `attack_interval` written beside it, which is told as dropped.
#[test]
fn a_ranged_attack_interval_pair_wins_over_a_scalar() {
    let (g, d) = converted::<goal::RangedAttack>(
        RANGED,
        &fixture_member(SHAPES, "ranged_attack_pair_and_scalar"),
    );
    assert_eq!(g.attack_interval(), (1.0, 3.0), "the pair wins");
    assert_finding(&d, "core/dropped_field", "attack_interval", Severity::Info);
}

/// `beg.look_time` as an array becomes a `{min, max}` range.
#[test]
fn a_beg_look_time_array_becomes_a_min_max_range() {
    let (g, d) = converted::<goal::Beg>("minecraft:behavior.beg", &fixture_member(SHAPES, "beg"));
    assert!(d.is_empty());
    let look_time = g.look_time.expect("look_time");
    assert_eq!(
        (look_time.min, look_time.max, look_time.form),
        (2, 4, RangeForm::MinMax)
    );
}

/// `float_wander.float_duration` as an array becomes a `{min, max}` range.
#[test]
fn a_float_wander_duration_array_becomes_a_min_max_range() {
    let (g, d) = converted::<goal::FloatWander>(
        "minecraft:behavior.float_wander",
        &fixture_member(SHAPES, "float_wander"),
    );
    assert!(d.is_empty());
    let duration = g.float_duration.expect("float_duration");
    assert_eq!(
        (duration.min, duration.max, duration.form),
        (0.1, 0.35, RangeForm::MinMax)
    );
}

const RANGED_SHAPES: &str = "ranged_attack_radius";

/// `attack_radius_min` / `attack_radius` become `attack_range`, and `in_range_movement_mode` is
/// `hold_position`.
#[test]
fn a_ranged_attack_radius_becomes_attack_range_and_holds_position() {
    let (g, d) = converted::<goal::RangedAttack>(RANGED, &fixture_member(RANGED_SHAPES, "radius"));
    assert!(d.is_empty());
    assert_eq!(g.attack_range(), (4.0, 15.0));
    assert_eq!(g.attack_interval(), (1.0, 3.0));
    assert_eq!(
        g.in_range_movement_mode,
        Some(goal::InRangeMovementMode::HoldPosition)
    );
}

/// A movement mode written before 1.26.50 is not a member yet (`UnrecognizedField`).
#[test]
fn a_ranged_attack_movement_mode_before_1_26_50_is_an_unknown_member() {
    let (g, d) = converted::<goal::RangedAttack>(RANGED, &fixture_member(RANGED_SHAPES, "follow"));
    assert_eq!(g.attack_range(), (0.0, 10.0));
    assert_finding(
        &d,
        "core/unrecognized_field",
        "in_range_movement_mode",
        Severity::Info,
    );
    assert_eq!(
        g.in_range_movement_mode(),
        goal::InRangeMovementMode::HoldPosition
    );
}

/// A 1.26.40 document: the 1.26.40 struct reads the radius strictly, then the 1.26.50
/// conversion makes it `attack_range` and takes the old members.
#[test]
fn a_1_26_40_ranged_attack_radius_becomes_attack_range() {
    let (g, d) = at_version::<goal::RangedAttack>(
        RANGED,
        &fixture_member(RANGED_SHAPES, "radius"),
        (1, 26, 40),
    );
    assert!(d.is_empty(), "{d:?}");
    let g = g.expect("kept");
    assert_eq!(g.attack_range(), (4.0, 15.0));
    assert_eq!(g.attack_interval(), (1.0, 3.0));
    assert_eq!(
        g.in_range_movement_mode,
        Some(goal::InRangeMovementMode::HoldPosition)
    );
    assert!(
        d.unknown()
            .members_at(&bedrock_addon_json::JsonPath::new())
            .next()
            .is_none(),
        "the old members are taken"
    );
}

/// The 1.26.0 upgrade of the look-at goals: `min_look_time` / `max_look_time`
/// become `look_time`, a missing end 4.
#[test]
fn min_look_time_becomes_a_look_time_range() {
    let json = fixture_member("converted_members", "look_at_player_look_times");
    let (g, _) = converted::<goal::LookAtPlayer>("minecraft:behavior.look_at_player", &json);
    assert_eq!(g.look_time(), (3.0, 4.0));
}

/// `target_distance` is removed with `DroppedField` (the crate's text; an information: the
/// game drops it without a word), on each look-at goal.
#[test]
fn target_distance_is_dropped_with_an_information() {
    let json = fixture_member("converted_members", "look_at_player_look_times");
    let (_, d) = converted::<goal::LookAtPlayer>("minecraft:behavior.look_at_player", &json);
    assert!(
        d.unknown()
            .members_at(&bedrock_addon_json::JsonPath::new())
            .next()
            .is_none(),
        "target_distance is gone"
    );
    let dropped = finding(&d, "core/dropped_field_worded", "target_distance").expect("reported");
    assert_eq!(dropped.severity, Severity::Info);
    assert_eq!(
        dropped.code,
        core_codes::DROPPED_FIELD_WORDED
            .with(["`target_distance` was removed by the 1.26.0 upgrade"])
    );
    assert_eq!(d.len(), 1, "{d:?}");
    for key in [
        "minecraft:behavior.look_at_target",
        "minecraft:behavior.look_at_entity",
        "minecraft:behavior.look_at_trading_player",
    ] {
        let (value, d) = lenient(key, &json);
        assert!(value.is_some(), "{key}: {d:?}");
        assert_eq!(
            findings(&d),
            [(
                "core/dropped_field_worded",
                Severity::Info,
                "target_distance".to_owned()
            )],
            "{key}"
        );
    }
}

/// The 1.26.0 rename: `charge_speed_multiplier` is `charge_speed`
/// in an older document, renamed silently.
#[test]
fn charge_speed_multiplier_becomes_charge_speed_silently() {
    let old = fixture_member("converted_members", "aquatic_charge_old_name");
    let (g, d) =
        converted::<goal::AquaticChargeAttack>("minecraft:behavior.aquatic_charge_attack", &old);
    assert!(d.is_empty(), "the conversion renames silently: {d:?}");
    assert_eq!(g.charge_speed(), 0.5);
}

/// The 1.21.90 enderman renames: the renamed enderman goals with the values
/// the step writes (the 26-block list included) read as `place_block` and `take_block`.
#[test]
fn the_renamed_enderman_goals_read_as_place_block_and_take_block() {
    const NAME: &str = "enderman_renames";
    let (place, d) = converted::<goal::PlaceBlock>(
        "minecraft:behavior.place_block",
        &fixture_member(NAME, "minecraft:behavior.place_block"),
    );
    assert!(d.is_empty(), "{d:?}");
    assert_eq!(place.xz_range(), (-1, 1));
    assert_eq!(place.y_range(), (0, 2));
    assert_eq!(place.chance(), 0.0005);

    let (take, d) = converted::<goal::TakeBlock>(
        "minecraft:behavior.take_block",
        &fixture_member(NAME, "minecraft:behavior.take_block"),
    );
    assert!(d.is_empty(), "{d:?}");
    assert_eq!(take.blocks.as_ref().map(Vec::len), Some(26));
    assert_eq!(take.y_range(), (0, 3));
    assert!(!take.requires_line_of_sight());
}

/// The 1.26.10 `follow_target_leader` rename: the renamed goal with both inserted
/// defaults reads as `follow_target_leader`.
#[test]
fn follow_target_leader_reads_its_inserted_defaults() {
    let json = fixture_member("converted_members", "follow_target_leader");
    let (g, d) =
        converted::<goal::FollowTargetLeader>("minecraft:behavior.follow_target_leader", &json);
    assert!(d.is_empty(), "{d:?}");
    assert_eq!(g.search_cooldown(), 1);
    assert!(g.leader_filters.is_some());
}

/// What the entity chain's upgrade steps write into a goal reads as the typed goal with no
/// finding (the steps themselves are tested with the document).
#[test]
fn the_goals_the_upgrade_steps_write_read_without_a_finding() {
    let outputs = fixture("step_outputs");
    assert_eq!(outputs.len(), 19);
    for (name, json) in &outputs {
        let key = name.rsplit(' ').next().expect("a key");
        let (value, d) = lenient(key, json);
        assert!(value.is_some(), "{name}: kept");
        if name.starts_with("set_persistent ") {
            // The 1.16.0 step writes `set_persistent` into `melee_attack`, whose typed struct
            // (`MeleeAttackBase`) has no such member: kept and reported.
            assert_finding(
                &d,
                "core/unrecognized_field",
                "set_persistent",
                Severity::Warning,
            );
            assert_eq!(d.len(), 1, "{name}: {d:?}");
        } else {
            assert!(d.is_empty(), "{name}: {d:?}");
        }
    }
}

/// The legacy `{range_min, range_max}` spelling of `attack_interval` is read, and written in
/// the typed one.
#[test]
fn a_legacy_attack_interval_spelling_becomes_a_min_max_range() {
    let json = fixture_member(
        "step_outputs",
        "range_min_and_range_max minecraft:behavior.nearest_attackable_target",
    );
    let (g, _) = converted::<goal::NearestAttackableTarget>(
        "minecraft:behavior.nearest_attackable_target",
        &json,
    );
    let interval = g.attack_interval.expect("attack_interval");
    assert_eq!(
        (interval.min, interval.max, interval.form),
        (2.0, 10.0, RangeForm::MinMax)
    );
}

/// A lone `attack_interval` number is both ends.
#[test]
fn a_lone_attack_interval_number_is_both_ends() {
    let json = fixture_member(
        "step_outputs",
        "lone_interval minecraft:behavior.nearest_attackable_target",
    );
    let (g, _) = converted::<goal::NearestAttackableTarget>(
        "minecraft:behavior.nearest_attackable_target",
        &json,
    );
    assert_eq!(
        g.attack_interval(),
        (10.0, 10.0),
        "a lone number is both ends"
    );
}

/// The potions the step writes into `drink_potion` read with their ids.
#[test]
fn drink_potion_reads_the_potions_the_step_writes() {
    let json = fixture_member("step_outputs", "potions minecraft:behavior.drink_potion");
    let (g, _) = converted::<goal::DrinkPotion>("minecraft:behavior.drink_potion", &json);
    assert_eq!(g.speed_modifier(), -0.25);
    let potions = g.potions.expect("potions");
    let ids: Vec<i32> = potions.iter().map(goal::Potion::id).collect();
    assert_eq!(ids, [19, 12, 21, 14]);
}

/// The 1.13.0 step of the pushable triggers: the iron golem's `target_when_pushed` as
/// the 1.13.0 step writes it, with vanilla's `minecraft:filters` / `minecraft:all_of` key
/// quirk: the descriptor's quirk key is an unknown member, kept and reported.
#[test]
fn target_when_pushed_keeps_the_filter_quirk_keys_as_unknown_members() {
    let json = r#"{"priority": 1, "percent_chance": 5.0, "entity_types": [{"minecraft:filters": {"minecraft:all_of": [
        {"test": "is_family", "subject": "other", "value": "monster"},
        {"test": "is_family", "subject": "other", "operator": "!=", "value": "creeper"}]}}]}"#;
    let (g, d) = converted::<goal::TargetWhenPushed>("minecraft:behavior.target_when_pushed", json);
    assert_finding(
        &d,
        "core/unrecognized_field",
        "entity_types/0/minecraft:filters",
        Severity::Warning,
    );
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!(g.percent_chance(), 5.0);
    assert!(g.entity_types.is_some(), "entity_types");
    let first = bedrock_addon_json::JsonPath::of_keys(["entity_types"]).index(0);
    assert!(d.unknown().get(&first, "minecraft:filters").is_some());
}

/// The 1.16.0 component rewrites: `drop_item_for.target_range` `[6, 6, 6]`
/// (from `max_dist: 6`) and `explore_outskirts.max_wait_time` 0.25 (from `wait_time: 5`
/// ticks) read as the typed goals.
#[test]
fn the_members_the_1_16_0_step_rewrites_read_as_typed_goals() {
    let (g, d) = converted::<goal::DropItemFor>(
        "minecraft:behavior.drop_item_for",
        r#"{"priority": 1, "target_range": [6, 6, 6]}"#,
    );
    assert!(d.is_empty(), "{d:?}");
    assert_eq!(g.target_range(), [6.0, 6.0, 6.0]);
    let (g, d) = converted::<goal::ExploreOutskirts>(
        "minecraft:behavior.explore_outskirts",
        r#"{"max_wait_time": 0.25}"#,
    );
    assert!(d.is_empty(), "{d:?}");
    assert_eq!(g.max_wait_time(), 0.25);
}

/// A failing value inside a list takes its default by itself; its neighbours are kept.
#[test]
fn a_failing_value_in_a_list_takes_its_default_alone() {
    let (g, d) = goal::<goal::DrinkPotion>(
        "minecraft:behavior.drink_potion",
        r#"{"potions": [{"id": 3, "chance": "x"}, {"id": 21}]}"#,
        ConvertMode::Lenient,
    );
    let potions = g.expect("kept").potions.expect("potions kept");
    assert_eq!(potions.len(), 2);
    assert_eq!(
        potions[0].chance(),
        1.0,
        "the failing member takes its default"
    );
    assert_eq!(potions[0].id(), 3);
    assert_eq!(potions[1].id(), 21);
    assert_finding(&d, "core/invalid_value", "potions/0/chance", Severity::Info);
}

/// An `id` that does not read is −1: the legacy reader drops the potion with its content-log
/// error, a kept error.
#[test]
fn a_potion_without_a_valid_id_is_dropped_with_a_kept_error() {
    let (g, d) = goal::<goal::DrinkPotion>(
        "minecraft:behavior.drink_potion",
        r#"{"potions": [{"id": "x", "chance": 0.5}, {"id": 21}]}"#,
        ConvertMode::Lenient,
    );
    let potions = g.expect("kept").potions.expect("potions kept");
    assert_eq!(potions.len(), 1);
    assert_eq!(potions[0].id(), 21);
    assert!(
        d.iter().any(|f| f.kept
            && f.severity == Severity::Error
            && f.location.json_path.to_string() == "potions/0"
            && f.code
                == core_codes::INVALID_VALUE_WORDED
                    .with(["Drinkable potions must specify a valid potion id"])),
        "{d:?}"
    );
}

/// When `leader_filters` is present and does not read, the legacy goal reader logs its warning
/// and returns: the members it reads after `leader_filters` (of this goal, `search_cooldown`)
/// keep their defaults; those read before (`speed_multiplier`, `within_radius`,
/// `follow_distance`) are read.
#[test]
fn a_bad_leader_filters_ends_the_legacy_read_of_follow_target_leader() {
    let (g, d) = goal::<goal::FollowTargetLeader>(
        "minecraft:behavior.follow_target_leader",
        r#"{"priority": 2, "speed_multiplier": 1.5, "within_radius": 9, "follow_distance": 4, "leader_filters": {"test": 5}, "search_cooldown": 40}"#,
        ConvertMode::Lenient,
    );
    let g = g.expect("kept");
    assert_eq!(
        g.search_cooldown, None,
        "read after leader_filters: its default"
    );
    assert!(
        g.speed_multiplier.is_some() && g.within_radius.is_some() && g.follow_distance.is_some()
    );
    let at_filters: Vec<_> = d
        .iter()
        .filter(|f| f.location.json_path.to_string() == "leader_filters")
        .collect();
    assert_eq!(at_filters.len(), 1, "{d:?}");
    assert_eq!(at_filters[0].severity, Severity::Warning);
    assert_eq!(
        at_filters[0].code,
        core_codes::INVALID_VALUE_WORDED.with([
            "'minecraft:follow_target_leader' | 'leader_filters' must specify filters to identify leader to follow."
        ])
    );
}

/// The `search_cooldown` the legacy reader never reaches after a failed `leader_filters` is
/// told as dropped (an information: the game is silent), so the author's value is not lost
/// without a word; an absent one is not told.
#[test]
fn the_search_cooldown_a_bad_leader_filters_leaves_unread_is_told_as_dropped() {
    let (_, d) = goal::<goal::FollowTargetLeader>(
        "minecraft:behavior.follow_target_leader",
        r#"{"priority": 2, "leader_filters": {"test": 5}, "search_cooldown": 40}"#,
        ConvertMode::Lenient,
    );
    let at: Vec<_> = d
        .iter()
        .filter(|f| f.location.json_path.to_string() == "search_cooldown")
        .map(|f| (f.code.id(), f.severity))
        .collect();
    assert_eq!(at, [("core/dropped_field", Severity::Info)], "{d:?}");
    let (_, d) = goal::<goal::FollowTargetLeader>(
        "minecraft:behavior.follow_target_leader",
        r#"{"priority": 2, "leader_filters": {"test": 5}}"#,
        ConvertMode::Lenient,
    );
    assert!(
        d.iter()
            .all(|f| f.location.json_path.to_string() != "search_cooldown"),
        "{d:?}"
    );
}

/// Below `pickup_items`' typed version the conversion tells `stop_if_holding_item` as an
/// unknown member, an information: the hand-written legacy reader passes the member over.
#[test]
fn stop_if_holding_item_below_the_typed_version_is_an_unknown_member() {
    let (_, d) = at_version::<goal::PickupItems>(
        "minecraft:behavior.pickup_items",
        r#"{"priority": 2, "stop_if_holding_item": true}"#,
        (1, 26, 10),
    );
    assert_finding(
        &d,
        "core/unrecognized_field",
        "stop_if_holding_item",
        Severity::Info,
    );
}
