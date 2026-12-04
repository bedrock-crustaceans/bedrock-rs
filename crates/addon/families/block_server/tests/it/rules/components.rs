//! The rules over a block's components: the pairs and combinations the game refuses, and the
//! keys a cereal document may not hold in its base or its permutations.

use bedrock_addon_core::diagnostic::Severity;

#[allow(unused_imports)]
use crate::common::*;

#[test]
fn a_redstone_producer_only_in_permutations_refuses_a_1_26_20_block() {
    let d = rejected(
        &modern(
            r#"{"description": {"identifier": "demo:x"}, "components": {},
            "permutations": [{"condition": "1", "components": {"minecraft:redstone_producer": {"power": 15}}}]}"#,
        ),
        &context(),
    );
    expect(
        &d,
        invalid_value,
        Severity::Error,
        "For 'format_version' >= 1.26.20 the block cannot define 'minecraft:redstone_producer' in the 'permutations' array and not define it in the base 'components' object",
    );
}

/// The components the game refuses together, or one without another, each in its own text.
#[test]
fn the_components_the_game_refuses_together_are_refused_in_its_words() {
    let base = with_components;
    let cases = [
        (
            "1.26.20",
            r#"{"minecraft:geometry": "geometry.x"}"#,
            "Block needs both a \"geometry\" and \"material_instances\" component.",
        ),
        (
            "1.21.80",
            r#"{"minecraft:material_instances": {"*": {"texture": "x"}}}"#,
            "Block needs both a geometry and material instances component.",
        ),
        (
            "1.26.20",
            r#"{"minecraft:flower_pottable": {}}"#,
            "Block that uses \"flower_pottable\" needs both a \"geometry\" and \"material_instances\" component.",
        ),
        (
            "1.21.60",
            r#"{"minecraft:item_visual": {"geometry": "geometry.x", "material_instances": {"*": {"texture": "x"}}}}"#,
            "Block demo:x needs both a geometry and material instances component when using an Item Visual Component.",
        ),
        (
            "1.26.20",
            r#"{"minecraft:redstone_producer": {"power": 3}, "minecraft:redstone_consumer": {}}"#,
            "Block cannot have both \"minecraft:redstone_producer\" and \"minecraft:redstone_consumer\" components.",
        ),
        (
            "1.21.120",
            r#"{"minecraft:redstone_producer": {"power": 3}, "minecraft:redstone_consumer": {}}"#,
            "Block cannot have both 'minecraft:redstone_producer' and 'minecraft:redstone_consumer' components",
        ),
        (
            "1.26.20",
            r#"{"minecraft:collision_box": true, "minecraft:precipitation_interactions": {"precipitation_behavior": "snowlogging"}}"#,
            "Blocks with precipitation interactions \"snowlogging\" must have collision box disabled",
        ),
        (
            "1.26.20",
            r#"{"minecraft:geometry": "minecraft:geometry.full_block", "minecraft:material_instances": {"*": {"texture": "x"}}, "minecraft:random_offset": {"x": {"range": {"min": 0, "max": 0}}}}"#,
            "Block with \"geometry\" set at \"minecraft:geometry.full_block\" cannot have a \"random_offset\"",
        ),
    ];
    for (version, components, text) in cases {
        let (_, d) = findings(&base(version, components), &ucf());
        expect(&d, invalid_value, Severity::Error, text);
    }
}

/// A cereal document's base and permutations may not hold some keys: each is an error that
/// refuses the block (`loader-9`).
#[test]
fn a_cereal_document_rejects_its_keys_in_the_base_and_in_a_permutation() {
    let d = rejected(
        &modern(
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:unit_cube": {}},
        "permutations": [{"condition": "1", "components": {"minecraft:support": {"shape": "fence"}, "minecraft:block_entity": {}}}]}"#,
        ),
        &ucf(),
    );
    for key in [
        "minecraft:unit_cube",
        "minecraft:support",
        "minecraft:block_entity",
    ] {
        expect(
            &d,
            invalid_value,
            Severity::Error,
            &format!("key {key} is not allowed"),
        );
    }
}

