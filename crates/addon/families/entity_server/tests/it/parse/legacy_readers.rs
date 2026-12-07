//! The legacy readers of components and goals below their typed version: the hand-written
//! readers that read the keys they know and say nothing, and the game's schema readers.

use bedrock_addon_core::diagnostic::Severity;

use crate::common::told::{has, has_none_dropped, has_not_dropped, rereads, told};
use crate::common::{doc, parse_findings};

/// Which legacy readers tell an unknown member. The
/// hand-written ones (every goal but `melee_attack`, `attack`, `projectile` and its `on_hit`
/// members) read the keys they know and say nothing; the schema readers (`rideable`,
/// `buoyant`, `melee_attack`, `instant_despawn`, …) say nothing below 1.15.0
/// (the schema is lenient for a document below 1.15.0) and log "child '<name>' not valid
/// here." from it. The silent ones are
/// informations; the logged ones stay warnings.
#[test]
fn a_legacy_reader_s_unknown_member_is_an_information_where_the_game_is_silent() {
    let entity = |version: &str, components: &str| {
        doc(
            version,
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{{components}}}}}"#
            ),
        )
    };
    for (version, components, at) in [
        (
            "1.16.0",
            r#""minecraft:behavior.leap_at_target": {"priority": 4, "target_dist": 0.4}"#,
            "minecraft:behavior.leap_at_target/target_dist",
        ),
        (
            "1.16.0",
            r#""minecraft:projectile": {"semi_random_diff_damage": true}"#,
            "minecraft:projectile/semi_random_diff_damage",
        ),
        (
            "1.14.0",
            r#""minecraft:rideable": {"seat_count": 1, "priority": 0}"#,
            "minecraft:rideable/priority",
        ),
        (
            "1.13.0",
            r#""minecraft:behavior.melee_attack": {"priority": 3, "set_persistent": true}"#,
            "minecraft:behavior.melee_attack/set_persistent",
        ),
    ] {
        let (told, _, loaded) = parse_findings(&entity(version, components));
        assert!(loaded, "{version} {components}: {told:#?}");
        let line = format!("Info core/unrecognized_field minecraft:entity/components/{at}");
        assert!(told.contains(&line), "{version} {components}: {told:#?}");
    }
    // From 1.15.0 the schema reader logs the member at error level and keeps the
    // component's defaults: a kept error with the game's text
    let (told, texts, loaded) = parse_findings(&entity(
        "1.16.0",
        r#""minecraft:rideable": {"seat_count": 1, "priority": 0}"#,
    ));
    assert!(loaded, "{told:#?}");
    assert!(
        told.contains(
            &"Error core/child_not_valid minecraft:entity/components/minecraft:rideable/priority"
                .to_owned()
        ),
        "{told:#?}"
    );
    assert!(
        texts.contains(&"child 'priority' not valid here.".to_owned()),
        "{texts:#?}"
    );
}

/// The hand-written legacy readers take a value outside the typed
/// bounds without a word (`probability` is read as a plain float): the crate's lenient bound
/// check is its own, an information. The value still takes its
/// default as before.
#[test]
fn a_legacy_reader_s_out_of_bounds_value_is_an_information() {
    for (components, at) in [
        (
            r#""minecraft:behavior.look_at_player": {"priority": 7, "probability": 8.0}"#,
            "minecraft:behavior.look_at_player/probability",
        ),
        // (The projectile's legacy spawn chances are read, not bounded.)
        // A schema reader (`ranged_attack`) has no bound either: its numeric nodes
        // carry no range text; vanilla's blaze writes 0.0.
        (
            r#""minecraft:behavior.ranged_attack": {"priority": 2, "charge_charged_trigger": 0.0}"#,
            "minecraft:behavior.ranged_attack/charge_charged_trigger",
        ),
    ] {
        let text = doc(
            "1.16.0",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{{components}}}}}"#
            ),
        );
        let (told, _, loaded) = parse_findings(&text);
        assert!(loaded, "{components}: {told:#?}");
        let line = format!("Info core/invalid_value minecraft:entity/components/{at}");
        assert!(told.contains(&line), "{components}: {told:#?}");
    }
}

