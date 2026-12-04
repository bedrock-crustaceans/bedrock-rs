//! The findings of the simplified document's loader.

use bedrock_addon_core::diagnostic::{Code, Severity};

use crate::common::{
    closes_with, document, engine, experiment, found, has_text, loads, modern, names, paths,
    placement_warning, rejected, simplified, with,
};

fn unresolved(code: &Code) -> bool {
    matches!(
        code.id(),
        "spawn_rules/placement_type"
            | "spawn_rules/placement_heightmap"
            | "spawn_rules/placement_obstruction"
            | "spawn_rules/placement_predicate"
    )
}

fn unrecognized(code: &Code) -> bool {
    matches!(code.id(), "core/unrecognized_field")
}

/// The engine's `NonExistantPlacements_Parse_ValidationLogged`: a placement of four unregistered
/// names loads with one warning per name.
#[test]
fn an_unregistered_placement_loads_with_a_warning_per_name() {
    let document = loads(&engine("case-7.json"), &experiment());
    assert_eq!(
        found(document.diagnostics()),
        [
            placement_warning(
                "spawn_rules/placement_type",
                "type",
                "Spawn Rules for 'type' in test:mob must use a registered placement type predicate"
            ),
            placement_warning(
                "spawn_rules/placement_heightmap",
                "heightmap",
                "Spawn Rules for 'heightmap' in test:mob must use a registered heightmap type"
            ),
            placement_warning(
                "spawn_rules/placement_obstruction",
                "spawn_obstruction_predicate",
                "Spawn Rules for 'spawn_obstruction_predicate' in test:mob must use a registered obstruction predicate"
            ),
            placement_warning(
                "spawn_rules/placement_predicate",
                "spawn_predicate",
                "Spawn Rules for 'spawn_predicate' in test:mob must use a registered entity spawn predicate"
            ),
        ]
    );
}

#[test]
fn an_unknown_placement_type_is_a_warning_and_resolves_to_no_restrictions() {
    let unknown = loads(
        &modern(
            "1.21.60",
            r#", "placement": {"type": "x:floating"}, "conditions": []"#,
        ),
        &experiment(),
    );
    assert_eq!(
        names(unknown.diagnostics(), Severity::Info),
        ["spawn_rules/placement_type"]
    );
    assert!(!unknown.diagnostics().has_errors());
    assert_eq!(
        simplified(&unknown)
            .placement
            .as_ref()
            .unwrap()
            .resolved_type(),
        "minecraft:no_restrictions"
    );
}

#[test]
fn placement_names_without_a_namespace_are_a_warning_each() {
    let document = loads(
        &modern(
            "1.21.60",
            r#", "placement": {"heightmap": "motion_blocking", "spawn_predicate": "monster"}, "conditions": []"#,
        ),
        &experiment(),
    );
    assert_eq!(with(document.diagnostics(), unresolved).len(), 2);
}

/// The engine's description without an identifier.
#[test]
fn an_empty_description_is_refused_for_its_identifier_and_closed_with_the_loader_s_line() {
    let refused = found(&rejected(&engine("case-10.json"), &experiment()));
    assert_eq!(refused.len(), 2, "{refused:#?}");
    assert_eq!(
        (refused[0].0.as_str(), refused[0].1, refused[0].2.as_str()),
        (
            "core/missing_required_field",
            Severity::Error,
            "minecraft:spawn_rules/description/identifier"
        )
    );
    assert_eq!(
        refused[1],
        (
            "spawn_rules/failed_rules".to_owned(),
            Severity::Error,
            String::new(),
            "Failed to load spawn rules".to_owned()
        )
    );
}