/// `loader-9`: `support` in a permutation, a `rejectKeys` hit of the cereal document, fails the
/// load ("Expected loading to fail when support component is used in permutation").
#[test]
fn a_rejected_key_fails_the_block() {
    let d = rejected(&game_test_document("loader-9"), &base_game());
    assert!(
        error_texts(&d)
            .iter()
            .any(|t| t == "key minecraft:support is not allowed"),
        "{d:#?}"
    );
}

#[test]
fn unit_cube_in_the_base_of_a_1_26_60_block_refuses_it() {
    let base = newest(r#""minecraft:unit_cube": {}"#);
    let d = rejected(&base, &context());
    assert!(
        error_texts(&d)
            .iter()
            .any(|t| t == "key minecraft:unit_cube is not allowed"),
        "{d:#?}"
    );
}

/// `all` must be alone, and the list holds at least one direction: otherwise the block is
/// refused at the list, `all` beside another in the game's words.
#[test]
fn neighbor_directions_out_of_their_rules_are_refused_at_the_member() {
    for directions in [r#"["all", "up"]"#, "[]"] {
        let d = rejected(
            &newest(&format!(
                r#""minecraft:neighbor_change": {{"neighbor_directions": {directions}}}"#
            )),
            &ucf(),
        );
        assert_eq!(
            errors_at(
                &d,
                invalid_value,
                "components/minecraft:neighbor_change/neighbor_directions"
            )
            .len(),
            1,
            "{directions}"
        );
    }
    let all_and_up = rejected(
        &newest(r#""minecraft:neighbor_change": {"neighbor_directions": ["all", "up"]}"#),
        &ucf(),
    );
    assert!(
        error_texts(&all_and_up)
            .iter()
            .any(|t| t == "The 'all' neighbor direction must be used alone"),
        "{all_and_up:#?}"
    );
}

/// `all` alone, or one to six directions, load.
#[test]
fn neighbor_directions_of_all_alone_or_up_to_six_directions_load() {
    let _ = loads(
        &newest(r#""minecraft:neighbor_change": {"neighbor_directions": ["all"]}"#),
        &ucf(),
    );
    let _ = loads(
        &newest(
            r#""minecraft:neighbor_change": {"neighbor_directions": ["up", "down", "north", "south", "west", "east"]}"#,
        ),
        &ucf(),
    );
}

/// The keys the base of a cereal document may not hold.
const BASE_REJECTED_KEYS: [&str; 11] = [
    "minecraft:breathability",
    "minecraft:unit_cube",
    "minecraft:on_fall_on",
    "minecraft:on_interact",
    "minecraft:on_placed",
    "minecraft:on_player_destroyed",
    "minecraft:on_player_placing",
    "minecraft:on_step_off",
    "minecraft:on_step_on",
    "minecraft:queued_ticking",
    "minecraft:random_ticking",
];

/// The base may not hold any of the eleven keys.
#[test]
fn the_base_and_permutation_reject_their_keys() {
    let key_text = |key: &str| format!("key {key} is not allowed");
    for key in BASE_REJECTED_KEYS {
        let d = rejected(&newest(&format!(r#""{key}": {{}}"#)), &ucf());
        let found = errors_at(&d, invalid_value, &format!("components/{key}"));
        assert!(
            found.iter().any(|f| f.code.to_string() == key_text(key)),
            "{key}: {d:#?}"
        );
    }
}

/// A permutation may not hold the base's keys, nor six more.
#[test]
fn a_permutation_rejects_its_keys() {
    const PERMUTATION: [&str; 6] = [
        "minecraft:block_entity",
        "minecraft:embedded_visual",
        "minecraft:flower_pottable",
        "minecraft:item_visual",
        "minecraft:redstone_consumer",
        "minecraft:support",
    ];

    let key_text = |key: &str| format!("key {key} is not allowed");
    for key in BASE_REJECTED_KEYS.iter().chain(PERMUTATION.iter()) {
        let text = document(
            "1.26.60",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{}}, "permutations": [{{"condition": "1", "components": {{"{key}": {{}}}}}}]}}"#
            ),
        );
        let d = rejected(&text, &ucf());
        let found = errors_at(
            &d,
            invalid_value,
            &format!("permutations/0/components/{key}"),
        );
        assert!(
            found.iter().any(|f| f.code.to_string() == key_text(key)),
            "{key}: {d:#?}"
        );
    }
}

#[test]
fn shared_descriptors_report_their_own_findings() {
    let text = block(
        "",
        r#"{"minecraft:placement_filter": {"conditions": [{"block_filter": [{"name": 5}]}]}}"#,
    );
    let loaded = loads(&text, &context());
    assert!(
        loaded.diagnostics().iter().any(|f| invalid_value(&f.code)
            && f.severity == Severity::Error
            && f.location.json_path.to_string().ends_with("block_filter/0")),
        "{:#?}",
        loaded.diagnostics()
    );
}

/// `block_entity` is a key a permutation may not hold: the block is refused.
#[test]
fn block_entity_in_a_permutation_refuses_the_block() {
    let in_permutation = modern(
        r#"{"description": {"identifier": "demo:x"}, "components": {},
        "permutations": [{"condition": "1", "components": {"minecraft:block_entity": {"dynamic_properties": true}}}]}"#,
    );
    let d = rejected(&in_permutation, &ucf());
    expect(
        &d,
        invalid_value,
        Severity::Error,
        "key minecraft:block_entity is not allowed",
    );
}

/// A container and a `minecraft:crafting_table` refuse the block, at its components.
#[test]
fn a_container_beside_a_crafting_table_is_refused_at_the_components() {
    let d = rejected(
        &newest(
            r#""minecraft:block_entity": {"container": {"slot_count": 9}}, "minecraft:crafting_table": {"crafting_tags": ["demo"]}"#,
        ),
        &ucf(),
    );
    let found = errors_at(&d, invalid_value, "components");
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(
        found[0].code.to_string(),
        r#"Block cannot have both a "container" in "minecraft:block_entity" and a "minecraft:crafting_table" component."#
    );
}

/// A 1.26.20 block `demo:x` with `components` and `permutations` (the member with its
/// leading comma, or nothing).
fn plain(components: &str, permutations: &str) -> String {
    modern(&format!(
        r#"{{"description": {{"identifier": "demo:x"}}, "components": {components}{permutations}}}"#
    ))
}

#[test]
fn n_way_visual_rotation_in_a_permutation_refuses_the_block() {
    let d = rejected(
        &plain(
            r#"{"minecraft:geometry": "geometry.x", "minecraft:material_instances": {"*": {"texture": "x"}}}"#,
            r#", "permutations": [{"condition": "1", "components": {"minecraft:geometry": {"identifier": "geometry.x", "n_way_visual_rotation": {"x": "demo:s"}}}}]"#,
        ),
        &ucf(),
    );
    expect(
        &d,
        invalid_value,
        Severity::Error,
        "minecraft:geometry 'n_way_visual_rotation' may only be defined on the base block and is not allowed in permutations.",
    );
}

#[test]
fn n_way_visual_rotation_naming_an_unknown_state_refuses_the_block() {
    let d = rejected(
        &plain(
            &format!("{{{N_WAY_GEOMETRY}}}")
                .replace("minecraft:cardinal_direction", "demo:missing"),
            "",
        ),
        &ucf(),
    );
    expect(
        &d,
        |c| matches!(c.id(), "block_server/n_way_unknown_state"),
        Severity::Error,
        "'minecraft:geometry' field 'n_way_visual_rotation.y' references unknown state 'demo:missing'",
    );
}

#[test]
fn n_way_visual_rotation_without_an_axis_refuses_the_block() {
    let d = rejected(
        &plain(
            r#"{"minecraft:geometry": {"identifier": "geometry.x", "n_way_visual_rotation": {}}, "minecraft:material_instances": {"*": {"texture": "x"}}}"#,
            "",
        ),
        &ucf(),
    );
    expect(
        &d,
        |c| matches!(c.id(), "block_server/n_way_axis"),
        Severity::Error,
        "'n_way_visual_rotation' must define at least one axis (x, y, or z)",
    );
}

#[test]
fn a_geometry_without_material_instances_refuses_a_1_26_20_block() {
    let base = with_components;
    let d = rejected(
        &base("1.26.20", r#"{"minecraft:geometry": "geometry.x"}"#),
        &context(),
    );
    expect(
        &d,
        invalid_value,
        Severity::Error,
        "Block needs both a \"geometry\" and \"material_instances\" component.",
    );
}