/// The value texts the legacy goal reader writes to
/// the content log for a goal converted below its typed version; the caller
/// ignores the reader's result, so the
/// goal is kept every time. Level 3 lines are kept errors, level 2 lines warnings.
#[test]
fn the_legacy_goal_reader_tells_an_out_of_bound_value_with_the_game_s_text() {
    let found = |components: &str| {
        let text = doc(
            "1.16.0",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{{components}}}}}"#
            ),
        );
        crate::common::stable(&text, &crate::common::cx()).1
    };
    let told = |d: &bedrock_addon_core::diagnostic::Diagnostics, end: &str, text: &str| {
        d.iter()
            .find(|f| f.location.json_path.to_string().ends_with(end) && f.code.to_string() == text)
            .map(|f| (f.severity, f.kept))
    };
    // Level 3: a negative chance is 0.
    let d =
        found(r#""minecraft:behavior.float": {"priority": 0, "chance_per_tick_to_float": -0.5}"#);
    assert_eq!(
        told(
            &d,
            "minecraft:behavior.float/chance_per_tick_to_float",
            "behavior.float - chance_per_tick_to_float value should be `0.0 <= value <= 1.0`"
        ),
        Some((Severity::Error, true)),
        "{d:#?}"
    );
    // Level 3.
    let d = found(
        r#""minecraft:behavior.float": {"priority": 0, "time_under_water_to_dismount_passengers": -1}"#,
    );
    assert_eq!(
        told(
            &d,
            "minecraft:behavior.float/time_under_water_to_dismount_passengers",
            "behavior.float - time_under_water_to_dismount_passengers should be positive"
        ),
        Some((Severity::Error, true)),
        "{d:#?}"
    );
    // Level 3: the potion entry is dropped.
    let d = found(
        r#""minecraft:behavior.drink_potion": {"priority": 1, "potions": [{"chance": 1.0}]}"#,
    );
    assert_eq!(
        told(
            &d,
            "minecraft:behavior.drink_potion/potions/0",
            "Drinkable potions must specify a valid potion id"
        ),
        Some((Severity::Error, true)),
        "{d:#?}"
    );
    // `behavior.work`'s legacy reader is a
    // schema reader, whose numeric check logs at level 3 and takes the default.
    let d = found(r#""minecraft:behavior.work": {"priority": 1, "active_time": -5}"#);
    assert_eq!(
        told(
            &d,
            "minecraft:behavior.work/active_time",
            "\"active_time\" on minecraft:behavior.work cannot be less than 0, value was -5, defaulting to DefinitionType::DEFAULT_ACTIVE_TIME"
        ),
        Some((Severity::Error, true)),
        "{d:#?}"
    );
    // Level 2: a name `MATERIAL_TYPE_MAP` lacks (case-sensitive) is Air.
    let d = found(
        r#""minecraft:behavior.lay_egg": {"priority": 1, "target_materials_above_block": ["Air", "water"]}"#,
    );
    assert_eq!(
        told(
            &d,
            "minecraft:behavior.lay_egg/target_materials_above_block/1",
            "Could not find specified material. Using Air."
        ),
        Some((Severity::Warning, false)),
        "{d:#?}"
    );
    // Level 2: `leader_filters` that does not read as a filter group.
    let d = found(
        r#""minecraft:behavior.follow_target_leader": {"priority": 1, "leader_filters": {"test": 5}}"#,
    );
    assert_eq!(
        told(
            &d,
            "minecraft:behavior.follow_target_leader/leader_filters",
            "'minecraft:follow_target_leader' | 'leader_filters' must specify filters to identify leader to follow."
        ),
        Some((Severity::Warning, false)),
        "{d:#?}"
    );
}

#[test]
fn a_legacy_goal_member_that_is_an_empty_list_goes_alone() {
    // The lenient goal read gives up the member a failure names; a failure named BELOW a
    // member that has no such element (`priority: []` fails at `priority/0`) took the whole
    // goal's members with it, told at an element the file does not have.
    // `random_stroll`'s legacy reader is hand-written; the
    // schema reader of `melee_attack` (typed first at 1.26.0) fails on the list from 1.15.0
    // The game's type line, the goal at its defaults.
    for (goal, finding, kept) in [
        ("random_stroll", "core/invalid_value Info", true),
        ("melee_attack", "core/unknown_child_option Error", false),
    ] {
        let (found, written) = told(
            "1.16.0",
            "demo:x",
            &format!(
                r#""components": {{"minecraft:behavior.{goal}": {{"priority": [], "speed_multiplier": 1.5}}}}"#
            ),
        );
        // `random_stroll`'s hand-written reader says nothing: an information.
        has(
            &found,
            &format!("{finding} components/minecraft:behavior.{goal}/priority"),
        );
        assert_eq!(
            written.contains(r#""speed_multiplier": 1.5"#),
            kept,
            "{goal}: {written}"
        );
    }
}

#[test]
fn an_entry_of_a_legacy_interact_list_that_does_not_read_goes_alone_and_is_told_where_it_is() {
    // the list went whole for its first entry, told at
    // `minecraft:interact` (as if the component were dropped), and the second entry's own
    // fault had no finding.
    let (found, written) = told(
        "1.12.0",
        "demo:x",
        r#""components": {"minecraft:interact": [{"swing": "x", "cooldown": 1}, {"cooldown": 2.5, "use_item": true}, {"cooldown": "c"}]}"#,
    );
    // Below 1.15.0 the legacy schema reader takes out each member no option takes, with the
    // game's type line, and keeps the entry.
    has(
        &found,
        "core/unknown_child_option Error components/minecraft:interact/0/swing",
    );
    has(
        &found,
        "core/unknown_child_option Error components/minecraft:interact/2/cooldown",
    );
    has_not_dropped(&found, "Info components/minecraft:interact/0");
    has_not_dropped(&found, "Info components/minecraft:interact");
    assert!(written.contains(r#""cooldown": 1"#), "{written}");
    assert!(written.contains(r#""cooldown": 2.5"#), "{written}");
    assert!(written.contains(r#""use_item": true"#), "{written}");
}

/// `ranged_attack`'s legacy reader (a schema reader, typed first at 1.26.40)
/// validates before the conversion: a half that is no number is the game's type line; strict
/// (1.15.0 on) the goal keeps its defaults, lenient the half alone is taken out and the other
/// half converts.
#[test]
fn a_half_of_a_1_26_30_ranged_interval_that_is_no_number_is_the_game_s_type_line() {
    let rest = r#""components": {"minecraft:behavior.ranged_attack": {"attack_interval_min": "x", "attack_interval_max": 3}}"#;
    for (version, half_kept) in [("1.26.30", false), ("1.14.0", true)] {
        let (found, written) = told(version, "demo:x", rest);
        has(
            &found,
            "core/unknown_child_option Error components/minecraft:behavior.ranged_attack/attack_interval_min",
        );
        assert!(
            !found
                .iter()
                .any(|f| f.ends_with("ranged_attack/attack_interval")),
            "{version}: {found:#?}"
        );
        assert_eq!(
            written.contains(r#""max": 3"#),
            half_kept,
            "{version}: {written}"
        );
    }
}

/// The legacy `addrider` makes its one rider only of an `entity_type` that is not
/// empty; a `spawn_event` without one is read and never used.
/// The crate drops it with an information, and no rider is written.
#[test]
fn a_legacy_addrider_without_an_entity_type_makes_no_rider() {
    let at = "components/minecraft:addrider";
    for (component, dropped) in [
        (
            r#""minecraft:addrider": {"spawn_event": "minecraft:on_spawn"}"#,
            vec!["spawn_event"],
        ),
        (
            r#""minecraft:addrider": {"entity_type": "", "spawn_event": "minecraft:on_spawn"}"#,
            vec!["entity_type", "spawn_event"],
        ),
    ] {
        let (found, written) = told(
            "1.20.0",
            "demo:x",
            &format!(r#""components": {{{component}}}"#),
        );
        assert!(
            !found
                .iter()
                .any(|f| f.contains("Warning") || f.contains("Error")),
            "{component}: {found:#?}"
        );
        for member in dropped {
            has(&found, &format!("core/dropped_field Info {at}/{member}"));
        }
        assert!(
            written.contains(r#""riders": []"#)
                && !written.contains("spawn_event")
                && !written.contains("entity_type"),
            "{component}: {written}"
        );
        rereads(&written);
    }
}

/// The four melee goals' legacy schema readers take `path_fail_time_increase` (a member added
/// after `max_path_time`), so a legacy file's member is read, not told as unknown.
#[test]
fn a_legacy_melee_goal_reads_its_path_fail_time_increase() {
    for key in [
        "minecraft:behavior.delayed_attack",
        "minecraft:behavior.melee_attack",
        "minecraft:behavior.melee_box_attack",
        "minecraft:behavior.stomp_attack",
    ] {
        let (found, written) = told(
            "1.20.0",
            "demo:x",
            &format!(
                r#""components": {{"{key}": {{"priority": 1, "path_fail_time_increase": 1.5}}}}"#
            ),
        );
        assert!(
            !found
                .iter()
                .any(|f| f.contains("Warning") || f.contains("Error")),
            "{key}: {found:#?}"
        );
        assert!(
            written.contains(r#""path_fail_time_increase": 1.5"#),
            "{key}: {written}"
        );
    }
}

/// A legacy goal's range written `{min, max}` is not read where its reader reads
/// `range_min` / `range_max` only — the schema-read goals' float range node (croak) and three of
/// the four range reads of the hand-written goal reader (`hover_height`, `float_duration`, `sound_interval`): the member
/// keeps its default, `min` / `max` dropped with an information each; `range_*` still reads.
#[test]
fn a_legacy_goal_range_written_min_max_keeps_the_member_default() {
    let at = "components/minecraft:";
    for (version, key, member) in [
        ("1.26.20", "behavior.croak", "interval"),
        ("1.21.0", "behavior.float_wander", "float_duration"),
    ] {
        let (found, written) = told(
            version,
            "demo:x",
            &format!(
                r#""components": {{"minecraft:{key}": {{"priority": 1, "{member}": {{"min": 1, "max": 3}}}}}}"#
            ),
        );
        for end in ["min", "max"] {
            has(
                &found,
                &format!("core/dropped_field Info {at}{key}/{member}/{end}"),
            );
        }
        assert!(
            !written.contains(&format!("\"{member}\"")),
            "{key}: {written}"
        );
        let (_, written) = told(
            version,
            "demo:x",
            &format!(
                r#""components": {{"minecraft:{key}": {{"priority": 1, "{member}": {{"range_min": 1, "range_max": 3}}}}}}"#
            ),
        );
        assert!(
            written.contains(&format!(r#""{member}": {{ "min": 1"#)),
            "{key}: {written}"
        );
    }
}

/// `look_time` of the hand-written look goals is read by
/// the game's integer range reader, which reads `min`
/// and `max` and never `range_*`: `{min, max}` is read; `{range_min, range_max}`
/// is not, the member keeping its default with an information at each.
#[test]
fn a_legacy_look_time_reads_min_max_and_not_the_range_spelling() {
    let at = "components/minecraft:behavior.look_at_player/look_time";
    let (found, written) = told(
        "1.21.0",
        "demo:x",
        r#""components": {"minecraft:behavior.look_at_player": {"priority": 1, "look_time": {"min": 1, "max": 3}}}"#,
    );
    assert!(written.contains(r#""look_time": { "min": 1"#), "{written}");
    has_none_dropped(&found);
    let (found, written) = told(
        "1.21.0",
        "demo:x",
        r#""components": {"minecraft:behavior.look_at_player": {"priority": 1, "look_time": {"range_min": 1, "range_max": 3}}}"#,
    );
    for end in ["range_min", "range_max"] {
        has(&found, &format!("core/dropped_field Info {at}/{end}"));
    }
    assert!(!written.contains(r#""look_time""#), "{written}");
}

/// The integer range reader reads a string `look_time` as the text between `[` and `]`, split
/// at `,` without empty parts, the first and second parts read as integers through a
/// string stream, swapped when reversed; without a `[`
/// the whole string is one integer for both ends; a `[` without a `]` fails, and
/// the goal then takes `look_time` (2, 4). Nothing is logged.
#[test]
fn a_legacy_look_time_string_is_read_as_parse_range_reads_it() {
    let at = "components/minecraft:behavior.look_at_player/look_time";
    let goal = |look_time: &str| {
        told(
            "1.21.0",
            "demo:x",
            &format!(
                r#""components": {{"minecraft:behavior.look_at_player": {{"priority": 1, "look_time": {look_time}}}}}"#
            ),
        )
    };
    for (written, expected) in [
        (r#""[1,3]""#, r#""look_time": { "min": 1, "max": 3 }"#),
        (r#""[ 4 , 2 ]""#, r#""look_time": { "min": 2, "max": 4 }"#),
        (r#""5""#, r#""look_time": { "min": 5, "max": 5 }"#),
        // No `[`: the stream reads `1` and stops at `-`; both ends 1 (not a "1-3" range).
        (r#""1-3""#, r#""look_time": { "min": 1, "max": 1 }"#),
        // The game's substring length is `]`'s absolute offset
        // minus one, over bytes: in `ab[1]é` it takes `1]` and the first byte of `é`, reads 1,
        // then fails at `]` (0) and swaps: (0, 1); in `[1,3]é` it takes `1,3`: (1, 3).
        (r#""ab[1]é""#, r#""look_time": { "min": 0, "max": 1 }"#),
        (r#""[1,3]é""#, r#""look_time": { "min": 1, "max": 3 }"#),
    ] {
        let (found, text) = goal(written);
        // (The typed `look_time` holds floats, written `1.0`.)
        let text = text.replace(".0", "");
        assert!(text.contains(expected), "{written}: {text}");
        assert!(
            !found
                .iter()
                .any(|f| f.contains("Warning") || f.contains("Error")),
            "{written}: {found:?}"
        );
    }
    // Malformed: a `[` without a `]`: the goal's (2, 4).
    let (found, text) = goal(r#""[1,3""#);
    let text = text.replace(".0", "");
    assert!(
        text.contains(r#""look_time": { "min": 2, "max": 4 }"#),
        "{text}"
    );
    has(&found, &format!("core/value_rewritten Info {at}"));
}

/// The legacy reader (a document below 1.26.0) of the timer goals binds
/// `trigger_on_end_when_interrupted`: the member is read, not dropped as an unknown child, and
/// written back as read.
#[test]
fn a_legacy_timer_flag_reads_trigger_on_end_when_interrupted() {
    let text = doc(
        "1.21.0",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:behavior.timer_flag_2":
            {"priority": 0, "duration_range": [1, 2], "trigger_on_end_when_interrupted": false}}}"#,
    );
    let (components, found) = crate::common::component::written_components(&text);
    assert!(crate::common::component::quiet(&found), "{found:#?}");
    assert_eq!(
        crate::common::component::at(
            &components,
            "minecraft:behavior.timer_flag_2/trigger_on_end_when_interrupted"
        ),
        Some(crate::common::json("false"))
    );
}
