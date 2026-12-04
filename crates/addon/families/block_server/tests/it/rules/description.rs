//! The rules of a block's description: its identifier, states, traits, menu category and the
//! base game's `internal_vanilla_data`.

use bedrock_addon_core::diagnostic::Code;
use bedrock_addon_core::diagnostic::Kind;
use bedrock_addon_core::diagnostic::Severity;

#[allow(unused_imports)]
use crate::common::*;

#[test]
fn the_identifier_is_namespaced_and_not_minecraft() {
    for id in ["minecraft:stone", "stone", "demo:", "demo: x"] {
        let text = document(
            "1.26.20",
            &format!(r#"{{"description": {{"identifier": "{id}"}}, "components": {{}}}}"#),
        );
        let d = rejected(&text, &context());
        assert!(
            d.iter().any(|f| matches!(f.code.id(), "block_server/namespace")
                && f.severity == Severity::Error
                && f.code.to_string()
                    == "Must have a namespace and can't use the \"minecraft\" one. Example: \"namespace:my_block\""),
            "{id}: {d:#?}"
        );
    }
}

/// A base-game pack's blocks are `minecraft:` ones, and only those.
#[test]
fn a_base_game_block_is_in_the_minecraft_namespace() {
    let mut base_game = context();
    base_game.is_base_game_pack = true;
    let vanilla = document(
        "1.26.20",
        r#"{"description": {"identifier": "minecraft:stone"}, "components": {}}"#,
    );
    loads(&vanilla, &base_game);
    let d = rejected(&block("", "{}"), &base_game);
    assert_eq!(
        errors_at(
            &d,
            |c| matches!(c.id(), "block_server/namespace"),
            "description/identifier"
        )
        .len(),
        1,
        "{d:#?}"
    );
}

#[test]
fn a_state_out_of_its_rules_refuses_the_block() {
    let namespace = |c: &Code| matches!(c.id(), "core/namespace_rule");
    let cases: [(&str, CodeTest); 9] = [
        (r#"{"lit": [false, true]}"#, namespace),
        (r#"{"minecraft:lit": [false, true]}"#, namespace),
        (
            r#"{"demo:a": [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]}"#,
            invalid_value,
        ),
        (
            r#"{"demo:a": {"values": {"min": 3, "max": 1}}}"#,
            invalid_value,
        ),
        (
            r#"{"demo:a": {"values": {"min": 0, "max": 16}}}"#,
            invalid_value,
        ),
        (r#"{"demo:a": ["x", "x"]}"#, invalid_value),
        (r#"{"demo:a": [true]}"#, invalid_value),
        (r#"{"demo:a": {"min": 0}}"#, |c| {
            c.kind() == Kind::WrongType
                && c.to_string() == "Failed to create Block State Description"
        }),
        (r#"{"demo:a": []}"#, |c| c.kind() == Kind::WrongType),
    ];
    for (states, code) in cases {
        let d = rejected(
            &block(&format!(r#", "states": {states}"#), "{}"),
            &context(),
        );
        assert!(
            has_at(&d, code, Severity::Error, "description/states/demo:a")
                || has_at(&d, code, Severity::Error, "description/states/lit")
                || has_at(
                    &d,
                    code,
                    Severity::Error,
                    "description/states/minecraft:lit"
                ),
            "{states}: {d:#?}"
        );
    }
}

/// A state a trait already adds refuses the block.
#[test]
fn a_state_a_trait_adds_refuses_the_block() {
    let clash = block(
        r#", "states": {"minecraft:cardinal_direction": ["north"]}, "traits": {"minecraft:placement_direction": {"enabled_states": ["minecraft:cardinal_direction"]}}"#,
        "{}",
    );
    let d = rejected(&clash, &context());
    assert!(has_at(
        &d,
        invalid_value,
        Severity::Error,
        "description/states/minecraft:cardinal_direction"
    ));
}

#[test]
fn a_trait_out_of_its_rules_refuses_the_block() {
    let traits = |traits: &str, version: &str| {
        document(
            version,
            &format!(
                r#"{{"description": {{"identifier": "demo:x", "traits": {traits}}}, "components": {{}}}}"#
            ),
        )
    };
    let missing = |c: &Code| matches!(c.id(), "block_server/trait_needs_state");
    let toggles = missing_toggles;
    let cases: [(&str, &str, CodeTest, &str); 6] = [
        (
            r#"{"minecraft:placement_position": {"enabled_states": []}}"#,
            "1.26.20",
            missing,
            "\"minecraft:placement_position\" trait requires at least one 'enabled_state' to be specified.",
        ),
        (
            r#"{"minecraft:placement_position": {"enabled_states": ["minecraft:upside"]}}"#,
            "1.26.20",
            invalid_value,
            "Invalid state option \"minecraft:upside\" for \"minecraft:placement_position\" trait.",
        ),
        (
            r#"{"minecraft:placement_direction": {"enabled_states": ["minecraft:cardinal_direction"]}}"#,
            "1.20.10",
            toggles,
            "To use trait 'minecraft:placement_direction' in json formats earlier than 1.20.20, turn on the 'upcoming_creator_features' toggle in settings",
        ),
        (
            r#"{"minecraft:connection": {"enabled_states": ["minecraft:cardinal_connections"]}}"#,
            "1.21.90",
            toggles,
            "To use trait 'minecraft:connection' in json formats earlier than 1.26.0, turn on the 'upcoming_creator_features' toggle in settings",
        ),
        (
            r#"{"minecraft:placement_direction": {"enabled_states": ["minecraft:cardinal_direction"], "blocks_to_corner_with": ["demo:x"]}}"#,
            "1.26.20",
            invalid_value,
            "\"blocks_to_corner_with\" can only be used when \"minecraft:corner_and_cardinal_direction\" is enabled in \"enabled_states\".",
        ),
        (
            r#"{"demo:spin": {}}"#,
            "1.26.20",
            invalid_enum_value,
            "Failed to find BlockTrait with identifier: 'demo:spin'",
        ),
    ];
    for (json, version, code, text) in cases {
        let d = rejected(&traits(json, version), &context());
        assert!(
            d.iter().any(|f| code(&f.code)
                && f.severity == Severity::Error
                && f.code.to_string() == text),
            "{text}: {d:#?}"
        );
    }
}

#[test]
fn the_menu_category_needs_a_category_and_a_namespaced_group() {
    for (menu, path, code) in [
        (
            r#"{"group": "minecraft:itemGroup.name.ore"}"#,
            "menu_category/category",
            (|c: &Code| matches!(c.id(), "core/missing_required_field")) as fn(&Code) -> bool,
        ),
        (
            r#"{"category": "nature", "group": "my group"}"#,
            "menu_category/group",
            |c: &Code| matches!(c.id(), "core/namespace_rule"),
        ),
        (
            r#"{"category": "nature", "group": "plain"}"#,
            "menu_category/group",
            |c: &Code| matches!(c.id(), "core/namespace_rule"),
        ),
    ] {
        let d = rejected(
            &block(&format!(r#", "menu_category": {menu}"#), "{}"),
            &context(),
        );
        assert!(has_at(&d, code, Severity::Error, path), "{menu}: {d:#?}");
    }
    loads(
        &block(
            r#", "menu_category": {"category": "nature", "group": "demo:group"}"#,
            "{}",
        ),
        &context(),
    );
}

/// The multi-block trait binds `parts` with a numeric constraint of min 2
/// / max 4: a 0x40 under both masks refuses the block.
#[test]
fn a_multi_block_with_parts_outside_2_to_4_is_refused() {
    for parts in [1, 5] {
        let text = modern(&format!(
            r#"{{"description": {{"identifier": "demo:door", "traits": {{"minecraft:multi_block": {{"enabled_states": ["minecraft:multi_block_part"], "direction": "up", "parts": {parts}}}}}}},
               "components": {{"minecraft:movable": {{"movement_type": "popped"}}}}}}"#
        ));
        let d = rejected(&text, &ucf());
        assert!(
            d.iter().any(|f| invalid_value(&f.code)
                && f.severity == Severity::Error
                && f.location
                    .json_path
                    .to_string()
                    .ends_with("minecraft:multi_block/parts")),
            "{parts}: {d:#?}"
        );
    }
}

#[test]
fn the_multi_block_trait_rules_are_refused_in_the_game_s_words() {
    let multi = |traits: &str, components: &str, permutations: &str| {
        modern(&format!(
            r#"{{"description": {{"identifier": "demo:door", "traits": {{"minecraft:multi_block": {{"enabled_states": ["minecraft:multi_block_part"], "direction": "up"}}{traits}}}}},
               "components": {components}{permutations}}}"#
        ))
    };
    let popped = r#"{"minecraft:movable": {"movement_type": "popped"}}"#;
    let geometry = N_WAY_GEOMETRY;
    let cases: [(String, CodeTest, &str); 5] = [
        (
            multi("", "{}", ""),
            |c| matches!(c.id(), "block_server/multi_block_movable"),
            "Blocks with trait 'minecraft:multi_block' must define component 'minecraft:movable'",
        ),
        (
            multi(
                "",
                r#"{"minecraft:movable": {"movement_type": "push"}}"#,
                "",
            ),
            invalid_value,
            "Blocks with trait 'minecraft:multi_block' for component 'minecraft:movable' the 'movement_type' must either be 'popped' or 'immovable'",
        ),
        (
            multi(
                r#", "minecraft:connection": {"enabled_states": ["minecraft:cardinal_connections"]}"#,
                popped,
                "",
            ),
            invalid_value,
            "A block with trait 'minecraft:multi_block' cannot also define trait 'minecraft:connection'",
        ),
        (
            multi(
                r#", "minecraft:placement_direction": {"enabled_states": ["minecraft:facing_direction"]}"#,
                popped,
                "",
            ),
            invalid_value,
            "A block with trait 'minecraft:multi_block' and trait 'minecraft:placement_direction' can only enable state 'minecraft:cardinal_direction'",
        ),
        (
            multi(
                r#", "minecraft:placement_direction": {"enabled_states": ["minecraft:cardinal_direction"]}"#,
                &format!(r#"{{"minecraft:movable": {{"movement_type": "popped"}}, {geometry}}}"#),
                "",
            ),
            invalid_value,
            "'minecraft:geometry' field 'n_way_visual_rotation' cannot be defined for a block with trait 'minecraft:multi_block'",
        ),
    ];
    for (text, code, message) in cases {
        let d = rejected(&text, &ucf());
        expect(&d, code, Severity::Error, message);
    }
}

/// An offset that is no factor of 90 snaps to the nearest axis-aligned angle, with a warning.
#[test]
fn a_y_rotation_offset_that_is_no_factor_of_90_snaps_with_a_warning() {
    let direction = turned_by_100;
    let block = loads(&direction(r#""minecraft:cardinal_direction""#), &context());
    let traits = &block.description.traits;
    assert_eq!(
        traits
            .placement_direction
            .as_ref()
            .and_then(|p| p.y_rotation_offset),
        Some(90.0)
    );
    expect(
        block.diagnostics(),
        |c| matches!(c.id(), "block_server/y_rotation_offset_factor"),
        Severity::Warning,
        "\"minecraft:placement_direction\" trait \"y_rotation_offset\" must be a factor of 90.0. Defaulting to the nearest axis-aligned angle.",
    );
}

/// A block `demo:x` whose placement direction enables `states` and turns by 100 degrees.
fn turned_by_100(states: &str) -> String {
    modern(&format!(
        r#"{{"description": {{"identifier": "demo:x", "traits": {{"minecraft:placement_direction": {{"enabled_states": [{states}], "y_rotation_offset": 100}}}}}}, "components": {{}}}}"#
    ))
}

/// The offset applies to the sixteen-way rotation too.
#[test]
fn y_rotation_offset_is_taken_with_the_sixteen_way_rotation() {
    let direction = turned_by_100;
    let block = loads(
        &direction(r#""minecraft:sixteen_way_rotation""#),
        &context(),
    );
    assert!(!block.diagnostics().iter().any(|f| invalid_value(&f.code)));
}

/// With the corner-and-cardinal direction alone the offset refuses the block.
#[test]
fn y_rotation_offset_with_the_corner_and_cardinal_direction_alone_refuses_the_block() {
    let direction = turned_by_100;
    let d = rejected(
        &direction(r#""minecraft:corner_and_cardinal_direction""#),
        &context(),
    );
    expect(
        &d,
        invalid_value,
        Severity::Error,
        "\"y_rotation_offset\" can only be used when \"minecraft:cardinal_direction\", \"minecraft:facing_direction\", and/or \"minecraft:sixteen_way_rotation\" are enabled in \"enabled_states\".",
    );
}

/// A 1.26.60 multi-block block with `direction` and the components / permutations given.
fn multi_block(direction: &str, components: &str, permutations: &str) -> String {
    document(
        "1.26.60",
        &format!(
            r#"{{"description": {{"identifier": "demo:x", "traits": {{"minecraft:multi_block": {{"enabled_states": ["minecraft:multi_block_part"], "direction": "{direction}", "parts": 2}}}}}},
            "components": {{"minecraft:movable": {{"movement_type": "popped"}}{components}}},
            "permutations": [{permutations}]}}"#
        ),
    )
}

/// The game's multi-block trait validation: a horizontal `direction` with a base
/// `random_offset` is refused; a vertical one keeps it.
#[test]
fn the_new_multi_block_rules() {
    let offset = r#", "minecraft:random_offset": {"x": {"range": {"min": 0, "max": 0}}}"#;
    let d = rejected(&multi_block("west", offset, ""), &ucf());
    assert!(
        error_texts(&d).iter().any(|t| t
            == "Blocks with trait 'minecraft:multi_block' and a horizontal 'direction' cannot define component 'minecraft:random_offset'"),
        "{d:#?}"
    );
    let _ = loads(&multi_block("up", offset, ""), &ucf());
}

/// `precipitation_interactions` in a permutation is refused when the direction is vertical,
/// in the whole text, and loads with a horizontal one.
#[test]
fn a_vertical_multi_block_permutation_may_not_define_precipitation_interactions() {
    let snow = r#"{"condition": "1", "components": {"minecraft:precipitation_interactions": {"precipitation_behavior": "obstruct_rain"}}}"#;
    let d = rejected(&multi_block("up", "", snow), &ucf());
    assert!(
        error_texts(&d).iter().any(|t| t
            == "Component 'minecraft:precipitation_interactions' is not valid in multi block permutations, only in the base BlockType components"),
        "{d:#?}"
    );
    let _ = loads(&multi_block("west", "", snow), &ucf());
}

#[test]
fn a_multi_block_permutation_may_not_define_movable() {
    let movable = r#"{"condition": "1", "components": {"minecraft:movable": {"movement_type": "immovable"}}}"#;
    let d = rejected(&multi_block("up", "", movable), &ucf());
    assert!(
        error_texts(&d).iter().any(|t| t
            == "Component 'minecraft:movable' is not valid in multi block permutations, only in the base BlockType components"),
        "{d:#?}"
    );
}

/// `minecraft:vertical_connections` is bound for base-game packs only: elsewhere the state is
/// an invalid option of the connection trait, which refuses the block.
#[test]
fn vertical_connections_is_base_game_only() {
    let block = |id: &str| {
        document(
            "1.26.60",
            &format!(
                r#"{{"description": {{"identifier": "{id}", "traits": {{"minecraft:connection": {{"enabled_states": ["minecraft:vertical_connections"]}}}}}}, "components": {{}}}}"#
            ),
        )
    };
    let mut vanilla = base_game();
    vanilla.min_engine_version = Some(bedrock_addon_core::version::MinEngineVersion::new(
        1, 26, 60,
    ));
    let _ = loads(&block("minecraft:x"), &vanilla);
    let d = rejected(&block("demo:x"), &context());
    assert_eq!(
        errors_at(
            &d,
            |c| matches!(c.id(), "block_server/invalid_state_option"),
            "description/traits/minecraft:connection/enabled_states"
        )
        .len(),
        1,
        "{d:#?}"
    );
}

#[test]
fn the_multi_block_rules_are_told_at_their_paths() {
    // Multi-block.
    let multi = |direction: &str, components: &str, permutations: &str| {
        document(
            "1.26.60",
            &format!(
                r#"{{"description": {{"identifier": "demo:x", "traits": {{"minecraft:multi_block": {{"enabled_states": ["minecraft:multi_block_part"], "direction": "{direction}"}}}}}}, "components": {{"minecraft:movable": {{"movement_type": "popped"}}{components}}}, "permutations": [{permutations}]}}"#
            ),
        )
    };
    let d = rejected(
        &multi(
            "west",
            r#", "minecraft:random_offset": {"x": {"range": {"min": 0, "max": 0}}}"#,
            "",
        ),
        &ucf(),
    );
    assert_eq!(
        errors_at(&d, invalid_value, "components/minecraft:random_offset").len(),
        1,
        "{d:#?}"
    );
    let d = rejected(
        &multi(
            "down",
            "",
            r#"{"condition": "1", "components": {"minecraft:precipitation_interactions": {"precipitation_behavior": "obstruct_rain"}}}"#,
        ),
        &ucf(),
    );
    assert_eq!(
        errors_at(
            &d,
            invalid_value,
            "permutations/0/components/minecraft:precipitation_interactions"
        )
        .len(),
        1,
        "{d:#?}"
    );
}

/// Two archetypes refuse a base-game block, in the text of the game's
/// `BlockArchetypeMaxComponentConstraint`.
#[test]
fn internal_vanilla_data_holds_one_archetype_at_most() {
    let d = rejected(&game_test_document("loader-14"), &base_game());
    let archetype = errors_at(
        &d,
        invalid_value,
        "description/internal_vanilla_data/block_archetype",
    );
    assert_eq!(archetype.len(), 1);
    // `BlockArchetypeMaxComponentConstraint`'s text.
    assert_eq!(
        archetype[0].code.to_string(),
        "\"block_archetype\" can only have a maximum of one component."
    );
}

/// `translucency` is in `0..=1`, with the range text of the cereal constraint.
#[test]
fn translucency_is_between_0_and_1() {
    let translucent = |t: &str| {
        document(
            "1.26.20",
            &format!(
                r#"{{"description": {{"identifier": "minecraft:x", "internal_vanilla_data": {{"translucency": {t}}}}}, "components": {{}}}}"#
            ),
        )
    };
    for bad in ["1.5", "-0.1", "1.000001"] {
        let d = rejected(&translucent(bad), &base_game());
        let found = errors_at(
            &d,
            invalid_value,
            "description/internal_vanilla_data/translucency",
        );
        assert_eq!(found.len(), 1, "{bad}");
        // The range text of the cereal constraint.
        assert_eq!(
            found[0].code.to_string(),
            "the input is outside of the accepted range [0, 1]",
            "{bad}"
        );
    }
    for good in ["1.0", "0.0"] {
        let _ = loads(&translucent(good), &base_game());
    }
}

/// A state that lists a value twice refuses the block.
#[test]
fn a_state_with_a_value_twice_refuses_the_block() {
    let d = rejected(
        &modern(
            r#"{"description": {"identifier": "demo:x", "states": {"demo:b": [true, true]}}, "components": {}}"#,
        ),
        &context(),
    );
    expect_at(
        &d,
        invalid_value,
        Severity::Error,
        "description/states/demo:b",
    );
}

/// A multi-block permutation may not define `movable`, `replaceable`, `random_offset` or
/// `placement_filter`.
#[test]
fn a_multi_block_permutation_may_not_define_the_base_components() {
    for (component, json) in [
        ("minecraft:movable", r#"{"movement_type": "immovable"}"#),
        ("minecraft:replaceable", "{}"),
        (
            "minecraft:random_offset",
            r#"{"y": {"range": {"min": 0, "max": 0}}}"#,
        ),
        ("minecraft:placement_filter", r#"{"conditions": []}"#),
    ] {
        let text = modern(&format!(
            r#"{{"description": {{"identifier": "demo:x", "traits": {{"minecraft:multi_block": {{"enabled_states": ["minecraft:multi_block_part"], "direction": "up"}}}}}},
            "components": {{"minecraft:movable": {{"movement_type": "popped"}}}},
            "permutations": [{{"condition": "1", "components": {{"{component}": {json}}}}}]}}"#
        ));
        let d = rejected(&text, &ucf());
        let message = format!(
            "Component '{component}' is not valid in multi block permutations, only in the base BlockType components"
        );
        assert!(
            d.iter().any(|f| invalid_value(&f.code)
                && f.severity == Severity::Error
                && f.code.to_string() == message),
            "{component}: {d:#?}"
        );
    }
}
