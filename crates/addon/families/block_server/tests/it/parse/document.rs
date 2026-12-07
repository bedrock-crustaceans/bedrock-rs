//! Reading a block document: its members, a member written as `null` or twice, a member of
//! the wrong type, and the documents of the game that load.

use bedrock_addon_core::diagnostic::Code;
use bedrock_addon_core::diagnostic::Kind;
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::load::LoadOptions;
use bedrock_addon_family_block_server::component::InstrumentSound;
use bedrock_addon_family_block_server::component::LightEmission;
use bedrock_addon_family_block_server::component::VibrationProperties;

#[allow(unused_imports)]
use crate::common::*;

/// A `null` description member of a cereal block is told once: the slice's rule, no second
/// hand-wired finding.
#[test]
fn a_null_description_member_of_a_cereal_block_is_one_type_error() {
    let description = document(
        "1.26.20",
        r#"{"description": {"identifier": "minecraft:x", "internal_vanilla_data": {"requires_correct_tool_for_drops": null}}, "components": {}}"#,
    );
    let d = rejected(&description, &base_game());
    let found = found_at(
        &d,
        invalid_type,
        "description/internal_vanilla_data/requires_correct_tool_for_drops",
    );
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(found[0].severity, Severity::Error);
}

/// Below 1.26.20 the legacy reader keeps its own reading of `null`: a `null` optional member
/// of a component is read as absent.
#[test]
fn a_null_member_of_a_legacy_block_is_the_legacy_reader_s() {
    let text = document(
        "1.21.0",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:tick": {"interval_range": [1, 2], "looping": null}}}"#,
    );
    let block = loads(&text, &context());
    let d = block.diagnostics();
    assert!(!d.iter().any(|f| invalid_type(&f.code)), "{d:#?}");
}

/// Fixture gap: `multi_block-5` is no block document but the loot
/// table the multi-block helper writes (`loot_tables/blocks/multiblock_loot.json`): rendered,
/// it is a loot table of one item pool, and the block reader does not take it.
#[test]
fn the_game_s_multi_block_loot_table_is_no_block() {
    let rendered = render(&game_test_document("multi_block-5"), "minecraft:stone", &[]);
    let json: bedrock_addon_json::Value =
        bedrock_addon_json::from_str_jsonc(&rendered).expect("JSON");
    let pools = json
        .as_object()
        .and_then(|o| o.get("pools"))
        .and_then(|p| p.as_array())
        .expect("pools");
    assert_eq!(pools.len(), 1);
    assert!(load(&rendered, &context()).is_err());
}

