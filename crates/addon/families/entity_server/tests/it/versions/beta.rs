//! A `"beta"` document: when it loads, and what refuses it. The actor is the game's beta-load
//! test actor of 1.26.60 (`puv_beta/move_indoors_beta.json`, the `move_indoors` actor of its
//! test helper at `beta`).

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Content;
use bedrock_addon_core::versioning::Loaded;
use bedrock_addon_family_entity_server::Entity;
use bedrock_addon_family_entity_server::component::SphericalLookControl;

use crate::common::{codes, cx, doc, fixture, json, outcome, with_code};

fn beta_actor() -> String {
    fixture("puv_beta/move_indoors_beta.json")
}

/// `BetaActorJson_NonBasePackWithoutBetaApis_FailsToLoad`: refused, with exactly one entry.
#[test]
fn a_beta_actor_of_a_pack_without_beta_apis_is_refused_with_one_entry() {
    let refused = outcome(&beta_actor(), &cx());
    assert!(refused.value.is_none());
    let entries: Vec<_> = refused.diagnostics.iter().collect();
    assert_eq!(entries.len(), 1, "{entries:#?}");
    assert_eq!(entries[0].severity, Severity::Error);
    assert_eq!(entries[0].code.id(), "core/beta_format_version");
}

/// `BetaActorJson_BasePackWithoutBetaApis_Loads`, `…_BasePackWithBetaApis_Loads`,
/// `…_NonBasePackWithBetaApis_Loads`: the beta document loads as a beta entity.
#[test]
fn a_beta_actor_loads_for_a_base_game_pack_or_with_beta_apis() {
    for (base_game, beta_apis) in [(true, false), (true, true), (false, true)] {
        let mut context = cx();
        context.is_base_game_pack = base_game;
        context.beta_apis = beta_apis;
        let loaded = outcome(&beta_actor(), &context);
        let Some(Loaded::Beta(entity)) = loaded.value else {
            panic!(
                "base {base_game}, beta APIs {beta_apis}: {:#?}",
                loaded.diagnostics
            )
        };
        assert_eq!(
            entity.description.identifier.as_str(),
            "puv_beta_load_tests:test_actor"
        );
    }
}

/// The beta slice is registered with the strict error codes: an unknown member refuses a beta document, as it refuses a stable one.
#[test]
fn an_unknown_member_refuses_a_beta_document() {
    let mut context = cx();
    context.is_base_game_pack = true;
    let text = doc(
        "beta",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:apply_knockback_rules": {"presets": [{"horizontal_power": 0.4, "scale_previous_velocity": 1.0}]}}}"#,
    );
    let refused = crate::common::outcome(&text, &context);
    assert!(refused.value.is_none(), "{:#?}", refused.diagnostics);
    assert_eq!(
        codes(&refused.diagnostics, Severity::Error),
        ["core/unrecognized_field"]
    );
}

/// A beta file read on its own (`Content::parse`, which keeps only a stable entity) is refused
/// with "no parser available" for `beta`, told in its file, as every single-type read
/// refuses one.
#[test]
fn a_beta_file_read_on_its_own_is_refused_in_its_file() {
    use bedrock_addon_core::pack_identity::{PackPath, PackRef};

    let mut context = cx();
    context.is_base_game_pack = true;
    let path = PackPath::new("entities/test.json").unwrap();
    let text = doc(
        "beta",
        r#"{"description": {"identifier": "demo:x"}, "components": {}}"#,
    );
    let refused = <Entity as Content>::parse(&path, text.as_bytes(), &context).unwrap_err();
    let refusal = refused
        .diagnostics
        .iter()
        .find(|d| d.code.id() == "core/no_parser_for_version")
        .unwrap_or_else(|| panic!("{:#?}", refused.diagnostics));
    assert_eq!(
        refusal.code,
        bedrock_addon_core::diagnostic::codes::NO_PARSER_FOR_VERSION.with(["beta"]),
        "{refusal:?}"
    );
    assert_eq!(refusal.location.pack, Some(PackRef::app_data()));
    assert_eq!(refusal.location.path, Some(path));
}

/// `puv_load-2`: a `"beta"` actor whose component (named at run time by the test)
/// has an experimental member `flag`. No component of the shipped game has it: the test
/// registers its own. In the game without that registration, as in the crate, the component is
/// unknown to the strict beta slice, an error, and the actor is refused even from a base-game
/// pack; the "required experiment" text needs the test's component.
#[test]
fn the_engine_s_experimental_field_template_is_refused_for_its_unknown_component() {
    let text = fixture("engine/experimental_field.fmt.txt")
        .replacen("{}", "test:experimental_mob", 1)
        .replacen("{}", "test:experimental_component", 1);
    let mut base_game = cx();
    base_game.is_base_game_pack = true;
    let refused = outcome(&text, &base_game);
    assert!(refused.value.is_none(), "{:#?}", refused.diagnostics);
    assert!(
        refused
            .diagnostics
            .iter()
            .any(|d| d.code.id() == "core/unrecognized_component"
                && d.severity == Severity::Error
                && d.location.json_path.to_string()
                    == "minecraft:entity/components/test:experimental_component"),
        "{:#?}",
        refused.diagnostics
    );
}

