//! The components and description members as they read: their values, their defaults and the
//! components of 1.26.60.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_block_server::MaterialType;
use bedrock_addon_family_block_server::StateValues;
use bedrock_addon_family_block_server::VanillaBlockData;
use bedrock_addon_family_block_server::component::AcceptsConnections;
use bedrock_addon_family_block_server::component::BlockEntity;
use bedrock_addon_family_block_server::component::ChestObstruction;
use bedrock_addon_family_block_server::component::CollisionBox;
use bedrock_addon_family_block_server::component::ConnectionRule;
use bedrock_addon_family_block_server::component::CraftingTable;
use bedrock_addon_family_block_server::component::DestructibleByMining;
use bedrock_addon_family_block_server::component::Direction;
use bedrock_addon_family_block_server::component::EnchantmentPowerTransmitter;
use bedrock_addon_family_block_server::component::EntityFallOn;
use bedrock_addon_family_block_server::component::Flammable;
use bedrock_addon_family_block_server::component::JukeboxPlaylistSource;
use bedrock_addon_family_block_server::component::Leashable;
use bedrock_addon_family_block_server::component::LiquidDetection;
use bedrock_addon_family_block_server::component::NeighborChange;
use bedrock_addon_family_block_server::component::NeighborChangeDirection;
use bedrock_addon_family_block_server::component::ObstructionRule;
use bedrock_addon_family_block_server::component::PrecipitationBehavior;
use bedrock_addon_family_block_server::component::PrecipitationInteractions;
use bedrock_addon_family_block_server::component::RandomOffset;
use bedrock_addon_family_block_server::component::RedstoneConductivity;
use bedrock_addon_family_block_server::component::RedstoneConsumer;
use bedrock_addon_family_block_server::component::RedstoneProducer;
use bedrock_addon_family_block_server::component::Tick;
use bedrock_addon_family_block_server::component::VibrationProperties;

#[allow(unused_imports)]
use crate::common::*;

/// A 1.26.70 `destructible_by_mining` reads `base_time_to_destroy` and the item-specific speeds
/// beside it.
#[test]
fn destructible_by_mining_reads_base_time_to_destroy_at_1_26_70() {
    let block = loads(
        &newest(
            r#""minecraft:destructible_by_mining": {"base_time_to_destroy": 0.75, "item_specific_speeds": [{"item": "minecraft:diamond_pickaxe", "destroy_speed": 2}]}"#,
        ),
        &context(),
    );
    let Some(DestructibleByMining::Params(mining)) = block.components.get::<DestructibleByMining>()
    else {
        panic!("{:#?}", block.components.get::<DestructibleByMining>());
    };
    assert_eq!(mining.base_time_to_destroy.to_bits(), 0.75_f32.to_bits());
    assert_eq!(mining.item_specific_speeds.len(), 1);
}

