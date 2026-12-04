//! The gates on a format version, a toggle or the pack's `min_engine_version`: what a block
//! of an older format, or without Upcoming Creator Features, may not use, and what needs no gate.

use bedrock_addon_core::diagnostic::Code;
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_block_server::component::BlockEntity;
use bedrock_addon_family_block_server::component::DestructionParticles;
use bedrock_addon_family_block_server::component::InstrumentSound;
use bedrock_addon_family_block_server::component::VibrationProperties;

#[allow(unused_imports)]
use crate::common::*;

/// A 1.19.30 base geometry without the legacy creator features is not loaded.
#[test]
fn geometry_below_1_19_40_needs_the_legacy_creator_features() {
    let d = rejected(
        &with_components("1.19.30", r#"{"minecraft:geometry": "geometry.x"}"#),
        &context(),
    );
    expect(
        &d,
        toggle_kind,
        Severity::Error,
        "To use component 'minecraft:geometry', use json format version 1.19.40 or higher",
    );
}

/// The same in a permutation: the toggle line is level 3 and the failing permutation fails
/// the component load, so the block is refused whole.
#[test]
fn geometry_in_a_permutation_below_1_19_40_refuses_the_block() {
    let text = document(
        "1.19.30",
        r#"{"description": {"identifier": "demo:x"}, "components": {},
        "permutations": [{"condition": "q.block_state('demo:a') == 1", "components": {"minecraft:geometry": "geometry.x"}}]}"#,
    );
    let d = rejected(&text, &context());
    expect(
        &d,
        toggle_kind,
        Severity::Error,
        "To use component 'minecraft:geometry', use json format version 1.19.40 or higher",
    );
}

#[test]
fn redstone_conductivity_below_1_21_30_needs_upcoming_creator_features() {
    let d = rejected(
        &with_components(
            "1.21.20",
            r#"{"minecraft:redstone_conductivity": {"redstone_conductor": true}}"#,
        ),
        &context(),
    );
    expect(
        &d,
        toggle_kind,
        Severity::Error,
        "To use component 'minecraft:redstone_conductivity' in json formats earlier than 1.21.30, turn on the 'upcoming_creator_features' toggle in settings",
    );
}

/// The game's post-parse check logs it at level 3 and fails the component: the block is
/// refused.
#[test]
fn destruction_particles_below_1_21_70_refuses_the_block() {
    let d = rejected(
        &with_components(
            "1.21.60",
            r#"{"minecraft:destruction_particles": {"texture": "x"}}"#,
        ),
        &context(),
    );
    expect(
        &d,
        invalid_value,
        Severity::Error,
        "Format version 1.21.70 is at least required to use minecraft:destruction_particles",
    );
}

/// `(version, instance, text)`: a material instance with `alpha_masked_tint` the game refuses.
const ALPHA_MASKED_TINT_REFUSALS: [(&str, &str, &str); 5] = [
    (
        "1.21.110",
        r#"{"texture": "x", "tint_method": "grass", "alpha_masked_tint": true}"#,
        "'alpha_masked_tint' is only supported at format_version 1.21.120 or higher",
    ),
    (
        "1.21.120",
        r#"{"texture": "x", "alpha_masked_tint": true}"#,
        "'alpha_masked_tint' requires a non-default 'tint_method'",
    ),
    (
        "1.21.120",
        r#"{"texture": "x", "tint_method": "grass", "render_method": "blend", "alpha_masked_tint": true}"#,
        "'alpha_masked_tint' requires 'render_method' to be 'opaque'",
    ),
    (
        "1.26.20",
        r#"{"texture": "x", "alpha_masked_tint": true}"#,
        "\"alpha_masked_tint\" requires a non-default \"tint_method\".",
    ),
    (
        "1.26.20",
        r#"{"texture": "x", "tint_method": "grass", "render_method": "blend", "alpha_masked_tint": true}"#,
        "\"alpha_masked_tint\" requires \"render_method\" to be \"opaque\".",
    ),
];