/// The three components 1.26.70 binds only in its beta slice load in a `"beta"` document of a
/// base-game pack; the event `time_marker_sensor` triggers is linked, so a declared one resolves
/// and a missing one is told.
#[test]
fn the_beta_only_components_load_in_a_beta_document() {
    let mut base_game = cx();
    base_game.is_base_game_pack = true;
    let entity = |components: &str| {
        doc(
            "beta",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{{components}}},
                    "events": {{"minecraft:on_noon": {{}}}}}}"#
            ),
        )
    };
    let sensor = |event: &str| {
        format!(
            r#""minecraft:time_marker_sensor": {{"triggers": [{{"clock": "minecraft:day", "time_marker": "noon",
                "on_time_marker": {{"event": "{event}"}}}}]}}"#
        )
    };
    for components in [
        r#""minecraft:spherical_look_control": {"pitch_limits": {"min": -45, "max": 45}}"#
            .to_owned(),
        r#""minecraft:entity_rotation_always_follows_head": {}"#.to_owned(),
        sensor("minecraft:on_noon"),
    ] {
        let loaded = outcome(&entity(&components), &base_game);
        assert!(
            matches!(loaded.value, Some(Loaded::Beta(_))),
            "{components}: {:#?}",
            loaded.diagnostics
        );
        assert!(
            loaded.diagnostics.is_empty(),
            "{components}: {:#?}",
            loaded.diagnostics
        );
    }
    let loaded = outcome(&entity(&sensor("minecraft:on_midnight")), &base_game);
    assert!(matches!(loaded.value, Some(Loaded::Beta(_))));
    assert_eq!(
        codes(&loaded.diagnostics, Severity::Info),
        ["core/unresolved_reference"]
    );
}

/// A `"beta"` description reads `clear_behaviors_on_component_changes` (false when absent, as the
/// game's beta default) and writes it back.
#[test]
fn a_beta_actor_reads_clear_behaviors_on_component_changes() {
    let mut base_game = cx();
    base_game.is_base_game_pack = true;
    let entity = |member: &str| {
        doc(
            "beta",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"{member}}}, "components": {{}}}}"#
            ),
        )
    };
    let beta = |member: &str| {
        let loaded = outcome(&entity(member), &base_game);
        let Some(Loaded::Beta(beta)) = loaded.value else {
            panic!("{member}: {:#?}", loaded.diagnostics)
        };
        (beta, loaded.diagnostics)
    };
    let (read, found) = beta(r#", "clear_behaviors_on_component_changes": true"#);
    assert!(found.is_empty(), "{found:#?}");
    assert_eq!(
        read.0.description.clear_behaviors_on_component_changes,
        Some(true)
    );
    assert!(read.clears_behaviors_on_component_changes());
    let written = read.to_json().expect("the entity writes");
    assert!(
        written.contains("clear_behaviors_on_component_changes"),
        "{written}"
    );
    let (read, found) = beta("");
    assert!(found.is_empty(), "{found:#?}");
    assert_eq!(
        read.0.description.clear_behaviors_on_component_changes,
        None
    );
    assert!(!read.clears_behaviors_on_component_changes());
}

/// In a `"beta"` description a `clear_behaviors_on_component_changes` that is no bool refuses the
/// entity.
#[test]
fn a_beta_actor_with_a_non_bool_clear_behaviors_on_component_changes_is_refused() {
    let mut base_game = cx();
    base_game.is_base_game_pack = true;
    let text = doc(
        "beta",
        r#"{"description": {"identifier": "demo:x", "clear_behaviors_on_component_changes": "yes"}, "components": {}}"#,
    );
    let refused = outcome(&text, &base_game);
    assert!(refused.value.is_none(), "{:#?}", refused.diagnostics);
    let told = with_code(&refused.diagnostics, "core/invalid_type");
    assert_eq!(told.len(), 1, "{:#?}", refused.diagnostics);
    assert!(!told[0].kept && told[0].severity == Severity::Error);
    assert_eq!(
        told[0].location.json_path.to_string(),
        "minecraft:entity/description/clear_behaviors_on_component_changes"
    );
}

