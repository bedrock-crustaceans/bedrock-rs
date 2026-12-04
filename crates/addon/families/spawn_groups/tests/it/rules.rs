//! The findings a spawn group's content log prints: severity, code, path and the game's text.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::id::EntityId;
use bedrock_addon_family_spawn_groups::Difficulty;

use super::common::{
    has_text, invalid_type, invalid_value, loads, missing_field, names, one, paths, template, with,
};

#[test]
fn a_weight_that_is_no_object_is_told_and_weighs_100() {
    let (weight, _, d) = one(r#""minecraft:weight": 5"#);
    assert_eq!(weight, 100);
    assert_eq!(names(&d, Severity::Info), ["spawn/weight_object"]);
}

#[test]
fn a_permute_type_member_the_game_never_reads_is_told_as_an_information() {
    let (_, _, d) = one(
        r#""minecraft:permute_type": [{ "weight": 70, "entity_type": "test:test_permute_2", "guaranteed_count": 1, "min_guaranteed": 2 }]"#,
    );
    let unknown = with(&d, |c| matches!(c.id(), "core/unrecognized_field"));
    assert_eq!(
        paths(&unknown),
        ["minecraft:spawn_groups/conditions/0/minecraft:permute_type/0/min_guaranteed"]
    );
    assert_eq!(unknown[0].severity, Severity::Info);
}

#[test]
fn a_height_with_min_above_max_is_swapped_with_a_warning() {
    let (_, r, d) = one(r#""minecraft:height_filter": { "min": 9, "max": 3 }"#);
    assert!(has_text(
        &d,
        invalid_value,
        Severity::Warning,
        "Spawn rules for minecraft:distance_filter specified a min height > max."
    ));
    assert_eq!((r.height_min, r.height_max), (3, 9));
}

#[test]
fn an_unknown_difficulty_name_reads_as_peaceful_with_an_information() {
    let (_, r, d) = one(r#""minecraft:difficulty_filter": { "min": "extreme" }"#);
    assert_eq!(r.difficulty_min, Difficulty::Peaceful);
    assert_eq!(names(&d, Severity::Info), ["core/invalid_enum_value"]);
}

#[test]
fn a_distance_above_the_cap_is_told_as_an_information() {
    let (_, _, d) = one(r#""minecraft:distance_filter": { "min": 2, "max": 1025 }"#);
    assert_eq!(names(&d, Severity::Info), ["core/clamped_value"]);
}

#[test]
fn a_world_age_with_min_above_max_is_swapped_with_a_warning() {
    let (_, r, d) = one(r#""minecraft:world_age_filter": { "min": 5, "max": 1 }"#);
    assert!(has_text(
        &d,
        invalid_value,
        Severity::Warning,
        "Spawn rules for minecraft:world_age_filter specified a min world age > max."
    ));
    assert_eq!((r.world_age_min, r.world_age_max), (1, 5));
}

#[test]
fn a_delay_without_an_identifier_is_warned() {
    let (_, r, d) = one(r#""minecraft:delay_filter": { "min": 2, "max": 4 }"#);
    assert!(has_text(
        &d,
        missing_field,
        Severity::Warning,
        "Spawn rules for test:test_mob specified a delay without a target identifier."
    ));
    assert_eq!((r.delay_min, r.delay_max), (2, 4));
}

#[test]
fn a_delay_with_min_above_max_is_swapped_with_a_warning() {
    let (_, r, d) =
        one(r#""minecraft:delay_filter": { "min": 4, "max": -2, "identifier": "x:y" }"#);
    assert!(has_text(
        &d,
        invalid_value,
        Severity::Warning,
        "Spawn rules for test:test_mob specified a min delay > max."
    ));
    assert_eq!((r.delay_min, r.delay_max), (0, 4));
}

#[test]
fn a_delay_filter_that_is_no_object_is_told_and_reads_as_the_default() {
    let (_, r, d) = one(r#""minecraft:delay_filter": 7"#);
    assert_eq!(names(&d, Severity::Info), ["spawn/delay_object"]);
    assert_eq!(
        (
            r.delay_min,
            r.delay_max,
            r.delay_identifier.as_str(),
            r.delay_spawn_chance
        ),
        (0, 0, "", 100)
    );
}

#[test]
fn a_mob_event_filter_that_is_no_object_is_warned_and_reads_as_empty() {
    let (_, r, d) = one(r#""minecraft:mob_event_filter": "x""#);
    assert!(
        has_text(
            &d,
            invalid_type,
            Severity::Warning,
            "Spawn rules for minecraft:mob_event_filter in test:test_mob need to be put inside a json object - it has to start with an \"{\" and end with a \"}\" - using default values"
        ),
        "{d:#?}"
    );
    assert_eq!(r.mob_event, "");
}

#[test]
fn a_village_filter_without_a_distance_is_warned_and_has_distance_zero() {
    let (_, r, d) = one(r#""minecraft:player_in_village_filter": {}"#);
    assert!(has_text(
        &d,
        missing_field,
        Severity::Warning,
        "Missing \"distance\" parameter for minecraft:player_in_village_filter"
    ));
    assert_eq!((r.village_distance, r.village_border_tolerance), (0, 10));
}

#[test]
fn a_weight_default_of_the_wrong_type_reads_as_zero_with_an_information() {
    let (weight, _, d) = one(r#""minecraft:weight": { "default": "50" }"#);
    assert_eq!(weight, 0);
    assert_eq!(names(&d, Severity::Info), ["core/invalid_type"]);
}

#[test]
fn herd_sizes_of_the_wrong_type_are_coerced_with_an_information_each() {
    let (_, r, d) = one(r#""minecraft:herd": { "min_size": true, "max_size": 2.9 }"#);
    assert_eq!((r.herds[0].min_size, r.herds[0].max_size), (1, 2));
    assert_eq!(
        names(&d, Severity::Info),
        ["core/invalid_type", "core/invalid_type"]
    );
}

#[test]
fn a_difficulty_of_the_wrong_type_reads_as_peaceful_with_an_information() {
    let (_, r, d) = one(r#""minecraft:difficulty_filter": { "min": 1 }"#);
    assert_eq!(r.difficulty_min, Difficulty::Peaceful);
    assert_eq!(names(&d, Severity::Info), ["core/invalid_type"]);
}

#[test]
fn a_condition_or_herd_that_is_no_object_is_left_out_and_told() {
    let text = r#"{ "format_version": "1.8.0", "minecraft:spawn_groups": { "description": { "identifier": "test:test_mob" }, "conditions": [ 5, { "minecraft:herd": [ 3, { "min_size": 2, "max_size": 2 } ] } ] } }"#;
    let document = loads(text);
    assert_eq!(
        paths(&with(document.diagnostics(), invalid_type)),
        [
            "minecraft:spawn_groups/conditions/0",
            "minecraft:spawn_groups/conditions/1/minecraft:herd/0"
        ]
    );
    let rules = document.spawn_rules();
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].herds.len(), 1);
    assert_eq!(
        (rules[0].herds[0].min_size, rules[0].herds[0].max_size),
        (2, 2)
    );
}

#[test]
fn a_permutation_with_weight_zero_is_left_out_with_an_information_each() {
    let (_, r, d) = one(
        r#""minecraft:permute_type": [ { "entity_type": "x:a", "weight": 0 }, { "entity_type": "x:b", "weight": 0, "guaranteed_count": 2 } ]"#,
    );
    assert!(r.permutations.is_empty());
    assert_eq!(r.guaranteed, vec![(2, EntityId::parse("x:b"))]);
    assert_eq!(
        names(&d, Severity::Info),
        ["core/invalid_value", "core/invalid_value"]
    );
}

#[test]
fn a_block_descriptor_that_is_no_block_is_an_error_and_the_rest_is_kept() {
    let (_, r, d) = one(r#""minecraft:spawns_on_block_filter": [ 5, "minecraft:grass_block" ]"#);
    assert!(has_text(
        &d,
        invalid_value,
        Severity::Error,
        "BlockDescriptor requires a string, block object, or any_tag object. Cannot parse 5"
    ));
    assert_eq!(r.spawns_on_blocks.len(), 1);
}

#[test]
fn an_unknown_condition_key_is_an_info() {
    let document = loads(&template(r#""minecraft:spawns_on_moon": {}"#));
    assert_eq!(
        names(document.diagnostics(), Severity::Info),
        ["core/unrecognized_field"]
    );
}

#[test]
fn members_the_game_never_reads_are_not_warned_about_in_the_root_payload_and_description() {
    let text = r#"{"format_version": "1.11.0", "minecraft:spawn_groups": {"description": {"identifier": "x:g", "note": 1}, "conditions": [{}], "other": 2}, "extra": 1}"#;
    let document = loads(text);
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
}

#[test]
fn a_group_without_conditions_is_told_as_an_empty_document_information() {
    for text in [
        r#"{"format_version": "1.11.0", "minecraft:spawn_groups": {"description": {"identifier": "x:g"}}}"#,
        r#"{"format_version": "1.11.0", "minecraft:spawn_groups": {"description": {"identifier": "x:g"}, "conditions": {}}}"#,
        r#"{"format_version": "1.11.0", "minecraft:spawn_groups": {"description": {"identifier": "x:g"}, "conditions": []}}"#,
    ] {
        let document = loads(text);
        let empty = with(document.diagnostics(), |c| {
            matches!(c.id(), "core/empty_document")
        });
        assert_eq!(empty.len(), 1, "{text}");
        assert_eq!(empty[0].severity, Severity::Info, "{text}");
    }
}
