//! The references of an entity to itself (`src/references.rs`): a trigger on the entity itself
//! names one of its events, a `set_property` key one of its properties, an entry of
//! `scripts.animate` one of its animations, and the filter of a trigger in a component the game
//! reads at run time uses tests and members the game knows.

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Kind, Phase, Severity};

use crate::common::{cx, stable};

/// The kinds of a reference finding: a name that resolves to nothing, one that resolves to the
/// wrong thing, and a cycle.
const REFERENCE_KINDS: [Kind; 3] = [
    Kind::UnresolvedReference,
    Kind::InvalidReference,
    Kind::Cycle,
];

/// What a finding says: code, severity, JSON path.
type Told = (&'static str, Severity, String);

fn told(finding: &Diagnostic) -> Told {
    (
        finding.code.id(),
        finding.severity,
        finding.location.json_path.to_string(),
    )
}

/// An entity document of format `version` named `demo:pet` whose `components` hold
/// `components` (JSON members) and whose payload has the further members `more` (JSON members,
/// each starting with a comma, or empty).
fn entity_with(version: &str, components: &str, more: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:entity": {{"description": {{"identifier": "demo:pet"}}, "components": {{{components}}}{more}}}}}"#
    )
}

/// The entity `demo:pet` in the newest format with `components`.
fn pet(components: &str) -> String {
    entity_with("1.26.50", components, "")
}

/// Every finding of the load of the entity `text`; panics when it is refused.
fn load(text: &str) -> Diagnostics {
    stable(text, &cx()).1
}

/// The reference findings of the load of the entity `text`.
fn references(text: &str) -> Vec<Told> {
    load(text)
        .iter()
        .filter(|finding| REFERENCE_KINDS.contains(&finding.code.kind()))
        .map(told)
        .collect()
}

/// A reference of the entity to itself that names nothing: the game's own packs fire events
/// their definitions lack and the game runs them, so the finding is an information.
fn info(path: &str) -> Told {
    (
        "core/unresolved_reference",
        Severity::Info,
        format!("minecraft:entity/{path}"),
    )
}

/// The game's "Filter test not found": a kept error, the test evaluates false.
fn filter_test_not_found(path: &str) -> Told {
    (
        "core/filter_test_not_found",
        Severity::Error,
        format!("minecraft:entity/{path}"),
    )
}

// ---- triggers ------------------------------------------------------------------------------

/// A trigger whose target is the entity itself (`self`, or no target) names one of the
/// entity's own events. In an event node the trigger is a name or an object.
#[test]
fn an_event_node_s_trigger_on_self_naming_no_event_of_the_entity_is_an_information() {
    let text = entity_with(
        "1.26.50",
        "",
        r#", "events": {
            "demo:a": {"trigger": "demo:b"},
            "demo:b": {"sequence": [{"trigger": "demo:none1"}, {"trigger": {"event": "demo:none2", "target": "self"}}, {"trigger": {"event": "demo:none3"}}, {"trigger": {"event": "demo:a"}}]},
            "demo:c": {"randomize": [{"weight": 1, "trigger": {"event": "demo:none4", "target": "other"}}]}
        }"#,
    );
    assert_eq!(
        references(&text),
        [
            info("events/demo:b/sequence/0/trigger"),
            info("events/demo:b/sequence/1/trigger/event"),
            info("events/demo:b/sequence/2/trigger/event"),
        ]
    );
}

