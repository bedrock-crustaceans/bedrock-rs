//! Parse: the AI goals. A goal row's strict read: the members and defaults of each goal, the
//! accepted shapes, and the input that drops the goal.

mod descriptor;
mod memory;

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Content;
use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_family_entity_server::goal::{self, FloatTempt, Panic, SendEvent, Tempt};

use crate::common::goal::{
    VANILLA_1_26_60_WITH_TYPED_GOALS, assert_finding, at_version, entity_with_components, errors,
    event, findings, fixture_member, goal, strict,
};
use crate::common::{codes, cx, stable, vanilla};

/// Every vanilla 1.26.60 file with these goals loads without a finding at warning level at a
/// goal and without an error, each goal read by its typed struct.
#[test]
fn the_vanilla_1_26_60_goals_load_typed_without_a_finding() {
    for name in VANILLA_1_26_60_WITH_TYPED_GOALS {
        let text = vanilla(&format!("{name}.json"));
        let (entity, found) = stable(&text, &cx());
        // The files' own references (an event naming a group the file lacks) are told; no
        // goal is.
        let at_goals: Vec<String> = found
            .iter()
            .filter(|f| f.severity >= Severity::Warning)
            .map(|f| f.location.json_path.to_string())
            .filter(|path| path.contains("behavior."))
            .collect();
        assert!(at_goals.is_empty(), "{name}: {found:#?}");
        assert!(
            codes(&found, Severity::Error).is_empty(),
            "{name}: {found:#?}"
        );
        let sections = std::iter::once(&entity.components)
            .chain(entity.component_groups.values().map(|g| &g.components));
        let mut typed = 0;
        for map in sections {
            typed += usize::from(map.get::<Panic>().is_some());
            typed += usize::from(map.get::<Tempt>().is_some());
        }
        assert!(typed > 0, "{name}: no typed panic or tempt");
    }
}

/// The fox's `tempt` (1.26.60) with its values, and the defaults of what it leaves out.
#[test]
fn the_fox_tempt_reads_its_members_and_defaults() {
    let (entity, _) = stable(&vanilla("fox.json"), &cx());
    let tempt = entity.components.get::<Tempt>().expect("a tempt");
    assert_eq!(tempt.priority(), 4);
    assert!((tempt.speed_multiplier() - 0.5).abs() < f32::EPSILON);
    assert!((tempt.within_radius() - 16.0).abs() < f32::EPSILON);
    assert!(tempt.can_get_scared());
    assert_eq!(tempt.items.as_ref().map(Vec::len), Some(2));
    assert!(!tempt.can_tempt_vertically());
    assert!(!tempt.can_tempt_while_ridden());
    assert_eq!(tempt.tempt_sound(), "undefined");
    assert_eq!(tempt.sound_interval(), (0.0, 0.0));
    assert_eq!(tempt.stop_distance(), None);
}

/// The typed defaults: an empty goal of each kind at 1.26.60.
#[test]
fn an_empty_1_26_60_goal_takes_the_typed_defaults() {
    let (panic, d) = at_version::<Panic>("minecraft:behavior.panic", "{}", (1, 26, 60));
    assert!(d.is_empty(), "{d:#?}");
    let panic = panic.expect("a panic");
    assert!((panic.speed_multiplier() - 1.0).abs() < f32::EPSILON);
    assert!(!panic.ignore_mob_damage() && !panic.prefer_water() && !panic.force());
    assert!(panic.damage_sources().is_empty());
    assert_eq!(panic.panic_sound(), "undefined");
    assert_eq!(panic.sound_interval(), (0.0, 0.0));
    let (float_tempt, d) =
        at_version::<FloatTempt>("minecraft:behavior.float_tempt", "{}", (1, 26, 60));
    assert!(d.is_empty(), "{d:#?}");
    assert_eq!(
        float_tempt.expect("a float_tempt").tempt_sound(),
        "undefined"
    );
    let json = r#"{"event_choices": [{"sequence": [{}]}]}"#;
    let (send, d) = at_version::<SendEvent>("minecraft:behavior.send_event", json, (1, 26, 60));
    assert!(d.is_empty(), "{d:#?}");
    let send = send.expect("a send_event");
    let choice = &send.event_choices.as_ref().unwrap()[0];
    assert!((choice.min_activation_range() - 1.0).abs() < f32::EPSILON);
    assert!((choice.max_activation_range() - 32.0).abs() < f32::EPSILON);
    assert!(
        choice.cooldown_time() == 0.0 && choice.cast_duration() == 0.0 && choice.weight() == 0.0
    );
    assert!(choice.look_at_target() && choice.do_casting());
    assert_eq!(choice.start_sound_event(), "");
    let stage = &choice.sequence.as_ref().unwrap()[0];
    assert_eq!(stage.base_delay(), 0.0);
    assert_eq!((stage.event(), stage.sound_event()), ("", ""));
}