#[test]
fn a_negative_weight_herd_minimum_or_permutation_value_is_refused_at_its_member() {
    for (body, at) in [
        (
            r#"{"weight": -1}"#,
            "minecraft:spawn_rules/conditions/0/weight",
        ),
        (
            r#"{"weight": 1, "herds": [{"min": -1}]}"#,
            "minecraft:spawn_rules/conditions/0/herds/0/min",
        ),
        (
            r#"{"weight": 1, "permute_types": [{"weight": -1}]}"#,
            "minecraft:spawn_rules/conditions/0/permute_types/0/weight",
        ),
        (
            r#"{"weight": 1, "permute_types": [{"weight": 1, "min_guaranteed": -1}]}"#,
            "minecraft:spawn_rules/conditions/0/permute_types/0/min_guaranteed",
        ),
    ] {
        let d = rejected(
            &modern("1.21.60", &format!(r#", "conditions": [{body}]"#)),
            &experiment(),
        );
        let found = with(&d, |c| matches!(c.id(), "core/invalid_value"));
        assert_eq!(paths(&found), [at], "{body}");
        assert_eq!(found[0].severity, Severity::Error);
        assert!(closes_with(&d, "Failed to load spawn rules"));
    }
}

#[test]
fn a_condition_or_permutation_without_a_weight_is_refused_at_its_member() {
    for (body, at) in [
        (r"{}", "minecraft:spawn_rules/conditions/0/weight"),
        (
            r#"{"weight": 1, "permute_types": [{"entity_type": "x:a"}]}"#,
            "minecraft:spawn_rules/conditions/0/permute_types/0/weight",
        ),
    ] {
        let d = rejected(
            &modern("1.21.60", &format!(r#", "conditions": [{body}]"#)),
            &experiment(),
        );
        let missing = with(&d, |c| matches!(c.id(), "core/missing_required_field"));
        assert_eq!(paths(&missing), [at], "{body}: {d:#?}");
        assert_eq!(missing[0].severity, Severity::Error, "{body}");
    }
}

#[test]
fn the_standard_keys_at_1_21_60_are_told_unknown() {
    let d = rejected(&legacy_shape_at_1_21_60(), &experiment());
    let mut unknown = paths(&with(&d, unrecognized));
    unknown.sort();
    assert_eq!(
        unknown,
        [
            "minecraft:spawn_rules/conditions/0/minecraft:herd",
            "minecraft:spawn_rules/conditions/0/minecraft:weight",
            "minecraft:spawn_rules/description/population_control",
        ]
    );
}

#[test]
fn the_standard_shape_at_1_21_60_is_refused_for_the_missing_weight() {
    let d = rejected(&legacy_shape_at_1_21_60(), &experiment());
    let missing = with(&d, |c| matches!(c.id(), "core/missing_required_field"));
    assert_eq!(
        paths(&missing),
        ["minecraft:spawn_rules/conditions/0/weight"]
    );
}

/// A 1.21.60 document whose payload is shaped as the 1.8.0 one.
fn legacy_shape_at_1_21_60() -> String {
    document(
        "1.21.60",
        r#"{"description": {"identifier": "x:mob", "population_control": "animal"}, "conditions": [{"minecraft:weight": {"default": 8}, "minecraft:herd": {"min_size": 2}}]}"#,
    )
}

#[test]
fn a_third_root_member_is_refused_with_the_games_text() {
    let third = r#"{"format_version": "1.21.60", "minecraft:spawn_rules": {"description": {"identifier": "x:mob"}}, "extra": 1}"#;
    let d = rejected(third, &experiment());
    assert!(
        has_text(
            &d,
            |c| matches!(c.id(), "core/document_member_count"),
            Severity::Error,
            "A Minecraft Document must have exactly two members: \"format_version\" and a payload member"
        ),
        "{d:#?}"
    );
}

#[test]
fn a_payload_under_another_key_is_refused_with_the_games_text() {
    // The loader asks for the key `minecraft:spawn_rules`, so the other key is refused.
    let other = r#"{"format_version": "1.21.60", "minecraft:spawn_groups": {}}"#;
    let d = rejected(other, &experiment());
    assert_eq!(
        names(&d, Severity::Error)[0],
        "core/payload_under_other_key"
    );
    assert!(
        has_text(
            &d,
            |c| matches!(c.id(), "core/payload_under_other_key"),
            Severity::Error,
            "The payload key does not match the expected one. Expected: 'minecraft:spawn_rules'. Actual: 'minecraft:spawn_groups'."
        ),
        "{d:#?}"
    );
}

#[test]
fn herds_given_as_an_object_are_refused_as_a_wrong_type_at_the_member() {
    let d = rejected(
        &modern(
            "1.21.60",
            r#", "conditions": [{"weight": 1, "herds": {"min": 2}}]"#,
        ),
        &experiment(),
    );
    let wrong = with(&d, |c| matches!(c.id(), "core/invalid_type"));
    assert_eq!(
        paths(&wrong),
        ["minecraft:spawn_rules/conditions/0/herds"],
        "{d:#?}"
    );
    assert_eq!(wrong[0].severity, Severity::Error);
}

/// A scalar of another type than its member's is refused: an `InvalidType` error at the member,
/// its span the member's value, and the file rejected.
#[test]
fn a_scalar_of_another_type_is_refused_at_its_member() {
    for (body, path, value) in [
        (r#"{"weight": "2"}"#, "conditions/0/weight", r#""2""#),
        (r#"{"weight": 2.0}"#, "conditions/0/weight", "2.0"),
        (r#"{"weight": true}"#, "conditions/0/weight", "true"),
        (
            r#"{"weight": 1, "herds": [{"min": 1.5}]}"#,
            "conditions/0/herds/0/min",
            "1.5",
        ),
        (
            r#"{"weight": 1, "mob_event_filter": 5}"#,
            "conditions/0/mob_event_filter",
            "5",
        ),
    ] {
        let text = modern("1.21.60", &format!(r#", "conditions": [{body}]"#));
        let d = rejected(&text, &experiment());
        let found: Vec<_> = d
            .iter()
            .filter(|f| matches!(f.code.id(), "core/invalid_type"))
            .collect();
        assert_eq!(found.len(), 1, "{body}: {d:#?}");
        assert_eq!(found[0].severity, Severity::Error, "{body}");
        assert_eq!(
            found[0].location.json_path.to_string(),
            format!("minecraft:spawn_rules/{path}"),
            "{body}"
        );
        let at = text.find(&format!(": {value}")).expect("the value") + 2;
        let span = found[0].location.span.expect("a span");
        assert_eq!(
            (span.offset as usize, span.len as usize),
            (at, value.len()),
            "{body}"
        );
    }
}