/// `show_ui_on_interaction` of a block entity's container is read in every cereal document,
/// and written back as the document has it.
#[test]
fn container_show_ui_on_interaction_reads() {
    for version in ["1.26.20", "1.26.70"] {
        let text = document(
            version,
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:block_entity": {"container": {"slot_count": 9, "show_ui_on_interaction": false}}}}"#,
        );
        let block = loads(&text, &ucf());
        let shown = block
            .components
            .get::<BlockEntity>()
            .and_then(|entity| entity.container.as_ref())
            .and_then(|container| container.show_ui_on_interaction);
        assert_eq!(shown, Some(false), "{version}");
        let written = block.to_json().expect("a text");
        assert!(
            written.contains(r#""show_ui_on_interaction": false"#),
            "{version}: {written}"
        );
    }
}

/// `title` of a container is read in a 1.26.60 document (its container type is the 1.26.20 one).
#[test]
fn container_title_reads_at_1_26_60() {
    let text = document(
        "1.26.60",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:block_entity": {"container": {"slot_count": 9, "title": "demo.title"}}}}"#,
    );
    let block = loads(&text, &context());
    assert!(warnings(block.diagnostics()).is_empty());
    let container = block
        .components
        .get::<BlockEntity>()
        .and_then(|entity| entity.container.as_ref())
        .expect("the container");
    assert_eq!(container.title.as_deref(), Some("demo.title"));
}

/// `minecraft:jukebox_playlist_source` is an empty object.
#[test]
fn jukebox_playlist_source_reads_at_1_26_70() {
    let block = loads(
        &newest(r#""minecraft:jukebox_playlist_source": {}"#),
        &ucf(),
    );
    assert!(block.components.get::<JukeboxPlaylistSource>().is_some());
}

/// `power_transmitter-1..3`: with the experiment all three load; `true` and `false` are the
/// component's value.
#[test]
fn enchantment_power_transmitter_reads_its_value() {
    for (n, value) in [(1, Some(true)), (2, Some(false)), (3, None)] {
        let text = game_test_document(&format!("power_transmitter-{n}"));
        let block = loads(&text, &ucf());
        assert_eq!(
            block
                .components
                .get::<EnchantmentPowerTransmitter>()
                .map(|c| c.0),
            value,
            "{n}"
        );
    }
}

/// `vibration-1/-2`: both members, each `false` when absent.
#[test]
fn vibration_properties_reads_its_members_and_defaults_to_false() {
    let text = game_test_document("vibration-1");
    let block = loads(&text, &ucf());
    let v = block
        .components
        .get::<VibrationProperties>()
        .expect("the component");
    assert!(v.dampen_vibrations() && v.occlude_vibrations());
    assert!(!VibrationProperties::default().dampen_vibrations());
    assert!(!VibrationProperties::default().occlude_vibrations());
    let _ = loads(&game_test_document("vibration-2"), &context());
}

/// `neighbor_changed-1..6`: the directions, allowed in permutations; `{all}` when absent.
#[test]
fn neighbor_change_reads_its_directions_and_defaults_to_all() {
    for n in 1..=6 {
        let _ = loads(
            &game_test_document(&format!("neighbor_changed-{n}")),
            &ucf(),
        );
    }
    let down = loads(&game_test_document("neighbor_changed-2"), &ucf());
    assert_eq!(
        down.components
            .get::<NeighborChange>()
            .expect("the component")
            .neighbor_directions(),
        [NeighborChangeDirection::Down]
    );
    assert_eq!(
        NeighborChange::default().neighbor_directions(),
        [NeighborChangeDirection::All]
    );
}

/// `entity_storage-1`: with Upcoming Creator Features the block loads with `entity_storage`,
/// which is `false` when absent.
#[test]
fn entity_storage_reads_and_defaults_to_false() {
    let text = game_test_document("entity_storage-1");
    let block = loads(&text, &ucf());
    let entity = block
        .components
        .get::<BlockEntity>()
        .expect("the component");
    assert!(entity.entity_storage());
    assert!(!BlockEntity::default().entity_storage());
}

/// `container {slot_count, title}` of a block entity (in the 1.26.20 component already, the
/// game's schema) reads with Upcoming Creator Features.
#[test]
fn a_container_and_its_rules() {
    let block = loads(
        &container(r#"{"slot_count": 27, "title": "demo.chest"}"#),
        &ucf(),
    );
    let entity = block
        .components
        .get::<BlockEntity>()
        .expect("the component");
    let data = entity.container.as_ref().expect("a container");
    assert_eq!(data.slot_count, 27);
}

/// Without its required `slot_count` the component's typed read fails: the strict reader
/// rejects the block.
#[test]
fn a_container_without_a_slot_count_refuses_the_block() {
    let d = rejected(&container("{}"), &ucf());
    assert!(
        d.iter()
            .any(|f| matches!(f.code.id(), "core/missing_required_field")
                && f.severity == Severity::Error
                && f.location
                    .json_path
                    .to_string()
                    .ends_with("minecraft:block_entity/container/slot_count")),
        "{d:#?}"
    );
}

/// A base-game block's `internal_vanilla_data` with one archetype loads.
#[test]
fn internal_vanilla_data_of_one_archetype_loads_in_the_base_game() {
    let one = loads(&game_test_document("loader-11"), &base_game());
    assert!(one.description.internal_vanilla_data.is_some());
}

/// `requires_correct_tool_for_drops` is read as written and is `false` when absent.
#[test]
fn requires_correct_tool_for_drops_defaults_to_false() {
    let truthy = loads(&game_test_document("loader-12"), &base_game());
    let data = truthy
        .description
        .internal_vanilla_data
        .clone()
        .expect("data");
    assert!(data.requires_correct_tool_for_drops());
    let absent = loads(&game_test_document("loader-13"), &base_game());
    let data = absent
        .description
        .internal_vanilla_data
        .clone()
        .expect("data");
    assert!(!data.requires_correct_tool_for_drops());
}

/// The constructor's `block_id` is −1 and its `material` dirt.
#[test]
fn vanilla_block_data_defaults_to_no_block_id_and_dirt() {
    let defaults = VanillaBlockData::default();
    assert_eq!(defaults.block_id(), -1);
    assert_eq!(defaults.material(), MaterialType::Dirt);
}

/// `connection_rule.accepts_connections_from` is `all`, `enabled_directions` all four, and
/// `chest_obstruction.obstruction_rule` `shape`.
#[test]
fn connection_rule_and_chest_obstruction_default_as_the_game_does() {
    let rule = ConnectionRule::default();
    assert_eq!(rule.accepts_connections_from(), AcceptsConnections::All);
    assert_eq!(
        rule.enabled_directions(),
        [
            Direction::South,
            Direction::North,
            Direction::East,
            Direction::West
        ]
    );
    assert_eq!(
        ChestObstruction::default().obstruction_rule(),
        ObstructionRule::Shape
    );
}

#[test]
fn snowlogging_reads_in_either_spelling_without_a_finding() {
    for spelling in ["snowlogging", "snow_log_no_collision"] {
        let text = document(
            "1.21.120",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{"minecraft:precipitation_interactions": {{"precipitation_behavior": "{spelling}"}}}}}}"#
            ),
        );
        let block = loads(&text, &context());
        assert!(
            block.diagnostics().is_empty(),
            "{spelling}: {:#?}",
            block.diagnostics()
        );
        assert_eq!(
            block
                .components
                .get::<PrecipitationInteractions>()
                .map(|p| p.precipitation_behavior),
            Some(PrecipitationBehavior::Snowlogging),
            "{spelling}"
        );
    }
}