/// Each gate of a member is a legacy description's post-parse check at level 3 that fails the
/// component's load, which refuses the block.
#[test]
fn uv_lock_before_1_21_90_refuses_the_block() {
    let d = rejected(
        &with_components(
            "1.21.80",
            r#"{"minecraft:geometry": {"identifier": "geometry.x", "uv_lock": true}, "minecraft:material_instances": {"*": {"texture": "x"}}}"#,
        ),
        &context(),
    );
    expect(
        &d,
        invalid_value,
        Severity::Error,
        "Cannot use field \"uv_lock\" before 'format_version' 1.21.90 when 'minecraft:transformation' component was released.",
    );
}

#[test]
fn isotropic_before_1_21_70_refuses_the_block() {
    let d = rejected(
        &with_components(
            "1.21.60",
            r#"{"minecraft:geometry": "geometry.x", "minecraft:material_instances": {"*": {"texture": "x", "isotropic": true}}}"#,
        ),
        &context(),
    );
    expect(
        &d,
        invalid_value,
        Severity::Error,
        "'minecraft:material_instances' cannot use 'isotropic' member with 'format_version' < 1.21.70",
    );
}

#[test]
fn alpha_masked_tint_is_refused_where_the_game_refuses_it() {
    for (version, instance_json, text) in ALPHA_MASKED_TINT_REFUSALS {
        let text_of = |version: &str| {
            document(
                version,
                &format!(
                    r#"{{"description": {{"identifier": "demo:x"}}, "components": {{"minecraft:geometry": "geometry.x", "minecraft:material_instances": {{"*": {instance_json}}}}}}}"#
                ),
            )
        };
        // In a cereal document the instance's Cereal constraint fails the block; in
        // a legacy one the post-parse check does.
        let d = rejected(&text_of(version), &context());
        expect(&d, invalid_value, Severity::Error, text);
    }
}

/// The destruction particles post-parse check never reads the experiments: the gate is the
/// version alone, and a 1.21.90 document keeps `particle_count` without the toggle.
#[test]
fn particle_count_from_1_21_90_needs_no_toggle() {
    for cx in [context(), ucf()] {
        let block = loads(
            &with_components(
                "1.21.90",
                r#"{"minecraft:destruction_particles": {"particle_count": 20}}"#,
            ),
            &cx,
        );
        assert_eq!(
            block
                .components
                .get::<DestructionParticles>()
                .and_then(|p| p.particle_count),
            Some(20)
        );
        assert!(
            !block.diagnostics().iter().any(|f| invalid_value(&f.code)),
            "{:#?}",
            block.diagnostics()
        );
    }
}

#[test]
fn particle_count_below_1_21_90_refuses_the_block_even_with_the_toggle() {
    let d = rejected(
        &with_components(
            "1.21.80",
            r#"{"minecraft:destruction_particles": {"particle_count": 20}}"#,
        ),
        &ucf(),
    );
    expect(
        &d,
        invalid_value,
        Severity::Error,
        "Format version 1.21.90 is at least required to use particle_count and experimental creator features",
    );
}

/// A member the pack's engine knows is no finding.
#[test]
fn lava_flammable_in_a_pack_for_engine_1_26_50_is_no_finding() {
    let block = loads(
        &modern_components(
            r#"{"minecraft:flammable": {"catch_chance_modifier": 5, "destroy_chance_modifier": 20, "lava_flammable": "always"}}"#,
        ),
        // A pack whose engine knows the member (an older one gets `FieldSinceEngine`).
        &pack_version(1, 26, 50),
    );
    assert!(block.diagnostics().is_empty(), "{:#?}", block.diagnostics());
}

/// The validator of 1.26.60 does not gate `block_entity` as a whole.
#[test]
fn block_entity_needs_no_toggle_in_a_1_26_20_document() {
    let entity = modern_components(r#"{"minecraft:block_entity": {"dynamic_properties": true}}"#);
    let block = loads(&entity, &context());
    assert!(block.components.get::<BlockEntity>().is_some_and(
        bedrock_addon_family_block_server::component::BlockEntity::dynamic_properties
    ));
}

/// `instrument_sound` in a 1.26.20 document needs no toggle (the two toggle texts of the older
/// gate are no strings of 1.26.60).
#[test]
fn instrument_sound_needs_no_toggle_in_a_1_26_20_document() {
    let instrument = modern_components(
        r#"{"minecraft:instrument_sound": {"up": "note.bit", "down": "note.bell"}}"#,
    );
    let block = loads(&instrument, &context());
    assert_eq!(
        block.components.get::<InstrumentSound>().map(|i| i.0.len()),
        Some(2)
    );
}

#[test]
fn a_horizontal_multi_block_needs_upcoming_creator_features() {
    // Without Upcoming Creator Features: a horizontal direction.
    let text = modern(
        r#"{"description": {"identifier": "demo:door", "traits": {"minecraft:multi_block": {"enabled_states": ["minecraft:multi_block_part"], "direction": "north"}}},
        "components": {"minecraft:movable": {"movement_type": "popped"}}}"#,
    );
    let d = rejected(&text, &context());
    expect(
        &d,
        toggle_kind,
        Severity::Error,
        "Upcoming Creator Features experiment is required for trait 'minecraft:multi_block' for horizontal directions",
    );
}