/// In components: a typed goal's trigger, the trigger of a component the game reads at run
/// time, one in a component group, and a list of triggers.
#[test]
fn a_component_s_trigger_on_self_naming_no_event_of_the_entity_is_an_information() {
    let text = entity_with(
        "1.26.50",
        r#"
        "minecraft:behavior.eat_block": {"priority": 1, "on_eat": {"event": "demo:none1", "target": "self"}},
        "minecraft:timer": {"time": 1, "time_down_event": {"event": "demo:none2"}},
        "minecraft:on_death": {"event": "demo:known", "target": "self"},
        "minecraft:on_hurt": {"event": "demo:none3", "target": "other"},
        "minecraft:behavior.go_home": {"priority": 1, "on_home": [{"event": "demo:known"}, {"event": "demo:none4", "target": "self"}]},
        "minecraft:damage_sensor": {"triggers": [{"on_damage": {"event": "demo:none5", "filters": {"test": "is_family", "value": "x"}}, "deals_damage": "no"}]},
        "minecraft:looked_at": {"looked_at_event": {"event": "demo:none7", "filter": "self"}, "search_radius": 3}"#,
        r#", "component_groups": {"g": {"minecraft:on_target_acquired": {"event": "demo:none6"}}},
            "events": {"demo:known": {}}"#,
    );
    let c = "components/minecraft:";
    assert_eq!(
        references(&text),
        [
            info(&format!("{c}behavior.eat_block/on_eat/event")),
            info(&format!("{c}timer/time_down_event/event")),
            info(&format!("{c}behavior.go_home/on_home/1/event")),
            info(&format!("{c}damage_sensor/triggers/0/on_damage/event")),
            info(&format!("{c}looked_at/looked_at_event/event")),
            info("component_groups/g/minecraft:on_target_acquired/event"),
        ]
    );
}

/// The triggers a component writes as a bare event name.
#[test]
fn a_component_s_trigger_written_as_a_bare_name_naming_no_event_of_the_entity_is_an_information() {
    let text = entity_with(
        "1.26.50",
        r#"
        "minecraft:rideable": {"seat_count": 1, "seats": {"position": [0, 1, 0]}, "on_rider_enter_event": "demo:none1", "on_rider_exit_event": "demo:known"},
        "minecraft:entity_sensor": {"subsensors": [{"event": "demo:none2", "range": [1, 1]}, {"event": "demo:known"}]},
        "minecraft:block_sensor": {"sensor_radius": 16, "on_break": [{"block_list": ["minecraft:stone"], "on_block_broken": "demo:none3"}]}"#,
        r#", "events": {"demo:known": {}}"#,
    );
    let c = "components/minecraft:";
    assert_eq!(
        references(&text),
        [
            info(&format!("{c}rideable/on_rider_enter_event")),
            info(&format!("{c}entity_sensor/subsensors/0/event")),
            info(&format!("{c}block_sensor/on_break/0/on_block_broken")),
        ]
    );
}

/// `minecraft:breedable.breeds_with` holds one trigger per mate in the newest format
/// (`{"<mate>": {event, target}}`); the game's own files write `target: baby` (the newborn's
/// event), `target: self` (frog, sniffer, turtle) or no target. A trigger on the entity itself
/// naming no event of it is told; one on the baby is the baby's.
#[test]
fn a_mate_s_breed_event_on_self_naming_no_event_of_the_entity_is_an_information() {
    let text = entity_with(
        "1.26.50",
        r#""minecraft:breedable": {"breeds_with": {
            "demo:a": {"event": "demo:none1", "target": "self"},
            "demo:b": {"event": "demo:none2"},
            "demo:c": {"event": "demo:none3", "target": "baby"},
            "demo:d": {"event": "demo:known", "target": "self"}}}"#,
        r#", "events": {"demo:known": {}}"#,
    );
    let at = "components/minecraft:breedable/breeds_with";
    assert_eq!(
        references(&text),
        [
            info(&format!("{at}/demo:a/event")),
            info(&format!("{at}/demo:b/event")),
        ]
    );
}