/// At the typed version, for goals as for the components, a member of the wrong type refuses
/// the entity.
#[test]
fn a_1_26_60_goal_with_a_wrong_typed_member_is_refused() {
    let json = r#"{"speed_multiplier": "fast"}"#;
    let (goal, d) = at_version::<Panic>("minecraft:behavior.panic", json, (1, 26, 60));
    assert!(goal.is_none(), "{json}");
    let told: Vec<String> = errors(&d)
        .iter()
        .map(|f| format!("{} {:?} {}", f.code.id(), f.severity, f.location.json_path))
        .collect();
    assert_eq!(told, ["core/invalid_type Error speed_multiplier"], "{d:#?}");
}

/// At the typed version, for goals as for the components, an unknown member refuses the
/// entity.
#[test]
fn a_1_26_60_goal_with_an_unknown_member_is_refused() {
    let json = r#"{"made_up": 1}"#;
    let (goal, d) = at_version::<Panic>("minecraft:behavior.panic", json, (1, 26, 60));
    assert!(goal.is_none(), "{json}");
    let told: Vec<String> = errors(&d)
        .iter()
        .map(|f| format!("{} {:?} {}", f.code.id(), f.severity, f.location.json_path))
        .collect();
    assert_eq!(told, ["core/unrecognized_field Error made_up"], "{d:#?}");
}

/// At the typed version a goal member written as `null` is absent, with the information of a
/// member written back as its default.
#[test]
fn a_1_26_60_goal_member_written_null_is_absent() {
    let (goal, d) = at_version::<Panic>(
        "minecraft:behavior.panic",
        r#"{"speed_multiplier": null, "force": null}"#,
        (1, 26, 60),
    );
    let goal = goal.expect("a panic");
    assert_eq!(goal.speed_multiplier, None);
    assert!(errors(&d).is_empty(), "{d:#?}");
    assert_finding(
        &d,
        "core/value_rewritten",
        "speed_multiplier",
        Severity::Info,
    );
    assert_finding(&d, "core/value_rewritten", "force", Severity::Info);
}