/// `min`/`max` in a document of 1.26.60 or later need Upcoming Creator Features.
#[test]
fn min_and_max_from_1_26_60_need_upcoming_creator_features() {
    let min_max_box = document(
        "1.26.60",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:collision_box": [{"min": [0, 0, 0], "max": [16, 8, 16]}]}}"#,
    );
    let d = rejected(&min_max_box, &context());
    assert!(
        d.iter().any(|f| f.severity == Severity::Error
            && f.code.to_string()
                == r#"Upcoming Creator Features experiment is required to use "min"/"max" in "minecraft:collision_box" from version 1.26.60 and after"#),
        "{d:#?}"
    );
}

/// A box by `origin` and `size` needs no toggle in a 1.26.60 file.
#[test]
fn origin_and_size_need_no_toggle_from_1_26_60() {
    let origin_size = document(
        "1.26.60",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:collision_box": [{"origin": [-8, 0, -8], "size": [16, 8, 16]}]}}"#,
    );
    let _ = loads(&origin_size, &context());
}

/// The UCF validator of 1.26.60 does not check `block_entity` as a whole, `sound` or
/// `instrument_sound` ("Gone"; the two instrument texts are no strings of the
/// binary): a cereal block with them loads without the toggle.
#[test]
fn block_entity_sound_and_instrument_sound_need_no_toggle_from_1_26_20() {
    for components in [
        r#""minecraft:block_entity": {"dynamic_properties": true}"#,
        r#""minecraft:sound": "stone""#,
        r#""minecraft:instrument_sound": {"up": "note.bit"}"#,
    ] {
        for version in ["1.26.20", "1.26.60"] {
            let text = document(
                version,
                &format!(
                    r#"{{"description": {{"identifier": "demo:x"}}, "components": {{{components}}}}}"#
                ),
            );
            let _ = loads(&text, &context());
        }
    }
}

/// Below 1.26.20 the legacy registry decides: `sound` is released at 1.26.40 behind Upcoming
/// Creator Features.
#[test]
fn the_legacy_registry_gates_sound_and_reads_no_block_entity() {
    let legacy = |components: &str| {
        document(
            "1.21.0",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{{components}}}}}"#
            ),
        )
    };
    let sound = legacy(r#""minecraft:sound": "stone""#);
    let d = rejected(&sound, &context());
    assert!(
        error_texts(&d).iter().any(|t| t
            == "To use component 'minecraft:sound' in json formats earlier than 1.26.40, turn on the 'upcoming_creator_features' toggle in settings"),
        "{d:#?}"
    );
    let _ = loads(&sound, &ucf());
}

/// The game's vertical multi-blocks of 1.26.20, the snow-loggable one among them, need no
/// experiment.
#[test]
fn the_game_s_vertical_multi_blocks_need_no_toggle() {
    let _ = loads(&game_test_document("multi_block-1"), &context());
    let _ = loads(&game_test_document("multi_block-4"), &context());
}

/// A horizontal 1.26.40 multi-block needs Upcoming Creator Features (below
/// `HORIZONTAL_MULTI_BLOCK_RELEASE_VERSION`, 1.26.50).
#[test]
fn a_horizontal_1_26_40_multi_block_needs_upcoming_creator_features() {
    let horizontal = game_test_document("multi_block-2");
    let d = rejected(&horizontal, &context());
    assert!(
        error_texts(&d).iter().any(|t| t
            == "Upcoming Creator Features experiment is required for trait 'minecraft:multi_block' for horizontal directions"),
        "{d:#?}"
    );
    let _ = loads(&horizontal, &ucf());
}