/// `spherical_look_control` reads the game's 60 for an absent `pitch_recovery_speed`, and the
/// beta components write back the members they were read with.
#[test]
fn the_beta_only_components_read_their_defaults_and_write_back() {
    let mut base_game = cx();
    base_game.is_base_game_pack = true;
    let components = r#""minecraft:spherical_look_control": {"reference_distance": 8.0, "pitch_limits": {"min": -45, "max": 45}},
        "minecraft:entity_rotation_always_follows_head": {},
        "minecraft:time_marker_sensor": {"triggers": [{"clock": "minecraft:day", "time_marker": "noon",
            "on_time_marker": {"event": "e"}}]}"#;
    let text = doc(
        "beta",
        &format!(
            r#"{{"description": {{"identifier": "demo:x"}}, "components": {{{components}}}, "events": {{"e": {{}}}}}}"#
        ),
    );
    let loaded = outcome(&text, &base_game);
    let Some(Loaded::Beta(beta)) = loaded.value else {
        panic!("{:#?}", loaded.diagnostics)
    };
    let look = beta
        .components
        .get::<SphericalLookControl>()
        .expect("the component is read");
    assert_eq!(
        (look.pitch_recovery_speed, look.pitch_recovery_speed()),
        (None, 60.0)
    );
    assert_eq!(look.reference_distance, Some(8.0));
    let written = beta.to_json().expect("the entity writes");
    assert_eq!(json(&written), json(&text));
}

/// A beta document's `spherical_look_control`, `entity_rotation_always_follows_head` and
/// `time_marker_sensor` refuse what the game's binding refuses: a speed outside 0 to 3600, a
/// `reference_distance` that is not above 0, a value of the wrong type, a member nothing binds
/// and a required member that is missing.
#[test]
fn the_beta_only_components_refuse_what_the_game_refuses() {
    let mut base_game = cx();
    base_game.is_base_game_pack = true;
    let entry = |members: &str| format!(r#"{{"triggers": [{{{members}}}]}}"#);
    for (key, value, code, tail) in [
        (
            "spherical_look_control",
            r#"{"pitch_recovery_speed": 3601}"#.to_owned(),
            "core/invalid_value",
            "pitch_recovery_speed",
        ),
        (
            "spherical_look_control",
            r#"{"pitch_recovery_speed": -1}"#.to_owned(),
            "core/invalid_value",
            "pitch_recovery_speed",
        ),
        (
            "spherical_look_control",
            r#"{"pitch_recovery_speed": "fast"}"#.to_owned(),
            "core/invalid_type",
            "pitch_recovery_speed",
        ),
        (
            "spherical_look_control",
            r#"{"reference_distance": 0}"#.to_owned(),
            "core/invalid_value",
            "reference_distance",
        ),
        (
            "spherical_look_control",
            r#"{"turn_speed": 1}"#.to_owned(),
            "core/unrecognized_field",
            "turn_speed",
        ),
        (
            "entity_rotation_always_follows_head",
            r#"{"speed": 1}"#.to_owned(),
            "core/unrecognized_field",
            "speed",
        ),
        (
            "time_marker_sensor",
            "{}".to_owned(),
            "core/missing_required_field",
            "triggers",
        ),
        (
            "time_marker_sensor",
            entry(r#""time_marker": "noon", "on_time_marker": {"event": "e"}"#),
            "core/missing_required_field",
            "clock",
        ),
        (
            "time_marker_sensor",
            entry(r#""clock": "minecraft:day", "on_time_marker": {"event": "e"}"#),
            "core/missing_required_field",
            "time_marker",
        ),
        (
            "time_marker_sensor",
            entry(r#""clock": "minecraft:day", "time_marker": "noon""#),
            "core/missing_required_field",
            "on_time_marker",
        ),
    ] {
        let text = doc(
            "beta",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{"minecraft:{key}": {value}}},
                    "events": {{"e": {{}}}}}}"#
            ),
        );
        let refused = outcome(&text, &base_game);
        assert!(
            refused.value.is_none(),
            "{key} {value}: {:#?}",
            refused.diagnostics
        );
        assert!(
            refused.diagnostics.iter().any(|d| d.code.id() == code
                && d.severity == Severity::Error
                && d.location.json_path.to_string().ends_with(tail)),
            "{key} {value}: no {code} at {tail}: {:#?}",
            refused.diagnostics
        );
    }
}

/// No stable document binds the three: in a 1.26.70 one each is an unknown component, which
/// refuses the entity, with the Beta APIs on and in a base-game pack alike.
#[test]
fn the_beta_only_components_are_unknown_in_a_stable_document() {
    let mut everything = cx();
    everything.beta_apis = true;
    everything.is_base_game_pack = true;
    for name in [
        "minecraft:spherical_look_control",
        "minecraft:entity_rotation_always_follows_head",
        "minecraft:time_marker_sensor",
    ] {
        let text = doc(
            "1.26.70",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{"{name}": {{}}}}}}"#
            ),
        );
        let refused = outcome(&text, &everything);
        assert!(
            refused.value.is_none(),
            "{name}: {:#?}",
            refused.diagnostics
        );
        let unknown: Vec<_> = refused
            .diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .map(|d| (d.code.id(), d.location.json_path.to_string()))
            .collect();
        assert_eq!(
            unknown,
            [(
                "core/unrecognized_component",
                format!("minecraft:entity/components/{name}")
            )],
            "{name}"
        );
    }
}
