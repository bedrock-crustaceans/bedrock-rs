//! The findings of the standard document's loader: severity, code, path and the game's text.

use bedrock_addon_core::diagnostic::{Code, Disposition, Kind, Severity};
use bedrock_addon_family_spawn_rules::{Condition, Difficulty, MobSpawnRules};
use bedrock_addon_json::Object;

use crate::common::{
    WRONG_SHAPE_KEYS, closes_with, condition, context, document, engine, found, has_text, legacy,
    loads, names, object_form, paths, rejected, standard, with, wrong_shapes,
};

fn invalid_type(code: &Code) -> bool {
    code.kind() == Kind::WrongType
}

fn invalid_value(code: &Code) -> bool {
    code.kind() == Kind::InvalidValue
}

fn missing_field(code: &Code) -> bool {
    code.kind() == Kind::MissingRequired
}

fn invalid_enum(code: &Code) -> bool {
    code.kind() == Kind::InvalidEnumValue
}

fn unrecognized(code: &Code) -> bool {
    matches!(code.id(), "core/unrecognized_field")
}

/// What a row of a table reads out of a condition and the spawn rules it gives.
type Reads = fn(&Condition, &MobSpawnRules) -> Vec<i128>;

#[test]
fn a_spawn_event_is_read_without_a_finding() {
    let (condition, _, d) =
        condition(r#""minecraft:spawn_event": {"event": "minecraft:entity_spawned"}"#);
    assert!(d.is_empty(), "{d:#?}");
    assert!(condition.spawn_event.is_some());
}

#[test]
fn an_unrecognized_member_of_a_permutation_is_an_info_at_the_member() {
    let (_, _, d) = condition(
        r#""minecraft:permute_type": [{"weight": 1, "entity_type": "x:a", "guaranteed_count": 2, "min_guaranteed": 3}]"#,
    );
    let unknown = with(&d, unrecognized);
    assert_eq!(
        paths(&unknown),
        ["minecraft:spawn_rules/conditions/0/minecraft:permute_type/0/min_guaranteed"]
    );
    assert_eq!(unknown[0].severity, Severity::Info);
}

#[test]
fn a_block_filter_entry_that_is_no_descriptor_is_an_error_with_the_games_text() {
    let (_, rules, d) = condition(
        r#""minecraft:spawns_on_block_filter": [7, {"name": 5}, {"name": "minecraft:stone", "states": {"x": 1.5}}]"#,
    );
    assert!(rules.spawns_on_blocks.is_empty());
    for text in [
        "BlockDescriptor requires a string, block object, or any_tag object. Cannot parse 7",
        // The game's literal ends in a newline.
        "Only strings are valid for name. The invalid name value: 5\n",
        "Invalid state type during block parsing: block name minecraft:stone, state name x, state type 3. State type can only be bool, int, or string.",
    ] {
        assert!(
            has_text(&d, invalid_value, Severity::Error, text),
            "{text}: {d:#?}"
        );
    }
    assert!(!d.has_errors());
}

#[test]
fn a_block_descriptor_whose_name_is_no_string_is_an_error_and_left_out() {
    let (_, r, d) = condition(r#""minecraft:spawns_on_block_prevented_filter": [{"name": 1}]"#);
    assert!(r.spawns_on_blocks_prevented.is_empty());
    assert_eq!(names(&d, Severity::Error), ["shapes/block_descriptor_name"]);
}

#[test]
fn a_village_filter_without_a_distance_is_a_warning() {
    let text = "Missing \"distance\" parameter for minecraft:player_in_village_filter";
    for body in [
        r#""minecraft:player_in_village_filter": {"village_border_tolerance": 4}"#,
        r#""minecraft:player_in_village_filter": {}"#,
    ] {
        let (_, _, d) = condition(body);
        assert!(
            has_text(&d, missing_field, Severity::Warning, text),
            "{body}: {d:#?}"
        );
    }
}

#[test]
fn a_delay_without_a_target_identifier_is_a_warning() {
    let (_, _, d) = condition(r#""minecraft:delay_filter": {"min": 1, "max": 2}"#);
    assert!(
        has_text(
            &d,
            missing_field,
            Severity::Warning,
            "Spawn rules for x:mob specified a delay without a target identifier."
        ),
        "{d:#?}"
    );
}

#[test]
fn a_range_with_min_above_max_is_swapped_and_told() {
    let rows: [(&str, Reads, [i128; 2], Option<&str>); 5] = [
        (
            r#""minecraft:height_filter": {"min": 9, "max": 3}"#,
            |_, r| vec![r.height_min.into(), r.height_max.into()],
            [3, 9],
            Some("Spawn rules for minecraft:distance_filter specified a min height > max."),
        ),
        (
            r#""minecraft:distance_filter": {"min": 9, "max": 3}"#,
            |_, r| vec![r.spawn_distance_min.into(), r.spawn_distance_max.into()],
            [3, 9],
            None,
        ),
        (
            r#""minecraft:world_age_filter": {"min": 5, "max": 1}"#,
            |_, r| vec![r.world_age_min.into(), r.world_age_max.into()],
            [1, 5],
            None,
        ),
        (
            r#""minecraft:delay_filter": {"min": 4, "max": 2, "identifier": "x"}"#,
            |_, r| vec![r.delay_min.into(), r.delay_max.into()],
            [2, 4],
            None,
        ),
        (
            r#""minecraft:delay_filter": {"min": 4, "max": -2, "identifier": "x:y"}"#,
            |_, r| vec![r.delay_min.into(), r.delay_max.into()],
            [0, 4],
            Some("Spawn rules for x:mob specified a min delay > max."),
        ),
    ];
    for (body, reads, range, text) in rows {
        let (c, r, d) = condition(body);
        assert_eq!(reads(&c, &r), range, "{body}");
        assert_eq!(with(&d, invalid_value).len(), 1, "{body}: {d:#?}");
        if let Some(text) = text {
            assert!(
                has_text(&d, invalid_value, Severity::Warning, text),
                "{body}: {d:#?}"
            );
        }
    }
}

#[test]
fn a_filter_that_is_no_object_is_a_warning_with_the_games_text_and_reads_as_its_default() {
    let world_age = "Spawn rules for minecraft:world_age_filter need to be put inside a json object - it has to start with an \"{\" and end with a \"}\" - using default values";
    let rows: [(&str, String, Reads, Vec<i128>); 8] = [
        (
            "weight",
            object_form("weight"),
            |c, _| vec![c.spawn_weight().into()],
            vec![100],
        ),
        (
            "density_limit",
            object_form("density_limit"),
            |_, _| Vec::new(),
            Vec::new(),
        ),
        (
            "mob_event_filter",
            object_form("mob_event_filter"),
            |_, _| Vec::new(),
            Vec::new(),
        ),
        (
            "brightness_filter",
            object_form("brightness_filter"),
            |_, r| {
                vec![
                    r.brightness_min.into(),
                    r.brightness_max.into(),
                    r.adjust_for_weather.into(),
                ]
            },
            vec![0, 15, 0],
        ),
        (
            "height_filter",
            object_form("height_filter"),
            |_, r| vec![r.height_min.into(), r.height_max.into()],
            vec![24, 128],
        ),
        (
            "distance_filter",
            object_form("distance_filter"),
            |_, r| vec![r.spawn_distance_min.into(), r.spawn_distance_max.into()],
            vec![24, 128],
        ),
        (
            "world_age_filter",
            world_age.to_owned(),
            |_, r| vec![r.world_age_min.into(), r.world_age_max.into()],
            vec![0, u64::MAX.into()],
        ),
        (
            "delay_filter",
            object_form("delay_filter"),
            |_, r| {
                vec![
                    r.delay_min.into(),
                    r.delay_max.into(),
                    r.delay_spawn_chance.into(),
                ]
            },
            vec![0, 0, 100],
        ),
    ];
    for (key, text, reads, default) in rows {
        let (c, r, d) = condition(&format!(r#""minecraft:{key}": 7"#));
        assert!(
            has_text(&d, invalid_type, Severity::Warning, &text),
            "{key}: {d:#?}"
        );
        assert_eq!(reads(&c, &r), default, "{key}");
    }
}

#[test]
fn a_difficulty_name_the_game_does_not_know_is_an_info_each_and_reads_as_the_default() {
    let (_, r, d) =
        condition(r#""minecraft:difficulty_filter": {"min": "extreme", "max": "nope"}"#);
    assert_eq!(
        (r.difficulty_min, r.difficulty_max),
        (Difficulty::Peaceful, Difficulty::Hard)
    );
    let found = with(&d, invalid_enum);
    assert_eq!(found.len(), 2, "{d:#?}");
    assert!(found.iter().all(|f| f.severity == Severity::Info));
}

#[test]
fn a_difficulty_filter_that_is_no_object_is_an_info_and_left_out() {
    let (c, r, d) = condition(r#""minecraft:difficulty_filter": 1"#);
    assert_eq!(
        (r.difficulty_min, r.difficulty_max),
        (Difficulty::Peaceful, Difficulty::Hard)
    );
    assert_eq!(with(&d, invalid_type).len(), 1, "{d:#?}");
    assert!(c.difficulty_filter.is_none());
}

#[test]
fn a_difficulty_given_as_a_number_is_an_info_and_reads_as_the_default() {
    let (_, r, d) = condition(r#""minecraft:difficulty_filter": {"min": 1}"#);
    assert_eq!(r.difficulty_min, Difficulty::Peaceful);
    assert_eq!(with(&d, invalid_type).len(), 1, "{d:#?}");
    assert!(with(&d, invalid_enum).is_empty());
    assert!(d.iter().all(|f| f.severity == Severity::Info));
}

#[test]
fn a_filter_of_the_wrong_type_is_an_info_at_the_member_and_left_out() {
    for key in [
        "minecraft:spawns_above_block_filter",
        "minecraft:player_in_village_filter",
        "minecraft:herd",
        "minecraft:permute_type",
    ] {
        let (c, r, d) = condition(&format!(r#""{key}": 3"#));
        let found = with(&d, invalid_type);
        assert_eq!(
            paths(&found),
            [format!("minecraft:spawn_rules/conditions/0/{key}")],
            "{key}"
        );
        assert_eq!(found[0].severity, Severity::Info, "{key}");
        assert!(!d.has_errors());
        assert_eq!(c.spawns_above_block_filter, None);
        assert_eq!(c.player_in_village_filter, None);
        assert_eq!(c.herd, None);
        assert_eq!(c.permute_type, None);
        assert_eq!((r.village_distance, r.village_border_tolerance), (0, 0));
        assert!(r.herds.is_empty() && r.permutations.is_empty());
        assert_eq!(r.above_block_distance, 0);
    }
}

#[test]
fn an_element_of_a_herd_or_permutation_list_of_the_wrong_type_is_an_info_each() {
    let (_, _, d) = condition(r#""minecraft:herd": [3], "minecraft:permute_type": ["x"]"#);
    assert_eq!(
        names(&d, Severity::Info),
        ["core/invalid_type", "core/invalid_type"]
    );
}

#[test]
fn a_condition_and_a_herd_element_that_are_no_objects_are_an_info_at_their_index() {
    let document = loads(
        &legacy(r#"5, {"minecraft:herd": [3, {"min_size": 2, "max_size": 2}]}"#),
        &context(),
    );
    assert_eq!(
        paths(&with(document.diagnostics(), invalid_type)),
        [
            "minecraft:spawn_rules/conditions/0",
            "minecraft:spawn_rules/conditions/1/minecraft:herd/0"
        ]
    );
}

#[test]
fn conditions_that_are_not_an_array_are_an_info() {
    let text = document(
        "1.8.0",
        r#"{"description": {"identifier": "x:mob", "population_control": "animal"}, "conditions": {}}"#,
    );
    let document = loads(&text, &context());
    assert_eq!(
        names(document.diagnostics(), Severity::Info),
        ["core/invalid_type"]
    );
}

#[test]
fn a_weight_default_of_the_wrong_type_reads_as_0_with_an_info_at_the_member() {
    for body in [
        r#""minecraft:weight": {"default": "50"}"#,
        r#""minecraft:weight": {"default": [1]}"#,
    ] {
        let (c, _, d) = condition(body);
        assert_eq!(c.spawn_weight(), 0, "{body}");
        let found = with(&d, invalid_type);
        assert_eq!(
            paths(&found),
            ["minecraft:spawn_rules/conditions/0/minecraft:weight/default"],
            "{body}"
        );
        assert_eq!(names(&d, Severity::Info), ["core/invalid_type"], "{body}");
    }
}

#[test]
fn a_herd_size_of_the_wrong_type_is_coerced_with_an_info_each() {
    let (_, r, d) = condition(r#""minecraft:herd": {"min_size": true, "max_size": 2.9}"#);
    assert_eq!((r.herds[0].min_size, r.herds[0].max_size), (1, 2));
    assert_eq!(with(&d, invalid_type).len(), 2, "{d:#?}");
    assert!(d.iter().all(|f| f.severity == Severity::Info));
}

#[test]
fn a_weight_beyond_an_int_keeps_its_low_32_bits_and_is_told_at_the_member() {
    // The game's value; the written document holds the value read, not the one in the file.
    let (c, _, d) = condition(r#""minecraft:weight": {"default": 4294967304}"#);
    assert_eq!(c.spawn_weight(), 8);
    assert_eq!(
        paths(&with(&d, invalid_value)),
        ["minecraft:spawn_rules/conditions/0/minecraft:weight/default"]
    );
    assert_eq!(names(&d, Severity::Info).len(), d.len(), "{d:#?}");
}

#[test]
fn a_herd_size_below_an_int_is_told_at_the_member() {
    let (_, r, d) = condition(r#""minecraft:herd": {"min_size": -2147483649, "max_size": 2}"#);
    assert_eq!(r.herds[0].max_size, 2);
    assert_eq!(
        paths(&with(&d, invalid_value)),
        ["minecraft:spawn_rules/conditions/0/minecraft:herd/min_size"]
    );
}

#[test]
fn a_null_rarity_reads_as_5_and_is_told_as_a_wrong_type() {
    let (_, r, d) = condition(r#""minecraft:weight": {"default": 1, "rarity": null}"#);
    assert_eq!(r.rarity, 5);
    assert_eq!(
        paths(&with(&d, invalid_type)),
        ["minecraft:spawn_rules/conditions/0/minecraft:weight/rarity"]
    );
}

#[test]
fn an_integer_that_an_int_holds_is_not_told() {
    let (c, r, d) = condition(r#""minecraft:weight": {"default": 2147483647}"#);
    assert_eq!((c.spawn_weight(), r.rarity), (i32::MAX, 0));
    assert!(d.is_empty(), "{d:#?}");
}

#[test]
fn a_permutation_with_a_weight_below_1_is_left_out_with_an_info() {
    for weight in [0, -1] {
        let (_, r, d) = condition(&format!(
            r#""minecraft:permute_type": {{"weight": {weight}, "entity_type": "x:a"}}"#
        ));
        assert!(r.permutations.is_empty(), "{weight}");
        assert_eq!(names(&d, Severity::Warning), [] as [&str; 0], "{weight}");
        assert_eq!(
            names(&d, Severity::Info),
            ["core/invalid_value"],
            "{weight}"
        );
    }
}

#[test]
fn a_permutation_left_out_for_its_weight_still_guarantees_its_spawns() {
    let (_, r, d) = condition(
        r#""minecraft:permute_type": [{"entity_type": "x:a", "weight": 0}, {"entity_type": "x:b", "weight": 0, "guaranteed_count": 2}]"#,
    );
    assert_eq!(
        r.guaranteed,
        vec![(2, bedrock_addon_core::id::EntityId::parse("x:b"))]
    );
    assert_eq!(with(&d, invalid_value).len(), 2, "{d:#?}");
}

#[test]
fn an_unknown_condition_key_is_an_info_at_the_key_and_kept() {
    let (c, _, d) = condition(r#""minecraft:spawns_on_moon": {}"#);
    let found = with(&d, unrecognized);
    assert_eq!(
        paths(&found),
        ["minecraft:spawn_rules/conditions/0/minecraft:spawns_on_moon"]
    );
    assert_eq!(found[0].severity, Severity::Info);
    assert_eq!(names(&d, Severity::Info), ["core/unrecognized_field"]);
    let kept = c.extra.get("minecraft:spawns_on_moon").unwrap();
    assert!(kept.as_object().is_some_and(Object::is_empty));
}

#[test]
fn an_unknown_member_of_the_root_the_description_or_a_condition_object_is_an_info_and_kept() {
    // The game never looks at them; we tell each and keep it.
    let text = r#"{"format_version": "1.8.0", "extra": 1, "minecraft:spawn_rules": {"description": {"identifier": "x:mob", "population_control": "animal", "note": "x"}, "conditions": [{"minecraft:weight": {"default": 2, "bonus": 1}}]}}"#;
    let document = loads(text, &context());
    let unknown = with(document.diagnostics(), unrecognized);
    assert_eq!(
        paths(&unknown),
        [
            "extra",
            "minecraft:spawn_rules/description/note",
            "minecraft:spawn_rules/conditions/0/minecraft:weight/bonus",
        ]
    );
    assert!(unknown.iter().all(|d| d.severity == Severity::Info));
    let rules = standard(&document);
    assert!(rules.root_extra.get("extra").is_some());
    assert!(rules.description.extra.get("note").is_some());
}

#[test]
fn members_kept_as_written_are_not_reported_as_unknown() {
    let document = loads(&wrong_shapes(), &context());
    let condition = &standard(&document).conditions.as_ref().unwrap()[0];
    for key in WRONG_SHAPE_KEYS {
        assert!(condition.extra.get(key).is_some(), "{key}");
    }
    let unknown = with(document.diagnostics(), |c| {
        matches!(c.kind(), Kind::UnknownMember(Disposition::Kept))
    });
    assert!(unknown.is_empty(), "{unknown:#?}");
}

#[test]
fn an_unknown_population_control_is_an_info_and_leaves_it_unset() {
    let boss = loads(
        &document(
            "1.8.0",
            r#"{"description": {"identifier": "x:mob", "population_control": "boss"}}"#,
        ),
        &context(),
    );
    assert!(
        has_text(
            boss.diagnostics(),
            invalid_enum,
            Severity::Info,
            "No population control specified for 'x:mob'"
        ),
        "{:#?}",
        boss.diagnostics()
    );
    assert_eq!(
        names(boss.diagnostics(), Severity::Info),
        ["spawn_rules/no_population_control"]
    );
    assert_eq!(standard(&boss).description.population_control(), None);
}

#[test]
fn a_missing_or_empty_population_control_is_an_info_at_the_member() {
    for pool in ["", r#", "population_control": """#] {
        let absent = loads(
            &document(
                "1.8.0",
                &format!(r#"{{"description": {{"identifier": "x:mob"{pool}}}, "conditions": []}}"#),
            ),
            &context(),
        );
        let found = with(absent.diagnostics(), missing_field);
        assert_eq!(
            paths(&found),
            ["minecraft:spawn_rules/description/population_control"],
            "{pool}"
        );
        assert_eq!(found[0].severity, Severity::Info, "{pool}");
    }
    let text = document("1.8.0", r#"{"description": {"identifier": "x:mob"}}"#);
    assert_eq!(
        names(loads(&text, &context()).diagnostics(), Severity::Info),
        ["core/missing_required_field"]
    );
}

#[test]
fn a_description_without_a_usable_identifier_is_refused() {
    for text in [
        document("1.8.0", r#"{"description": {}}"#),
        document("1.8.0", r#"{"description": {"identifier": 5}}"#),
    ] {
        let d = rejected(&text, &context());
        assert!(
            has_text(
                &d,
                missing_field,
                Severity::Error,
                "Missing identifier in spawn rule file"
            ),
            "{text}: {d:#?}"
        );
        assert!(closes_with(&d, "Failed to load spawn rules"), "{d:#?}");
    }
}

#[test]
fn a_payload_under_the_spawn_groups_key_is_refused_for_its_identifier() {
    let text = r#"{"format_version": "1.8.0", "minecraft:spawn_groups": {"description": {"identifier": "x:mob"}}}"#;
    let d = rejected(text, &context());
    assert!(
        has_text(
            &d,
            missing_field,
            Severity::Error,
            "Missing identifier in spawn rule file"
        ),
        "{d:#?}"
    );
    assert!(closes_with(&d, "Failed to load spawn rules"), "{d:#?}");
}

/// The engine's `minecraft:spawn_rules: {}`.
#[test]
fn an_empty_payload_is_refused_for_its_identifier_and_closed_with_the_loader_s_line() {
    let refused = found(&rejected(&engine("case-1.json"), &context()));
    assert_eq!(
        refused,
        [
            (
                "spawn/missing_identifier".to_owned(),
                Severity::Error,
                "minecraft:spawn_rules/description/identifier".to_owned(),
                "Missing identifier in spawn rule file".to_owned()
            ),
            (
                "spawn_rules/failed_rules".to_owned(),
                Severity::Error,
                String::new(),
                "Failed to load spawn rules".to_owned()
            ),
        ]
    );
}

#[test]
fn a_root_that_is_not_an_object_is_refused_with_the_games_text() {
    let d = rejected(r#"[{"format_version": "1.8.0"}]"#, &context());
    assert!(
        has_text(
            &d,
            |c| matches!(c.id(), "spawn/not_an_object"),
            Severity::Error,
            "Spawn rules json was not formatted as an object"
        ),
        "{d:#?}"
    );
}

#[test]
fn a_syntax_error_is_the_only_error_and_no_closing_line_follows() {
    // The game logs nothing at all for it; we refuse the file with the syntax error alone.
    let text = r#"{ "format_version": "1.8.0", "minecraft:spawn_rules": { "description": { "identifier": "x:mob" }, } "#;
    let d = rejected(text, &context());
    assert_eq!(names(&d, Severity::Error), ["core/syntax"], "{d:#?}");
    assert!(!closes_with(&d, "Failed to load spawn rules"));
}

#[test]
fn the_delay_and_village_findings_come_before_the_unknown_member_finding() {
    // They are told as the filter's members are bound, before the crate's word on the members
    // the game never reads.
    let order = |body: &str| {
        let (_, _, d) = condition(body);
        d.iter()
            .map(|finding| finding.code.id().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        order(r#""minecraft:delay_filter": {"zz": 0, "min": 4, "max": 2}"#),
        [
            "spawn/delay_swapped",
            "spawn/delay_without_identifier",
            "core/unrecognized_field",
        ]
    );
    // Between the members, where the game's reader compares them: the swap after `max`, the
    // missing identifier after `identifier`.
    assert_eq!(
        order(
            r#""minecraft:delay_filter": {"zz": 0, "min": 4, "max": 2, "identifier": 5, "spawn_chance": true}"#
        ),
        [
            "spawn/delay_swapped",
            "core/invalid_type",
            "spawn/delay_without_identifier",
            "core/invalid_type",
            "core/unrecognized_field",
        ]
    );
    assert_eq!(
        order(r#""minecraft:player_in_village_filter": {"zz": 0}"#),
        ["spawn/village_distance_missing", "core/unrecognized_field"]
    );
}