/// A horizontal 1.26.50 multi-block with a `block_entity` loads without the toggle: the
/// multi-block and `block_entity` rule is gone.
#[test]
fn a_horizontal_1_26_50_multi_block_with_a_block_entity_needs_no_toggle() {
    let _ = loads(&game_test_document("multi_block-3"), &context());
}

/// The multi-block trait is released at 1.26.40 for the legacy path;
/// a cereal document needs no toggle.
#[test]
fn the_legacy_multi_block_trait_gate_names_1_26_40() {
    let trait_block = |version: &str| {
        document(
            version,
            r#"{"description": {"identifier": "demo:x", "traits": {"minecraft:multi_block": {"enabled_states": ["minecraft:multi_block_part"], "direction": "up"}}}, "components": {"minecraft:movable": {"movement_type": "popped"}}}"#,
        )
    };
    let d = rejected(&trait_block("1.26.19"), &context());
    let found = errors_at(
        &d,
        missing_toggles,
        "description/traits/minecraft:multi_block",
    );
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(
        found[0].code.to_string(),
        "To use trait 'minecraft:multi_block' in json formats earlier than 1.26.40, turn on the 'upcoming_creator_features' toggle in settings"
    );
    let _ = loads(&trait_block("1.26.20"), &context());
}

/// Each component of 1.26.60 behind Upcoming Creator Features is gated at its own path, in the
/// base and in a permutation.
#[test]
fn each_component_of_1_26_60_behind_the_toggle_is_gated_at_its_path() {
    for (key, value) in [
        ("minecraft:enchantment_power_transmitter", "true"),
        ("minecraft:vibration_properties", "{}"),
        ("minecraft:neighbor_change", "{}"),
    ] {
        let d = rejected(&newest(&format!(r#""{key}": {value}"#)), &context());
        assert_eq!(
            errors_at(&d, missing_toggles, &format!("components/{key}")).len(),
            1,
            "{key}: {d:#?}"
        );
        let permutation = document(
            "1.26.60",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{}}, "permutations": [{{"condition": "1", "components": {{"{key}": {value}}}}}]}}"#
            ),
        );
        let d = rejected(&permutation, &context());
        assert_eq!(
            errors_at(
                &d,
                missing_toggles,
                &format!("permutations/0/components/{key}")
            )
            .len(),
            1,
            "{key}: {d:#?}"
        );
    }
}

/// `min`/`max` boxes in a permutation need the toggle there too, told at the permutation's
/// component.
#[test]
fn min_and_max_in_a_permutation_need_upcoming_creator_features() {
    let min_max = document(
        "1.26.60",
        r#"{"description": {"identifier": "demo:x"}, "components": {}, "permutations": [{"condition": "1", "components": {"minecraft:collision_box": [{"min": [0, 0, 0], "max": [16, 8, 16]}]}}]}"#,
    );
    let d = rejected(&min_max, &context());
    assert_eq!(
        errors_at(
            &d,
            missing_toggles,
            "permutations/0/components/minecraft:collision_box"
        )
        .len(),
        1,
        "{d:#?}"
    );
}

/// The validator stops at its first failure: one toggle finding, whichever gates are passed.
#[test]
fn the_toggle_validator_reports_its_first_failure_alone() {
    let two = newest(
        r#""minecraft:enchantment_power_transmitter": true, "minecraft:neighbor_change": {}"#,
    );
    let d = rejected(&two, &context());
    assert_eq!(
        d.iter().filter(|f| missing_toggles(&f.code)).count(),
        1,
        "{d:#?}"
    );
    let horizontal = document(
        "1.26.40",
        r#"{"description": {"identifier": "demo:x", "traits": {"minecraft:multi_block": {"enabled_states": ["minecraft:multi_block_part"], "direction": "west"}}}, "components": {"minecraft:movable": {"movement_type": "popped"}, "minecraft:enchantment_power_transmitter": true}}"#,
    );
    let d = rejected(&horizontal, &context());
    let toggles: Vec<_> = d.iter().filter(|f| missing_toggles(&f.code)).collect();
    assert_eq!(toggles.len(), 1, "{d:#?}");
    assert!(
        toggles[0]
            .location
            .json_path
            .to_string()
            .ends_with("direction")
    );
}