/// An older file's list of `{mate_type, baby_type, breed_event}`, and its single object, are
/// converted to the newest format's map and checked there; the finding is told at the member
/// the file has.
#[test]
fn an_older_breed_event_on_self_naming_no_event_is_told_at_the_member_of_the_file() {
    let at = "components/minecraft:breedable/breeds_with";
    for (breeds_with, member) in [
        (
            r#"[{"mate_type": "demo:a", "baby_type": "demo:pet", "breed_event": {"event": "demo:none1", "target": "self"}},
            {"mate_type": "demo:c", "baby_type": "demo:pet", "breed_event": {"event": "demo:none3", "target": "baby"}}]"#,
            "0/breed_event",
        ),
        (
            r#"{"mate_type": "demo:a", "baby_type": "demo:pet", "breed_event": {"event": "demo:none1", "target": "self"}}"#,
            "breed_event",
        ),
    ] {
        let text = entity_with(
            "1.21.0",
            &format!(r#""minecraft:breedable": {{"breeds_with": {breeds_with}}}"#),
            r#", "events": {"demo:known": {}}"#,
        );
        assert_eq!(
            references(&text),
            [info(&format!("{at}/{member}/event"))],
            "{breeds_with}"
        );
    }
}

/// The triggers of `sittable`, `balloonable` and `ageable` that the schema lists and no file of
/// the game writes are triggers on the entity itself like the others.
#[test]
fn the_sit_balloon_and_growth_triggers_on_self_naming_no_event_are_an_information() {
    let text = entity_with(
        "1.26.50",
        r#"
        "minecraft:sittable": {"sit_event": {"event": "demo:none1"}, "stand_event": {"event": "demo:none2", "target": "self"}},
        "minecraft:balloonable": {"on_balloon": {"event": "demo:none3"}, "on_unballoon": {"event": "demo:known"}},
        "minecraft:ageable": {"duration": 1200, "grow_up": {"event": "demo:known"}, "on_pause_growth": {"event": "demo:none4"}, "on_reset_growth": {"event": "demo:none5", "target": "other"}}"#,
        r#", "events": {"demo:known": {}}"#,
    );
    let c = "components/minecraft:";
    let mut found = references(&text);
    found.sort();
    let mut expected = [
        info(&format!("{c}sittable/sit_event/event")),
        info(&format!("{c}sittable/stand_event/event")),
        info(&format!("{c}balloonable/on_balloon/event")),
        info(&format!("{c}ageable/on_pause_growth/event")),
    ];
    expected.sort();
    assert_eq!(found, expected);
}

// ---- properties ----------------------------------------------------------------------------

/// A `set_property` key names one of the entity's properties.
#[test]
fn a_set_property_key_naming_no_property_of_the_entity_is_an_information() {
    let text = r#"{"format_version": "1.26.50", "minecraft:entity": {"description": {"identifier": "demo:pet",
        "properties": {"demo:mood": {"type": "enum", "values": ["calm", "wild"], "default": "calm"}, "demo:age": {"type": "int", "range": [0, 5], "default": 0}}},
        "components": {},
        "events": {
            "demo:a": {"set_property": {"demo:mood": "wild", "demo:none1": 1}},
            "demo:b": {"sequence": [{"set_property": {"demo:age": 2}}, {"set_property": {"demo:none2": true}}]}
        }}}"#;
    assert_eq!(
        references(text),
        [
            info("events/demo:a/set_property/demo:none1"),
            info("events/demo:b/sequence/1/set_property/demo:none2"),
        ]
    );
}

// ---- scripts.animate -----------------------------------------------------------------------

/// An entry of `scripts.animate` names a key of the entity's own `animations`. A plain name is
/// looked up in lower case, as the game does; the key of a conditional entry as written.
#[test]
fn an_animate_entry_naming_no_animation_of_the_entity_is_an_information() {
    let text = r#"{"format_version": "1.26.50", "minecraft:entity": {"description": {"identifier": "demo:pet",
        "animations": {"walk": "animation.demo.walk", "look": "controller.animation.demo.look"},
        "scripts": {"animate": ["walk", "Walk", "none1", {"look": "query.is_moving"}, {"none2": "1"}, {"Look": "1"}]}},
        "components": {}}}"#;
    assert_eq!(
        references(text),
        [
            info("description/scripts/animate/2"),
            info("description/scripts/animate/4/none2"),
            info("description/scripts/animate/5/Look"),
        ]
    );
}