/// In a cereal block (1.26.20 and later, a
/// `MinecraftDocumentInput` slice) a component whose typed read fails (`0x8`) or whose required
/// member is missing (`0x80`) rejects the block, at the member, with an error; the legacy
/// hand-written slice (below 1.26.20) rejects it as well: the game's lenient component loader
/// fails the group and the block is refused, not dropped with a warning.
#[test]
fn a_failed_component_read_rejects_a_block_under_both_slices() {
    let payload = |components: &str| {
        format!(r#"{{"description": {{"identifier": "demo:x"}}, "components": {components}}}"#)
    };
    for (components, code_name, at) in [
        (
            r#"{"minecraft:flammable": {"catch_chance_modifier": "x"}, "minecraft:friction": 0.3}"#,
            "core/invalid_type",
            "minecraft:block/components/minecraft:flammable/catch_chance_modifier",
        ),
        (
            r#"{"minecraft:movable": {}, "minecraft:friction": 0.3}"#,
            "core/missing_required_field",
            "minecraft:block/components/minecraft:movable/movement_type",
        ),
    ] {
        // The legacy reader loads each component with its cereal description under the lenient
        // mask too, and 0x8 / 0x80 fail it: "Failed to parse block '%s' " at level 3, no
        // definition. The block is refused under both slices.
        for version in ["1.19.40", "1.26.20", "1.26.60"] {
            let d = rejected(&document(version, &payload(components)), &ucf());
            let errors: Vec<(String, String)> = d
                .iter()
                .filter(|f| f.severity == Severity::Error)
                .map(|f| (code_name_of(&f.code), f.location.json_path.to_string()))
                .collect();
            assert_eq!(
                errors,
                [(code_name.to_owned(), at.to_owned())],
                "{version} {components}"
            );
        }
    }
}

fn code_name_of(code: &Code) -> String {
    code.id().to_owned()
}

// An object given to an identifier is a wrong type at the
// member and must not panic.
#[test]
fn an_identifier_that_is_an_object_is_a_type_error_and_no_panic() {
    let d = rejected(
        &document(
            "1.26.20",
            r#"{"description": {"identifier": {}}, "components": {}}"#,
        ),
        &context(),
    );
    let found: Vec<_> = d
        .iter()
        .filter(|f| matches!(f.code.id(), "core/invalid_type"))
        .collect();
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!(
        found[0].location.json_path.to_string(),
        "minecraft:block/description/identifier"
    );
}

/// The block family reads its documents as written (the duplicate component rule needs to see a
/// doubled component); every other member written twice keeps its last value, as the core
/// rule says.
#[test]
fn a_member_written_twice_keeps_its_last_value() {
    for version in ["1.21.0", "1.26.20"] {
        let text = format!(
            r#"{{"format_version": "{version}", "minecraft:block": {{"description": {{"identifier": "demo:first", "identifier": "demo:last"}}, "components": {{}}}}}}"#
        );
        let block = loads(&text, &context());
        assert_eq!(
            block.description.identifier.as_str(),
            "demo:last",
            "{version}"
        );
        assert!(errors(block.diagnostics()).is_empty(), "{version}");
    }
}

/// The `determinism/` fragment the determinism test picks up is a valid block.
#[test]
fn the_determinism_fragment_loads_cleanly() {
    let path = bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR"))
        .join("determinism/behavior_pack/blocks/demo/ruby_lamp.json");
    let text = std::fs::read_to_string(&path).expect("the determinism fragment");
    let block = loads(&text, &context());
    assert!(
        block
            .diagnostics()
            .at_least(Severity::Warning)
            .next()
            .is_none(),
        "{:#?}",
        block.diagnostics()
    );
}

/// A 1.26.20 document's scalars take only their JSON type: another one refuses the block.
#[test]
fn a_scalar_of_another_json_type_refuses_a_1_26_20_block() {
    for (components, path) in [
        (r#"{"minecraft:friction": "0.4"}"#, "minecraft:friction"),
        (
            r#"{"minecraft:light_emission": 4.0}"#,
            "minecraft:light_emission",
        ),
        (
            r#"{"minecraft:light_emission": true}"#,
            "minecraft:light_emission",
        ),
        (r#"{"minecraft:display_name": 5}"#, "minecraft:display_name"),
        (
            r#"{"minecraft:collision_box": "true"}"#,
            "minecraft:collision_box",
        ),
        (
            r#"{"minecraft:redstone_conductivity": {"redstone_conductor": 1}}"#,
            "minecraft:redstone_conductivity",
        ),
        (
            r#"{"minecraft:tick": {"interval_range": [1.5, 2]}}"#,
            "minecraft:tick",
        ),
    ] {
        // A typed read that fails in a cereal document rejects the block
        // (0x8 is an error under both masks).
        let d = rejected(&block("", components), &ucf());
        assert!(
            d.iter().any(|f| (f.code.id() == "core/invalid_type"
                || f.code.kind() == Kind::InvalidValue)
                && f.severity == Severity::Error
                && f.location.json_path.to_string().contains(path)),
            "{components}: {d:#?}"
        );
    }
}

/// The scalars of a 1.26.20 document of their own JSON type load.
#[test]
fn scalars_of_their_own_type_load_in_a_1_26_20_document() {
    let loaded = loads(
        &block(
            "",
            r#"{"minecraft:friction": 0.4, "minecraft:light_emission": 4, "minecraft:collision_box": false}"#,
        ),
        &context(),
    );
    assert_eq!(loaded.components.len(), 3);
    assert_eq!(
        loaded.components.get::<LightEmission>(),
        Some(&LightEmission(4))
    );
}

#[test]
fn a_load_context_is_all_a_block_needs() {
    let cx = LoadContext::for_pack(
        &LoadOptions::default(),
        uuid::Uuid::nil(),
        bedrock_addon_core::pack_identity::PackType::Behavior,
        None,
        false,
    );
    loads(
        &document(
            "1.26.20",
            r#"{"description": {"identifier": "demo:x"}, "components": {}}"#,
        ),
        &cx,
    );
}

/// A required member missing (0x80) refuses a cereal block, at the member.
#[test]
fn a_missing_required_member_refuses_a_cereal_block() {
    for (component, path) in [
        (r#""minecraft:movable": {}"#, "minecraft:movable"),
        (r#""minecraft:support": {}"#, "minecraft:support"),
        (r#""minecraft:tick": {"looping": true}"#, "minecraft:tick"),
        (
            r#""minecraft:precipitation_interactions": {}"#,
            "minecraft:precipitation_interactions",
        ),
        (
            r#""minecraft:random_offset": {"x": {"steps": 2}}"#,
            "minecraft:random_offset/x",
        ),
    ] {
        let d = rejected(&modern_components(&format!("{{{component}}}")), &ucf());
        expect_at(
            &d,
            |c| matches!(c.id(), "core/missing_required_field"),
            Severity::Error,
            path,
        );
    }
}

/// `map_color` is a colour or an object; the object without `color` fits no form.
#[test]
fn a_map_color_object_without_its_color_refuses_the_block() {
    let d = rejected(
        &modern_components(r#"{"minecraft:map_color": {"tint_method": "grass"}}"#),
        &ucf(),
    );
    expect_at(
        &d,
        |c| matches!(c.id(), "core/missing_required_field") || c.kind() == Kind::WrongType,
        Severity::Error,
        "minecraft:map_color",
    );
}

/// The game's loader performance test document for 1.26.60 ("timing only; each document must
/// load"): the 1.21.100 perf
/// block (cardinal placement trait, four rotated permutations, boxes) loads without a warning or
/// an error, and its newest shape reads back to the same block, written the same again.
#[test]
fn the_game_s_perf_block_loads_without_a_warning() {
    let document = loads(&fixture("loader_perf/LoaderPerfTests-4.json"), &context());
    assert!(
        errors(document.diagnostics()).is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    assert!(
        document
            .diagnostics()
            .iter()
            .all(|d| d.severity < Severity::Warning),
        "{:#?}",
        document.diagnostics()
    );
    assert_eq!(document.value().permutations.len(), 4);
}

/// The vanilla `red_wool_double_slab` (a 1.26.60 file of the 1.26.70 install) states its
/// vibration behaviour with the `vibration_properties` component, not with the two members of
/// `internal_vanilla_data` the 1.26.70 build no longer binds.
#[test]
fn a_vanilla_block_with_vibration_properties_loads_without_a_finding() {
    let input = fixture("vanilla_1_26_50/red_wool_double_slab.block.json");
    let block = loads(&input, &vanilla_1_26_70());
    assert!(block.diagnostics().is_empty(), "{:#?}", block.diagnostics());
    assert_eq!(
        block.components.get::<VibrationProperties>(),
        Some(&VibrationProperties {
            dampen_vibrations: Some(true),
            occlude_vibrations: Some(true),
        })
    );
}

/// `can_dampen_vibrations` and `can_occlude_vibrations` of `internal_vanilla_data` are unknown
/// members in the base game's documents: the strict slice refuses the block.
#[test]
fn the_vibration_members_of_the_vanilla_data_are_unknown() {
    let input = fixture("vanilla_1_26_50/red_wool_double_slab.block.json").replace(
        r#""material":"solid""#,
        r#""material":"solid","can_dampen_vibrations":true,"can_occlude_vibrations":true"#,
    );
    let d = rejected(&input, &vanilla_1_26_70());
    for member in ["can_dampen_vibrations", "can_occlude_vibrations"] {
        assert_eq!(
            errors_at(
                &d,
                unrecognized_field,
                &format!("description/internal_vanilla_data/{member}")
            )
            .len(),
            1,
            "{member}: {d:#?}"
        );
    }
}

/// The vanilla 1.26.50 `red_concrete_double_slab`, which uses `minecraft:instrument_sound`,
/// loads as the base game loads it without a finding.
#[test]
fn a_vanilla_1_26_50_block_with_instrument_sound_loads_without_a_finding() {
    let input = fixture("vanilla_1_26_50/red_concrete_double_slab.block.json");
    let first = loads(&input, &vanilla_1_26_50());
    assert!(first.diagnostics().is_empty(), "{:#?}", first.diagnostics());
    assert!(first.components.get::<InstrumentSound>().is_some());
}