/// `container` and `entity_storage` of a block entity need Upcoming Creator Features, each
/// told at its member.
#[test]
fn container_and_entity_storage_need_upcoming_creator_features() {
    for (member, value) in [
        ("container", r#"{"slot_count": 9}"#),
        ("entity_storage", "true"),
    ] {
        let d = rejected(
            &newest(&format!(
                r#""minecraft:block_entity": {{"{member}": {value}}}"#
            )),
            &context(),
        );
        assert_eq!(
            errors_at(
                &d,
                missing_toggles,
                &format!("components/minecraft:block_entity/{member}")
            )
            .len(),
            1,
            "{member}"
        );
    }
}

/// A legacy (below 1.26.20) horizontal
/// multi-block block without Upcoming Creator Features is refused by the trait registry's gate
/// alone (the registry releases the trait at 1.26.40):
/// the legacy read fails there, so the UCF validator's horizontal check does not run on it and
/// the block has one diagnostic, not two.
#[test]
fn a_legacy_horizontal_multi_block_without_the_toggle_has_one_finding() {
    let block = |version: &str| {
        document(
            version,
            r#"{"description": {"identifier": "demo:door", "traits": {"minecraft:multi_block": {"enabled_states": ["minecraft:multi_block_part"], "direction": "north", "parts": 2}}},
            "components": {"minecraft:movable": {"movement_type": "popped"}}}"#,
        )
    };
    let d = rejected(&block("1.21.0"), &context());
    // (`minecraft:movable` has its own legacy gate; the findings about the trait are counted.)
    let errors: Vec<_> = d
        .iter()
        .filter(|f| {
            f.severity == Severity::Error
                && f.location
                    .json_path
                    .to_string()
                    .contains("minecraft:multi_block")
        })
        .collect();
    assert_eq!(errors.len(), 1, "{d:#?}");
    assert_eq!(errors[0].code.id(), "core/turn_on_toggle_before");
    assert_eq!(
        errors[0].location.json_path.to_string(),
        "minecraft:block/description/traits/minecraft:multi_block"
    );
}

/// From 1.26.20 (no registry gate on the cereal path) the validator's horizontal check is the
/// one finding.
#[test]
fn a_horizontal_1_26_20_multi_block_without_the_toggle_has_the_validator_s_finding() {
    let block = |version: &str| {
        document(
            version,
            r#"{"description": {"identifier": "demo:door", "traits": {"minecraft:multi_block": {"enabled_states": ["minecraft:multi_block_part"], "direction": "north", "parts": 2}}},
            "components": {"minecraft:movable": {"movement_type": "popped"}}}"#,
        )
    };
    let d = rejected(&block("1.26.20"), &context());
    let errors: Vec<_> = d.iter().filter(|f| f.severity == Severity::Error).collect();
    assert_eq!(errors.len(), 1, "{d:#?}");
    assert_eq!(
        errors[0].code.to_string(),
        "Upcoming Creator Features experiment is required for trait 'minecraft:multi_block' for horizontal directions"
    );
}

/// engine-gated members newer than the pack's `min_engine_version` are
/// `FieldSinceEngine` warnings.
#[test]
fn members_newer_than_the_pack_s_engine_are_an_information() {
    // A base-game pack: `vertical_connections` is base-game only.
    let mut cx = pack_version(1, 26, 20);
    cx.is_base_game_pack = true;
    let since = |c: &Code| matches!(c.id(), "core/field_since_engine");
    let loaded = loads(
        &block(
            r#", "traits": {"minecraft:placement_direction": {"enabled_states": ["minecraft:sixteen_way_rotation"]}, "minecraft:connection": {"enabled_states": ["minecraft:vertical_connections"]}}"#,
            r#"{"minecraft:flammable": {"lava_flammable": "always"}}"#,
        )
        .replace("demo:x", "minecraft:x"),
        &cx,
    );
    let d = loaded.diagnostics();
    assert!(
        has_at(
            d,
            since,
            Severity::Info,
            "minecraft:placement_direction/enabled_states"
        ),
        "{d:#?}"
    );
    assert!(
        has_at(
            d,
            since,
            Severity::Info,
            "minecraft:connection/enabled_states"
        ),
        "{d:#?}"
    );
    assert!(
        has_at(
            d,
            since,
            Severity::Info,
            "minecraft:flammable/lava_flammable"
        ),
        "{d:#?}"
    );
}