/// The defaults vanilla applies to an absent member are the accessors'.
#[test]
fn an_absent_member_reads_as_its_default_through_the_accessor() {
    let all: String = SPARSE[..15]
        .iter()
        .filter(|(what, ..)| {
            !what.starts_with("placement_filter")
                && *what != "redstone_producer"
                && *what != "redstone_conductivity with redstone_conductor"
        })
        .map(|(_, _, component)| *component)
        .chain([r#""minecraft:collision_box": {}"#])
        .collect::<Vec<_>>()
        .join(", ");
    let document = loads(&vanilla_block("", &all), &everything());
    let components = &document.value().components;

    let conductivity = components.get::<RedstoneConductivity>().unwrap();
    assert_eq!(conductivity.redstone_conductor, None);
    assert_eq!(conductivity.allows_wire_to_step_down, None);
    assert!(!conductivity.redstone_conductor());
    assert!(conductivity.allows_wire_to_step_down());

    let consumer = components.get::<RedstoneConsumer>().unwrap();
    assert_eq!(
        (consumer.min_power(), consumer.propagates_power()),
        (0, false)
    );
    let producer = loads(&vanilla_block("", SPARSE[3].2), &everything());
    let producer = producer
        .value()
        .components
        .get::<RedstoneProducer>()
        .unwrap();
    assert_eq!(producer.transform_relative, None);
    assert!(producer.transform_relative());

    let Some(Flammable::Params(flammable)) = components.get::<Flammable>() else {
        panic!("the object form");
    };
    assert_eq!(flammable.catch_chance_modifier(), 5);
    assert_eq!(flammable.destroy_chance_modifier(), 20);

    let offset = components.get::<RandomOffset>().unwrap();
    assert_eq!(offset.x.as_ref().unwrap().steps(), 0);
    assert!(components.get::<Tick>().unwrap().looping());
    assert_eq!(
        components
            .get::<EntityFallOn>()
            .unwrap()
            .min_fall_distance(),
        0.0
    );
    assert_eq!(
        components.get::<Leashable>().unwrap().offset(),
        [0.0, 0.25, 0.0]
    );
    assert_eq!(components.get::<CraftingTable>().unwrap().table_name(), "");
    let detection = components.get::<LiquidDetection>().unwrap();
    assert!(!detection.detection_rules[0].can_contain_liquid());
    assert!(!detection.detection_rules[0].use_liquid_clipping());
    assert!(
        !components
            .get::<BlockEntity>()
            .unwrap()
            .dynamic_properties()
    );

    // The 1.26.70 step gives the omitted box its corners, the full block.
    let Some(CollisionBox::Boxes(collision)) = components.get::<CollisionBox>() else {
        panic!("the list form");
    };
    assert_eq!(collision.len(), 1);
    assert_eq!(collision[0].corners(), ([0.0; 3], [16.0; 3]));
}

/// Absent, an optional member of `internal_vanilla_data` takes its default.
#[test]
fn an_absent_optional_member_of_a_cereal_block_is_none() {
    let mut base_game = context();
    base_game.is_base_game_pack = true;
    let absent = document(
        "1.26.20",
        r#"{"description": {"identifier": "minecraft:x", "internal_vanilla_data": {}}, "components": {}}"#,
    );
    let data = loads(&absent, &base_game)
        .description
        .internal_vanilla_data
        .clone()
        .unwrap();
    assert_eq!(data.requires_correct_tool_for_drops, None);
}

/// A multi-block without `parts` has two, and its part state the values 0 and 1.
#[test]
fn a_multi_block_has_two_parts_by_default() {
    let block = loads(
        &modern(
            r#"{"description": {"identifier": "demo:door", "traits": {"minecraft:multi_block": {"enabled_states": ["minecraft:multi_block_part"], "direction": "down"}}},
        "components": {"minecraft:movable": {"movement_type": "popped"}}}"#,
        ),
        &ucf(),
    );
    assert_eq!(
        block
            .description
            .traits
            .multi_block
            .as_ref()
            .map(bedrock_addon_family_block_server::MultiBlock::parts),
        Some(2)
    );
    assert_eq!(
        block.states_with_traits().get("minecraft:multi_block_part"),
        Some(&StateValues::range(0, 1))
    );
}

/// A base-game block reads them.
#[test]
fn base_game_members_are_read_in_the_base_game() {
    let components = BASE_GAME_MEMBERS;
    let mut base_game = ucf();
    base_game.is_base_game_pack = true;
    let vanilla = loads(
        &document(
            "1.26.20",
            &format!(
                r#"{{"description": {{"identifier": "minecraft:x"}}, "components": {components}}}"#
            ),
        ),
        &base_game,
    );
    assert!(
        vanilla
            .components
            .get::<ConnectionRule>()
            .unwrap()
            .vanilla_connections_from
            .is_some()
    );
}

/// A base-game block reads `block_id` and `material`.
#[test]
fn internal_vanilla_data_is_read_in_the_base_game() {
    let mut base_game = context();
    base_game.is_base_game_pack = true;
    let vanilla = document(
        "1.26.20",
        r#"{"description": {"identifier": "minecraft:x", "internal_vanilla_data": {"block_id": 7, "material": "solid_plant"}}, "components": {}}"#,
    );
    let data = loads(&vanilla, &base_game)
        .description
        .internal_vanilla_data
        .clone()
        .unwrap();
    assert_eq!(data.block_id, Some(7));
    assert_eq!(
        data.material,
        Some(bedrock_addon_family_block_server::MaterialType::SolidPlant)
    );
}

/// States of bools, an integer range, mixed values and strings load.
#[test]
fn states_of_every_kind_load() {
    let ok = block(
        r#", "states": {"demo:a": [false, true], "demo:b": {"values": {"min": 0, "max": 15}}, "demo:c": {"values": ["x", 1, true]}, "demo:d": ["n", "s"]}"#,
        "{}",
    );
    let loaded = loads(&ok, &context());
    assert_eq!(
        loaded.description.states["demo:b"],
        StateValues::range(0, 15)
    );
    assert_eq!(
        loaded.description.states["demo:a"],
        StateValues::Bools(vec![false, true])
    );
}

/// The states a trait enables are the block's states, and count in its permutations.
#[test]
fn the_states_of_a_trait_are_the_block_s() {
    let traits = with_traits;
    let loaded = loads(
        &traits(
            r#"{"minecraft:connection": {"enabled_states": ["minecraft:cardinal_connections"]}, "minecraft:placement_position": {"enabled_states": ["minecraft:vertical_half"]}}"#,
            "1.26.20",
        ),
        &context(),
    );
    let states = loaded.states_with_traits();
    assert_eq!(
        states.get("minecraft:connection_north"),
        Some(&StateValues::bools())
    );
    assert!(states.contains_key("minecraft:vertical_half"));
    assert_eq!(loaded.permutation_count(), 2 * 2 * 2 * 2 * 2);
}