/// An entry behind entries the reader does not hold (one that is neither a string nor an
/// object, one with a condition that is no string): the index is the file's.
#[test]
fn an_animate_entry_behind_one_the_reader_drops_is_told_at_the_index_of_the_file() {
    let text = r#"{"format_version": "1.26.50", "minecraft:entity": {"description": {"identifier": "demo:pet",
        "animations": {"walk": "animation.demo.walk"},
        "scripts": {"animate": [7, "none1", {"walk": 3}, {"none2": "1"}]}},
        "components": {}}}"#;
    assert_eq!(
        references(text),
        [
            info("description/scripts/animate/1"),
            info("description/scripts/animate/3/none2"),
        ]
    );
}

// ---- filters -------------------------------------------------------------------------------

/// Unknown filter tests in the trigger of a component the game reads at run time
/// (`environment_sensor.triggers[].filters`, `damage_sensor.triggers[].on_damage.filters`) and
/// in a typed component (`on_hurt.filters`).
fn unknown_filter_tests() -> String {
    entity_with(
        "1.26.50",
        r#"
        "minecraft:environment_sensor": {"triggers": [
            {"filters": {"test": "no_such_test1", "value": 1}, "event": "demo:known"},
            {"filters": {"all_of": [{"test": "is_daytime", "value": true}, {"test": "no_such_test2"}]}, "event": "demo:known"}]},
        "minecraft:damage_sensor": {"triggers": [
            {"on_damage": {"filters": {"test": "no_such_test3"}, "event": "demo:known"}, "deals_damage": "no"},
            {"on_damage": {"filters": {"test": "no_such_test_c", "value": 1}}, "deals_damage": "no"}]},
        "minecraft:on_hurt": {"event": "demo:known", "filters": {"test": "no_such_test4"}}"#,
        r#", "events": {"demo:known": {}}"#,
    )
}

/// An unknown filter test in a sensor's trigger is told as it is in a typed component: a kept
/// error at the filter.
#[test]
fn an_unknown_filter_test_in_a_sensor_s_trigger_is_a_kept_error() {
    let c = "components/minecraft:";
    assert_eq!(
        references(&unknown_filter_tests()),
        [
            filter_test_not_found(&format!("{c}on_hurt/filters")),
            filter_test_not_found(&format!("{c}environment_sensor/triggers/0/filters")),
            filter_test_not_found(&format!(
                "{c}environment_sensor/triggers/1/filters/all_of/1"
            )),
            filter_test_not_found(&format!("{c}damage_sensor/triggers/0/on_damage/filters")),
            filter_test_not_found(&format!("{c}damage_sensor/triggers/1/on_damage/filters")),
        ]
    );
}

/// The finding is the game's "Filter test not found", with the name of the test.
#[test]
fn an_unknown_filter_test_in_a_sensor_s_trigger_carries_the_game_s_text_with_the_test_s_name() {
    let found = load(&unknown_filter_tests());
    let texts: Vec<String> = found
        .iter()
        .filter(|finding| {
            finding.code.id() == "core/filter_test_not_found"
                && finding.location.json_path.to_string()
                    == "minecraft:entity/components/minecraft:damage_sensor/triggers/0/on_damage/filters"
        })
        .map(|finding| finding.code.to_string())
        .collect();
    assert_eq!(texts, ["Filter test not found -> no_such_test3"]);
}