/// The same member in a pack for an engine that knows it is no finding.
#[test]
fn an_engine_gated_member_the_pack_s_engine_knows_is_no_finding() {
    let newer = loads(
        &block(
            "",
            r#"{"minecraft:flammable": {"lava_flammable": "always"}}"#,
        ),
        &pack_version(1, 26, 50),
    );
    assert!(newer.diagnostics().is_empty(), "{:#?}", newer.diagnostics());
}

/// `instrument_sound` in a cereal document needs no toggle in 1.26.60 (the older gate and its two
/// texts are gone).
#[test]
fn instrument_sound_is_ungated_in_a_cereal_document() {
    let base = |version: &str| {
        document(
            version,
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:instrument_sound": {"up": "note.bassattack"}}}"#,
        )
    };
    // In a pack for engine 1.26.50, as vanilla's (an older pack gets `FieldSinceEngine`).
    let vanilla = pack_version(1, 26, 50);
    for version in ["1.26.30", "1.26.50"] {
        let loaded = loads(&base(version), &vanilla);
        assert!(
            loaded.diagnostics().is_empty(),
            "{version}: {:#?}",
            loaded.diagnostics()
        );
        assert!(loaded.components.get::<InstrumentSound>().is_some());
    }
}

/// `minecraft:sound` has its legacy gate up to 1.26.19, and none from 1.26.20.
#[test]
fn the_sound_gate_stops_at_1_26_20() {
    let with = |version: &str, payload: &str| document(version, payload);
    let sound =
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:sound": "stone"}}"#;
    let d = rejected(&with("1.26.19", sound), &context());
    assert_eq!(
        errors_at(&d, missing_toggles, "components/minecraft:sound").len(),
        1,
        "{d:#?}"
    );
    let _ = loads(&with("1.26.20", sound), &context());
}

/// A horizontal multi-block needs Upcoming Creator Features up to 1.26.49, not from 1.26.50.
#[test]
fn the_horizontal_multi_block_gate_stops_at_1_26_50() {
    let with = |version: &str, payload: &str| document(version, payload);
    let horizontal = r#"{"description": {"identifier": "demo:x", "traits": {"minecraft:multi_block": {"enabled_states": ["minecraft:multi_block_part"], "direction": "west"}}}, "components": {"minecraft:movable": {"movement_type": "popped"}}}"#;
    let d = rejected(&with("1.26.49", horizontal), &context());
    assert_eq!(
        errors_at(
            &d,
            missing_toggles,
            "description/traits/minecraft:multi_block/direction"
        )
        .len(),
        1,
        "{d:#?}"
    );
    let _ = loads(&with("1.26.50", horizontal), &context());
}

/// Without the experiment the component, whatever its value, needs Upcoming Creator Features.
#[test]
fn enchantment_power_transmitter_needs_upcoming_creator_features() {
    for n in [1, 2] {
        let text = game_test_document(&format!("power_transmitter-{n}"));
        {
            let d = rejected(&text, &context());
            assert!(
                error_texts(&d).iter().any(|t| t
                    == "To use 'minecraft:enchantment_power_transmitter', experimental creator features are required"),
                "{n}: {d:#?}"
            );
        }
    }
}

#[test]
fn vibration_properties_needs_upcoming_creator_features() {
    let d = rejected(&game_test_document("vibration-1"), &context());
    assert!(
        error_texts(&d).iter().any(|t| t
            == "To use 'minecraft:vibration_properties', experimental creator features are required"),
        "{d:#?}"
    );
}

#[test]
fn neighbor_change_needs_upcoming_creator_features() {
    let d = rejected(&game_test_document("neighbor_changed-2"), &context());
    assert!(
        error_texts(&d).iter().any(|t| t
            == "To use 'minecraft:neighbor_change', experimental creator features are required"),
        "{d:#?}"
    );
}

/// Without Upcoming Creator Features the block is not registered.
#[test]
fn entity_storage_without_the_toggle_refuses_the_block() {
    let d = rejected(&game_test_document("entity_storage-1"), &context());
    assert!(
        error_texts(&d).iter().any(|t| t
            == "To use 'entity_storage' in 'minecraft:block_entity', experimental creator features are required"),
        "{d:#?}"
    );
}