/// The four keys are typed entries of the component map from 1.26.60 (they were dynamic rows
/// kept as JSON, `component/mod.rs` `keep_json`), and the typed table has them at 1.26.60.
#[test]
fn the_1_26_60_goal_keys_are_typed_entries() {
    use bedrock_addon_core::document::{Component, ComponentRef};
    use bedrock_addon_core::schema::GoalVisitor;
    use bedrock_addon_core::version::FormatVersion;
    use bedrock_addon_family_entity_server::component::EntityComponent;

    /// The typed version of each goal a visit hands.
    struct Typed(Vec<(&'static str, FormatVersion)>);

    impl GoalVisitor<EntityComponent> for Typed {
        fn goal<T>(&mut self, key: &'static str, typed: FormatVersion)
        where
            T: Component<Set = EntityComponent> + PartialEq + std::fmt::Debug,
        {
            self.0.push((key, typed));
        }
    }

    const KEYS: [&str; 4] = [
        "minecraft:behavior.panic",
        "minecraft:behavior.tempt",
        "minecraft:behavior.float_tempt",
        "minecraft:behavior.send_event",
    ];
    let members: Vec<String> = KEYS.iter().map(|key| format!(r#""{key}": {{}}"#)).collect();
    let outcome = entity_with_components(
        "1.26.60",
        &members.join(", "),
        &bedrock_addon_core::load::LoadContext::detached(),
    );
    let Some(bedrock_addon_core::versioning::Loaded::Stable(entity)) = outcome.value else {
        panic!("{:#?}", outcome.diagnostics);
    };
    let typed: Vec<&str> = entity
        .components
        .iter()
        .filter_map(|entry| match entry {
            ComponentRef::Typed { name, .. } => Some(name),
            _ => None,
        })
        .collect();
    let mut visited = Typed(Vec::new());
    goal::visit_goals(&mut visited);
    for key in KEYS {
        assert!(typed.contains(&key), "{key} is no typed entry: {typed:?}");
        let since = visited.0.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
        assert_eq!(since, Some(FormatVersion::new(1, 26, 60)), "{key}");
    }
    let (fox, _) = stable(&vanilla("fox.json"), &cx());
    let tempt = fox
        .components
        .iter()
        .find(|entry| matches!(entry, ComponentRef::Typed { name, .. } if *name == "minecraft:behavior.tempt"));
    assert!(tempt.is_some(), "the fox's tempt is no typed entry");
}

/// A goal written as `null` is absent (as a component is read), with the information of a
/// place the write-back changes.
#[test]
fn a_goal_written_null_is_absent_with_an_information() {
    for version in ["1.26.60", "1.26.40"] {
        let text = format!(
            r#"{{"format_version": "{version}", "minecraft:entity": {{"description": {{"identifier": "demo:x"}}, "components": {{"minecraft:behavior.panic": null, "minecraft:behavior.float": null}}}}}}"#
        );
        let (entity, found) = stable(&text, &cx());
        assert!(entity.components.get::<Panic>().is_none(), "{version}");
        let told: Vec<String> = found
            .iter()
            .filter(|f| f.location.json_path.to_string().contains("behavior."))
            .map(|f| format!("{:?} {} {}", f.severity, f.code.id(), f.location.json_path))
            .collect();
        assert_eq!(
            told,
            [
                "Info core/value_rewritten minecraft:entity/components/minecraft:behavior.panic",
                "Info core/value_rewritten minecraft:entity/components/minecraft:behavior.float",
            ],
            "{version}"
        );
    }
}

/// In a document at or above a goal's typed version, a member of the wrong JSON type
/// (including the integer-or-real distinction) is an `InvalidType` error that drops the goal.
#[test]
fn a_wrong_json_type_drops_the_goal_in_a_strict_parse() {
    for (key, json, member) in [
        (
            "minecraft:behavior.float",
            r#"{"sink_with_passengers": 1}"#,
            "sink_with_passengers",
        ),
        (
            "minecraft:behavior.random_stroll",
            r#"{"interval": 1.5}"#,
            "interval",
        ),
        (
            "minecraft:behavior.random_stroll",
            r#"{"interval": "120"}"#,
            "interval",
        ),
        (
            "minecraft:behavior.breed",
            r#"{"priority": "2"}"#,
            "priority",
        ),
        (
            "minecraft:behavior.mingle",
            r#"{"mingle_partner_type": 3}"#,
            "mingle_partner_type",
        ),
        (
            "minecraft:behavior.drop_item_for",
            r#"{"target_range": [1, 2]}"#,
            "target_range",
        ),
        (
            "minecraft:behavior.melee_attack",
            r#"{"priority": 2, "speed_multiplier": "fast", "track_target": true}"#,
            "speed_multiplier",
        ),
        (
            "minecraft:behavior.celebrate",
            r#"{"celebration_sound": 3}"#,
            "celebration_sound",
        ),
    ] {
        let (value, d) = strict(key, json);
        assert!(value.is_none(), "{key} {json}: dropped");
        assert_finding(&d, "core/invalid_type", member, Severity::Error);
    }
}

/// For the named members, a name outside a member's set is an `InvalidType` error at the name
/// that drops the goal.
#[test]
fn a_name_outside_its_set_drops_the_goal_in_a_strict_parse() {
    for (key, json, at) in [
        (
            "minecraft:behavior.move_to_poi",
            r#"{"poi_type": "kitchen"}"#,
            "poi_type",
        ),
        (
            "minecraft:behavior.avoid_block",
            r#"{"target_selection_method": "farthest"}"#,
            "target_selection_method",
        ),
        (
            "minecraft:behavior.play_dead",
            r#"{"damage_sources": ["fire", "boredom"]}"#,
            "damage_sources/1",
        ),
        (
            "minecraft:behavior.transport_items",
            r#"{"place_strategy": "anywhere"}"#,
            "place_strategy",
        ),
        (
            "minecraft:behavior.swim_up_for_breath",
            r#"{"material_type": "mud"}"#,
            "material_type",
        ),
        (
            "minecraft:memory_sensor.game_event",
            r#"{"sensor_entries": [{"event_type": "thunder"}]}"#,
            "sensor_entries/0/event_type",
        ),
    ] {
        let (value, d) = strict(key, json);
        assert!(value.is_none(), "{key} {json}: dropped");
        assert_eq!(
            findings(&d),
            [("core/invalid_type", Severity::Error, at.to_owned())],
            "{key} {json}"
        );
    }
}

/// A name of a member's set reads as its value.
#[test]
fn a_name_of_its_set_reads_as_its_value() {
    let (g, d) = goal::<goal::MoveToPoi>(
        "minecraft:behavior.move_to_poi",
        r#"{"poi_type": "jobsite"}"#,
        ConvertMode::Strict,
    );
    assert!(d.is_empty());
    assert_eq!(g.expect("kept").poi_type(), Some(goal::PoiType::Jobsite));
    let (g, d) = goal::<goal::Celebrate>(
        "minecraft:behavior.celebrate",
        r#"{"celebration_sound": "celebrate"}"#,
        ConvertMode::Strict,
    );
    assert!(d.is_empty());
    assert_eq!(g.expect("kept").celebration_sound(), "celebrate");
}

/// `move_to_liquid.material_type` is bound capitalised and written lower-case by vanilla's own
/// files: either case reads.
#[test]
fn move_to_liquid_material_reads_either_case() {
    for (text, material) in [
        ("any", goal::LiquidMaterial::Any),
        ("Water", goal::LiquidMaterial::Water),
        ("LAVA", goal::LiquidMaterial::Lava),
    ] {
        let json = format!(r#"{{"material_type": "{text}"}}"#);
        let (g, d) = goal::<goal::MoveToLiquid>(
            "minecraft:behavior.move_to_liquid",
            &json,
            ConvertMode::Strict,
        );
        assert!(d.is_empty(), "{text}: {d:?}");
        assert_eq!(g.expect("kept").material_type(), material);
    }
}

/// `swim_up_for_breath.material_type` defaults to water.
#[test]
fn swim_up_for_breath_material_defaults_to_water() {
    let (g, _) = goal::<goal::SwimUpForBreath>(
        "minecraft:behavior.swim_up_for_breath",
        "{}",
        ConvertMode::Strict,
    );
    assert_eq!(
        g.expect("kept").material_type(),
        goal::LiquidMaterial::Water
    );
}

/// For `ranged_attack.attack_range` the typed range binds `min` / `max` with no order
/// constraint and no swap, so a range written out of order is held as written, with no
/// finding.
#[test]
fn a_ranged_attack_range_written_out_of_order_is_held_as_written() {
    let (g, d) = goal::<goal::RangedAttack>(
        "minecraft:behavior.ranged_attack",
        r#"{"attack_range": {"min": 15, "max": 4}}"#,
        ConvertMode::Strict,
    );
    assert!(d.is_empty(), "{d:?}");
    assert_eq!(g.expect("kept").attack_range(), (15.0, 4.0));
}

/// `charge_held_item.items` is required and holds at least one item.
#[test]
fn charge_held_item_needs_at_least_one_item() {
    let key = "minecraft:behavior.charge_held_item";
    let (value, d) = strict(key, r#"{"priority": 3}"#);
    assert!(value.is_none());
    assert_finding(&d, "core/missing_required_field", "items", Severity::Error);
    let (value, d) = strict(key, r#"{"items": []}"#);
    assert!(value.is_none());
    assert_finding(&d, "core/invalid_value", "items", Severity::Error);
    let (value, d) = strict(key, r#"{"items": ["minecraft:fire_charge"]}"#);
    assert!(value.is_some() && d.is_empty(), "{d:?}");
}

/// A goal trigger written as a string is the event on self.
#[test]
fn a_goal_trigger_written_as_a_string_is_the_event_on_self() {
    let (g, d) = goal::<goal::Dig>(
        "minecraft:behavior.dig",
        r#"{"on_start": "x:dig"}"#,
        ConvertMode::Strict,
    );
    assert!(d.is_empty());
    assert!(g.expect("kept").on_start.expect("on_start").bare);
}

/// `entity_types` takes one descriptor or a list.
#[test]
fn entity_types_read_one_descriptor_written_as_an_object() {
    let key = "minecraft:behavior.avoid_mob_type";
    let one = r#"{"entity_types": {"filters": {"test": "is_family", "subject": "other", "value": "wolf"}, "max_dist": 6}}"#;
    let (g, d) = goal::<goal::AvoidMobType>(key, one, ConvertMode::Strict);
    assert!(d.is_empty(), "{d:?}");
    let types = g.expect("kept").entity_types.expect("entity_types");
    assert!(matches!(types, goal::EntityTypes::One(_)));
    assert_eq!(types.as_slice()[0].max_dist, Some(6.0));
}

/// A member of a descriptor that it does not define is kept and reported at its path.
#[test]
fn an_unknown_descriptor_member_is_kept_and_reported_at_its_path() {
    let key = "minecraft:behavior.avoid_mob_type";
    let list = r#"{"entity_types": [{"max_dist": 6}, {"max_flee": 3, "zzz": 1}]}"#;
    let (g, d) = goal::<goal::AvoidMobType>(key, list, ConvertMode::Strict);
    assert_finding(
        &d,
        "core/unrecognized_field",
        "entity_types/1/zzz",
        Severity::Warning,
    );
    let types = g.expect("kept").entity_types.expect("entity_types");
    assert_eq!(types.as_slice().len(), 2);
    let second = bedrock_addon_json::JsonPath::of_keys(["entity_types"]).index(1);
    assert!(d.unknown().get(&second, "zzz").is_some());
}

/// `swim_with_entity.entity_types` is `EntityTypes`: one descriptor or a list.
#[test]
fn swim_with_entity_takes_one_descriptor_or_a_list() {
    const KEY: &str = "minecraft:behavior.swim_with_entity";
    let (g, d) = goal::<goal::SwimWithEntity>(
        KEY,
        r#"{"entity_types": {"filters": {"test": "is_family", "subject": "other", "value": "player"}}}"#,
        ConvertMode::Strict,
    );
    assert!(d.is_empty(), "{d:?}");
    assert!(matches!(
        g.expect("kept").entity_types,
        Some(goal::EntityTypes::One(_))
    ));
    let (g, _) = goal::<goal::SwimWithEntity>(
        KEY,
        r#"{"entity_types": [{"max_dist": 4}]}"#,
        ConvertMode::Strict,
    );
    assert!(matches!(
        g.expect("kept").entity_types,
        Some(goal::EntityTypes::Many(_))
    ));
}

/// `avoid_block.target_selection_method` is the closed enum.
#[test]
fn avoid_block_reads_its_target_selection_method() {
    let (g, _) = goal::<goal::AvoidBlock>(
        "minecraft:behavior.avoid_block",
        r#"{"target_selection_method": "random"}"#,
        ConvertMode::Strict,
    );
    assert_eq!(
        g.expect("kept").target_selection_method(),
        goal::TargetSelectionMethod::Random
    );
}

/// A vector's object form may leave a coordinate out: it reads as 0.
#[test]
fn a_vector_object_reads_a_missing_coordinate_as_0() {
    let (g, _) = goal::<goal::OfferFlower>(
        "minecraft:behavior.offer_flower",
        r#"{"search_area": {"x": 6, "y": 2}}"#,
        ConvertMode::Strict,
    );
    assert_eq!(g.expect("kept").search_area(), [6.0, 2.0, 0.0]);
}

/// A vector of the wrong shape is refused (`InvalidType` at the member, the reader's message
/// not carried).
#[test]
fn a_vector_of_the_wrong_shape_is_refused() {
    const KEY: &str = "minecraft:behavior.drop_item_for";
    const LOOK: &str = "minecraft:memory_behavior.look_at_entity";
    let told = |key: &str, json: &str| -> Vec<String> {
        let (g, d) = strict(key, json);
        assert!(g.is_none(), "{key} {json}: refused");
        d.iter()
            .map(|d| {
                format!(
                    "{:?} {} {} {:?}",
                    d.severity,
                    d.location.json_path,
                    bedrock_addon_core::diagnostic::testing::shown(d),
                    d.detail
                )
            })
            .collect()
    };
    assert_eq!(
        told(KEY, r#"{"target_range": [1, 2]}"#),
        ["Error target_range core/invalid_type None"]
    );
    assert_eq!(
        told(KEY, r#"{"target_range": "far"}"#),
        ["Error target_range core/invalid_type None"]
    );
    assert_eq!(
        told(KEY, r#"{"target_range": {"x": "a"}}"#),
        ["Error target_range core/invalid_type None"]
    );
    assert_eq!(
        told(KEY, r#"{"target_range": [1, 2, 1e39]}"#),
        ["Error target_range core/invalid_type None"]
    );
    assert_eq!(
        told(
            LOOK,
            r#"{"look_distance": 1, "look_angle": [1, 2, 3], "target_entity": "t"}"#
        ),
        ["Error look_angle core/invalid_type None"]
    );
}

/// From 1.26.40 a melee goal's `on_attack` and `on_kill` are separate members.
#[test]
fn a_melee_goal_reads_on_attack_and_on_kill_as_separate_members() {
    let json = fixture_member("on_kill_overlap", "both");
    let (g, d) = goal::<goal::MeleeAttack>(
        "minecraft:behavior.melee_attack",
        &json,
        ConvertMode::Strict,
    );
    let g = g.expect("kept");
    assert!(d.is_empty());
    assert_eq!(
        (event(g.on_attack.as_ref()), event(g.on_kill.as_ref())),
        (Some("x:hit"), Some("x:killed"))
    );
}

/// `pickup_items.stop_if_holding_item`
/// (struct default `false`) reads as written.
#[test]
fn pickup_items_reads_stop_if_holding_item_and_defaults_it_to_false() {
    let json = fixture_member("converted_members", "pickup_items");
    let (g, d) = goal::<goal::PickupItems>(
        "minecraft:behavior.pickup_items",
        &json,
        ConvertMode::Strict,
    );
    let g = g.expect("kept");
    assert!(d.is_empty(), "{d:?}");
    assert_eq!(g.stop_if_holding_item, Some(false));
    assert!(!goal::PickupItems::default().stop_if_holding_item());
}

/// `DragonBase`: `active_speed` = 1 for both dragon goals that derive from it.
#[test]
fn dragon_goals_take_the_dragon_base_defaults() {
    let (g, _) = goal::<goal::DragonChargePlayer>(
        "minecraft:behavior.dragonchargeplayer",
        "{}",
        ConvertMode::Strict,
    );
    let g = g.expect("kept");
    assert_eq!(
        (g.active_speed(), g.flight_speed(), g.turn_speed()),
        (1.0, 0.6, 0.7)
    );
    let (g, _) = goal::<goal::DragonStrafePlayer>(
        "minecraft:behavior.dragonstrafeplayer",
        "{}",
        ConvertMode::Strict,
    );
    assert_eq!(g.expect("kept").active_speed(), 1.0);
}

/// `BaseMoveToGoal` / `BaseMoveToBlockGoal`: `speed_multiplier` = 1 and `search_count` = 10
/// for the goals deriving from them (1.26.51 headers). Three derived goals construct their
/// definition with values of their own, which the game's own 1.26.10 schema prints:
/// `harvest_farm_block` 0.5 and 0, `fertilize_farm_block` 0.5 and 9, `drop_item_for` 1 and 0.
#[test]
fn move_to_goals_take_the_base_defaults() {
    let (g, _) = goal::<goal::HarvestFarmBlock>(
        "minecraft:behavior.harvest_farm_block",
        "{}",
        ConvertMode::Strict,
    );
    let g = g.expect("kept");
    assert_eq!((g.speed_multiplier(), g.search_count()), (0.5, 0));
    let (g, _) = goal::<goal::FertilizeFarmBlock>(
        "minecraft:behavior.fertilize_farm_block",
        "{}",
        ConvertMode::Strict,
    );
    let g = g.expect("kept");
    assert_eq!((g.speed_multiplier(), g.search_count()), (0.5, 9));
    let (g, _) = goal::<goal::DropItemFor>(
        "minecraft:behavior.drop_item_for",
        "{}",
        ConvertMode::Strict,
    );
    let g = g.expect("kept");
    assert_eq!((g.speed_multiplier(), g.search_count()), (1.0, 0));
    // A derived goal whose schema prints the bases' values keeps them.
    let (g, _) = goal::<goal::InspectBookshelf>(
        "minecraft:behavior.inspect_bookshelf",
        "{}",
        ConvertMode::Strict,
    );
    let g = g.expect("kept");
    assert_eq!((g.speed_multiplier(), g.search_count()), (1.0, 10));
    // Not derived from the bases: the samples default stays.
    let (g, _) = goal::<goal::Work>("minecraft:behavior.work", "{}", ConvertMode::Strict);
    assert_eq!(g.expect("kept").speed_multiplier(), 0.5);
}

/// `behavior.move_outdoors` deprecates and re-binds `speed_multiplier` / `search_count`: the
/// goal's own binding replaces the base's, with its own defaults (0.5 and 10).
#[test]
fn move_outdoors_takes_its_own_defaults() {
    let (g, d) = goal::<goal::MoveOutdoors>(
        "minecraft:behavior.move_outdoors",
        "{}",
        ConvertMode::Strict,
    );
    assert!(d.is_empty(), "{d:?}");
    let g = g.expect("kept");
    assert_eq!((g.speed_multiplier(), g.search_count()), (0.5, 10));
}

/// The goals deriving from `nearest_attackable_target` read its `attack_interval` range.
#[test]
fn a_derived_target_goal_reads_an_attack_interval_range() {
    for key in [
        "minecraft:behavior.nearest_prioritized_attackable_target",
        "minecraft:behavior.defend_trusted_target",
    ] {
        let (g, d) = strict(key, r#"{"attack_interval": [2, 4]}"#);
        assert!(g.is_some() && d.is_empty(), "{key}: {d:?}");
    }
    let (g, _) = goal::<goal::NearestPrioritizedAttackableTarget>(
        "minecraft:behavior.nearest_prioritized_attackable_target",
        r#"{"attack_interval": [2, 4]}"#,
        ConvertMode::Strict,
    );
    assert_eq!(g.expect("kept").attack_interval(), (2.0, 4.0));
}

/// `memory_sensor.game_event` `event_type` is the closed `GameEventType`.
#[test]
fn game_event_sensor_reads_its_event_type() {
    let (g, d) = goal::<goal::MemorySensorGameEvent>(
        "minecraft:memory_sensor.game_event",
        r#"{"sensor_entries": [{"event_type": "instrument"}]}"#,
        ConvertMode::Strict,
    );
    assert!(d.is_empty(), "{d:?}");
    let entries = g.expect("kept").sensor_entries.expect("entries");
    assert_eq!(entries[0].event_type, Some(goal::GameEventType::Instrument));
}

/// The three timer goals read `trigger_on_end_when_interrupted` (default `true`, from 1.26.0 on,
/// no experiment) and write it back as read.
#[test]
fn timer_flags_read_trigger_on_end_when_interrupted() {
    for key in [
        "minecraft:behavior.timer_flag_1",
        "minecraft:behavior.timer_flag_2",
        "minecraft:behavior.timer_flag_3",
    ] {
        let goal = |member: &str| {
            format!(
                r#""{key}": {{"priority": 0, "duration_range": {{"min": 5.0, "max": 20.0}},
                    "on_end": {{"event": "minecraft:start_peeking"}}{member}}}"#
            )
        };
        let load = |member: &str| {
            let outcome = entity_with_components("1.26.10", &goal(member), &cx());
            assert!(
                codes(&outcome.diagnostics, Severity::Error).is_empty(),
                "{key}: {:#?}",
                outcome.diagnostics
            );
            let Some(bedrock_addon_core::versioning::Loaded::Stable(entity)) = outcome.value else {
                panic!("{key} is refused: {:#?}", outcome.diagnostics);
            };
            crate::common::json(&entity.to_json().expect("the entity writes"))
        };
        let member_of = |written: &bedrock_addon_json::Value| {
            written
                .as_object()
                .and_then(|o| o.get("minecraft:entity"))
                .and_then(bedrock_addon_json::Value::as_object)
                .and_then(|e| e.get("components"))
                .and_then(bedrock_addon_json::Value::as_object)
                .and_then(|c| c.get(key))
                .and_then(bedrock_addon_json::Value::as_object)
                .and_then(|g| g.get("trigger_on_end_when_interrupted"))
                .cloned()
        };
        assert_eq!(
            member_of(&load(r#", "trigger_on_end_when_interrupted": false"#)),
            Some(crate::common::json("false")),
            "{key}"
        );
        assert_eq!(
            member_of(&load("")),
            None,
            "{key} leaves an absent member absent"
        );
    }
}

/// Absent, `trigger_on_end_when_interrupted` is `true`: an interrupted goal fires `on_end`, as
/// before the member existed.
#[test]
fn timer_flag_without_trigger_on_end_when_interrupted_defaults_to_true() {
    let (timer, d) = at_version::<goal::TimerFlag1>(
        "minecraft:behavior.timer_flag_1",
        r#"{"priority": 0}"#,
        (1, 26, 10),
    );
    assert!(d.is_empty(), "{d:#?}");
    assert!(
        timer
            .expect("a timer_flag_1")
            .trigger_on_end_when_interrupted()
    );
}