/// The unknown filter tests of the sensors are told in the phase the family tells a typed
/// component's filter (`on_hurt`) in.
#[test]
fn an_unknown_filter_test_in_a_sensor_s_trigger_is_told_in_the_phase_of_a_typed_component() {
    let found = load(&unknown_filter_tests());
    let phases: Vec<(String, Phase)> = found
        .iter()
        .filter(|finding| finding.code.id() == "core/filter_test_not_found")
        .map(|finding| (finding.location.json_path.to_string(), finding.phase))
        .collect();
    assert_eq!(phases.len(), 5, "{phases:?}");
    let typed = phases
        .iter()
        .find(|(path, _)| path == "minecraft:entity/components/minecraft:on_hurt/filters")
        .map(|(_, phase)| *phase)
        .expect("the typed component's finding");
    assert!(
        phases.iter().all(|(_, phase)| *phase == typed),
        "{phases:?}"
    );
}

/// The filter check in a sensor's trigger tells the unknown test names and nothing else: a
/// member of the older filter form the game still maps to a test (`other_with_families`, as
/// the game's own skeleton writes it) is none of this check's findings.
#[test]
fn an_older_filter_member_the_game_maps_to_a_test_in_a_sensor_s_trigger_is_not_told() {
    let text = pet(
        r#""minecraft:damage_sensor": {"triggers": [{"on_damage": {"filters": {"other_with_families": "lightning"}}, "deals_damage": "no"}]}"#,
    );
    let told: Vec<Told> = load(&text)
        .iter()
        .filter(|finding| finding.severity >= Severity::Warning)
        .map(told)
        .collect();
    assert_eq!(told, []);
}

/// A member of the older filter form that is none of the game's (a misspelt one) is the game's
/// "Invalid `EntityFilterGroup` member found", an error at the member, in a list and in a group
/// too; the members the game maps to tests and the keys of a group are not told, and the
/// members of a test object are another rule's.
#[test]
fn an_unknown_member_of_the_older_filter_form_in_a_sensor_s_trigger_is_an_error() {
    let text = entity_with(
        "1.26.50",
        r#"
        "minecraft:damage_sensor": {"triggers": [
            {"on_damage": {"filters": {"other_with_familys": "lightning", "with_damage_fatal": true}}, "deals_damage": "no"},
            {"on_damage": {"filters": {"all_of": [{"is_daytime": true}, {"is_daytim": true}], "any_of": {"without_item": "x", "whithout_item": "x"}}}, "deals_damage": "no"}]},
        "minecraft:environment_sensor": {"triggers": [
            {"filters": [{"is_underground": true}, {"is_undergrond": true}], "event": "demo:known"},
            {"filters": {"test": "is_daytime", "valeu": true}, "event": "demo:known"}]}"#,
        r#", "events": {"demo:known": {}}"#,
    );
    let unknown: Vec<(Told, String, Phase)> = load(&text)
        .iter()
        .filter(|finding| finding.code.id() == "entity_server/invalid_filter_member")
        .filter(|finding| finding.location.json_path.to_string().contains("/filters/"))
        .map(|finding| (told(finding), finding.code.to_string(), finding.phase))
        .collect();
    let c = "minecraft:entity/components/minecraft:";
    let invalid_member = |path: String, member: &str| {
        (
            ("entity_server/invalid_filter_member", Severity::Error, path),
            format!("Invalid EntityFilterGroup member found: {member}"),
            Phase::Parse,
        )
    };
    assert_eq!(
        unknown,
        [
            invalid_member(
                format!("{c}damage_sensor/triggers/0/on_damage/filters/other_with_familys"),
                "other_with_familys"
            ),
            invalid_member(
                format!("{c}damage_sensor/triggers/1/on_damage/filters/all_of/1/is_daytim"),
                "is_daytim"
            ),
            invalid_member(
                format!("{c}damage_sensor/triggers/1/on_damage/filters/any_of/whithout_item"),
                "whithout_item"
            ),
            invalid_member(
                format!("{c}environment_sensor/triggers/0/filters/1/is_undergrond"),
                "is_undergrond"
            ),
        ]
    );
}