#[test]
fn a_container_without_the_toggle_refuses_the_block() {
    let d = rejected(&container(r#"{"slot_count": 27}"#), &context());
    assert!(
        error_texts(&d).iter().any(|t| t
            == "To use 'container' in 'minecraft:block_entity', experimental creator features are required"),
        "{d:#?}"
    );
}

/// `vibration_properties` has a legacy row, released at 1.26.60 behind Upcoming Creator
/// Features.
#[test]
fn a_legacy_vibration_properties_needs_upcoming_creator_features() {
    let vibration = document(
        "1.21.0",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:vibration_properties": {}}}"#,
    );
    let d = rejected(&vibration, &context());
    assert_eq!(
        errors_at(
            &d,
            missing_toggles,
            "components/minecraft:vibration_properties"
        )
        .len(),
        1,
        "{d:#?}"
    );
    assert!(
        loads(&vibration, &ucf())
            .components
            .get::<VibrationProperties>()
            .is_some()
    );
}

/// The multi-block trait is released by 1.26.20 (`multi_block-1`): gated below it only.
#[test]
fn the_multi_block_trait_below_1_26_20_needs_upcoming_creator_features() {
    let traits = with_traits;
    let toggles = missing_toggles;
    let d = rejected(
        &traits(
            r#"{"minecraft:multi_block": {"enabled_states": ["minecraft:multi_block_part"], "direction": "up"}}"#,
            "1.26.0",
        ),
        &context(),
    );
    assert!(
        d.iter().any(|f| toggles(&f.code)
            && f.code.to_string()
                == "To use trait 'minecraft:multi_block' in json formats earlier than 1.26.40, turn on the 'upcoming_creator_features' toggle in settings"),
        "{d:#?}"
    );
}

/// A block `demo:x` of `version` with `states`, and a permutation on `demo:b` when
/// `permutations`.
fn with_states(version: &str, states: &str, permutations: bool) -> String {
    let permutations = if permutations {
        r#", "permutations": [{"condition": "q.block_state('demo:b') == 1", "components": {}}]"#
    } else {
        ""
    };
    document(
        version,
        &format!(
            r#"{{"description": {{"identifier": "demo:x", "states": {states}}}, "components": {{}}{permutations}}}"#
        ),
    )
}

/// A 1.19.50 block's states are dropped.
#[test]
fn the_states_of_a_1_19_50_block_are_dropped() {
    let block = loads(
        &with_states("1.19.50", r#"{"demo:b": [false, true]}"#, false),
        &context(),
    );
    assert!(block.description.states.is_empty());
    assert!(
        block
            .diagnostics()
            .iter()
            .any(|f| matches!(f.code.id(), "core/dropped_field"))
    );
}

/// A 1.19.60 block with states is refused; with none it loads.
#[test]
fn custom_states_need_1_19_70() {
    let d = rejected(
        &with_states("1.19.60", r#"{"demo:b": [false, true]}"#, false),
        &context(),
    );
    assert!(
        has(
            &d,
            |c| matches!(c.id(), "block_server/custom_properties_version"),
            Severity::Error,
            "To use custom block properties, use format version 1.19.70 or higher"
        ),
        "{d:#?}"
    );
    loads(&with_states("1.19.60", "{}", false), &context());
}

/// A 1.19.60 block's permutations are skipped, with vanilla's text (its typo kept).
#[test]
fn permutations_of_a_1_19_60_block_are_skipped() {
    let block = loads(&with_states("1.19.60", "{}", true), &context());
    assert!(block.permutations.is_empty());
    assert!(
        block
            .diagnostics()
            .iter()
            .any(|f| f.code.to_string().contains("format verison 1.19.70"))
    );
}

/// With the legacy creator features the states and permutations of 1.19.50 and 1.19.60 load.
#[test]
fn states_and_permutations_before_1_19_70_load_for_an_allow_listed_pack() {
    for (version, permutations) in [("1.19.50", false), ("1.19.60", false), ("1.19.60", true)] {
        let block = loads(
            &with_states(version, r#"{"demo:b": [false, true]}"#, permutations),
            &allow_listed(),
        );
        assert_eq!(block.description.states.len(), 1, "{version}");
        assert_eq!(
            block.permutations.len(),
            usize::from(permutations),
            "{version}"
        );
    }
}
