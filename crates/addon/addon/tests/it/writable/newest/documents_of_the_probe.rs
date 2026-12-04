//! More small documents of some document types, probed in full beside the one of the list
//! of document types.

/// More small documents of a family, probed in full like the one of the list: the members
/// whose faults this probe found in the vanilla files, so that they are probed on a machine
/// without the corpus.
pub(super) fn documents_of_the_probe(family: &str) -> &'static [&'static str] {
    match family {
        "item" => &[
            r#"{"format_version": "1.21.0", "minecraft:item": {"description": {"identifier": "demo:y"}, "components": {"minecraft:cooldown": {"category": "x", "duration": 1.5}, "minecraft:food": {"nutrition": 4, "saturation_modifier": 0.6}, "minecraft:use_modifiers": {"use_duration": 1.6, "movement_modifier": 0.35}, "minecraft:icon": "stick", "minecraft:display_name": {"value": "Y"}, "minecraft:tags": {"tags": ["a"]}, "minecraft:durability": {"max_durability": 10}, "minecraft:throwable": {"launch_power_scale": 1.5, "max_launch_power": 2.5}}}}"#,
            r#"{"format_version": "1.10.0", "minecraft:item": {"description": {"identifier": "demo:z"}, "components": {"minecraft:max_damage": 10, "minecraft:use_duration": 32, "minecraft:food": {"nutrition": 2, "saturation_modifier": "low", "using_converts_to": "bowl", "effects": [{"name": "regeneration", "chance": 1.0, "duration": 5, "amplifier": 1}]}, "minecraft:seed": {"crop_result": "wheat"}}}}"#,
        ],
        "trade_table" => &[
            r#"{"tiers": [{"total_exp_required": 0, "groups": [{"num_to_select": 1, "trades": [{"wants": [{"item": "minecraft:emerald", "quantity": {"min": 1, "max": 3}, "price_multiplier": 0.05}], "gives": [{"choice": [{"item": "minecraft:book", "quantity": 2, "functions": [{"function": "enchant_book_for_trading", "base_cost": 2, "base_random_cost": 5, "per_level_random_cost": 10, "per_level_cost": 3}]}, {"item": "minecraft:bread", "filters": {"test": "is_biome", "value": 4}}]}], "trader_exp": 2, "max_uses": 12, "reward_exp": true, "weight": 4}, {"wants": [{"item": "minecraft:emerald"}], "gives": [{"item": "minecraft:cookie", "quantity": [2, 4]}]}]}]}]}"#,
        ],
        "animation" => &[
            r#"{"format_version": "1.8.0", "animations": {"animation.y": {"animation_length": 1.5, "loop": true, "bones": {"b": {"rotation": [0, 90, 0]}}}}}"#,
        ],
        "animation_controller" => &[
            r#"{"format_version": "1.10.0", "animation_controllers": {"controller.animation.y": {"states": {"default": {"blend_transition": 0.2}, "curve": {"blend_transition": {"a": 0.5}}}}}}"#,
        ],
        "fog" => &[
            r##"{"format_version": "1.21.90", "minecraft:fog_settings": {"description": {"identifier": "demo:y"}, "distance": {"water": {"fog_start": 0.5, "fog_end": 60, "fog_color": "#44AFF5", "render_distance_type": "fixed", "transition_fog": {"init_fog": {"fog_start": 0.5, "fog_end": 2, "fog_color": [1, 1, 1], "render_distance_type": "fixed"}, "min_percent": 0.25, "mid_seconds": 5, "mid_percent": 0.6, "max_seconds": 30}}}, "volumetric": {"density": {"air": {"max_density": 0.1, "max_density_height": 56, "zero_density_height": 70}}, "media_coefficients": {"air": {"scattering": [0.02, 0.02, 0.02], "absorption": [0, 0, 0]}}}}}"##,
        ],
        "geometry" => &[
            r#"{"format_version": "1.8.0", "geometry.y:geometry.z": {"visible_bounds_width": 2, "visible_bounds_height": 3, "visible_bounds_offset": [0, 1.5, 0], "texturewidth": 64, "textureheight": 32, "bones": [{"name": "b", "pivot": [0, 24, 0], "cubes": [{"origin": [-3, 21, -3], "size": [6, 6, 6], "uv": [8, 4]}]}]}}"#,
            r#"{"format_version": "1.8.0", "geometry.y": {"visible_bounds_width": 2, "visible_bounds_height": 3, "visible_bounds_offset": [0, 1.5, 0], "texturewidth": 64, "textureheight": 32, "bones": [{"name": "b", "pivot": [0, 24, 0], "cubes": [{"origin": [-3, 21, -3], "size": [6, 6, 6], "uv": [8, 4]}]}]}}"#,
            r#"{"format_version": "1.12.0", "minecraft:geometry": [{"description": {"identifier": "geometry.y", "texture_width": 64, "texture_height": 32, "visible_bounds_width": 2, "visible_bounds_height": 3, "visible_bounds_offset": [0, 1.5, 0]}, "bones": [{"name": "b", "pivot": [0, 24, 0], "cubes": [{"origin": [-3, 21, -3], "size": [6, 6, 6], "uv": [8, 4], "inflate": 0.25}]}]}]}"#,
        ],
        "spawn_rules" => &[
            r#"{"format_version": "1.8.0", "minecraft:spawn_rules": {"description": {"identifier": "demo:y", "population_control": "animal"}, "conditions": [{"minecraft:weight": {"default": 8, "rarity": 2}, "minecraft:density_limit": {"surface": 4, "underground": 3}, "minecraft:brightness_filter": {"min": 7, "max": 15, "adjust_for_weather": false}, "minecraft:height_filter": {"min": 60, "max": 70}, "minecraft:distance_filter": {"min": 12, "max": 32}, "minecraft:herd": {"min_size": 2, "max_size": 3, "event": "e", "event_skip_count": 2, "initial_event": "i", "initial_event_count": 1}, "minecraft:permute_type": [{"weight": 10, "entity_type": "demo:z", "guaranteed_count": 1}], "minecraft:world_age_filter": {"min": 6, "max": 9}, "minecraft:delay_filter": {"min": 1, "max": 2, "identifier": "demo:d", "spawn_chance": 50}, "minecraft:spawns_above_block_filter": {"blocks": "minecraft:stone", "distance": 10}}, {"minecraft:herd": [{"min_size": 2, "max_size": 4}]}]}}"#,
        ],
        "spawn_group" => &[
            r#"{"format_version": "1.8.0", "minecraft:spawn_groups": {"description": {"identifier": "demo:y", "population_control": "monster"}, "conditions": [{"minecraft:weight": {"default": 8, "rarity": 2}, "minecraft:distance_filter": {"min": 12, "max": 32}, "minecraft:herd": {"min_size": 2, "max_size": 3}, "minecraft:permute_type": [{"weight": 10, "entity_type": "demo:z"}]}]}}"#,
        ],
        "block" => &[
            r#"{"format_version": "1.21.60", "minecraft:block": {"description": {"identifier": "demo:y"}, "components": {"minecraft:selection_box": {"origin": [-8, 0, -8], "size": [16, 16, 16]}, "minecraft:light_emission": 7, "minecraft:destructible_by_explosion": {"explosion_resistance": 3}, "minecraft:friction": 0.4}}}"#,
        ],
        "entity" => &[
            r#"{"format_version": "1.21.0", "minecraft:entity": {"description": {"identifier": "demo:y", "is_spawnable": true, "is_summonable": true}, "components": {"minecraft:interact": {"interactions": {"hurt_item": 3, "swing": true, "play_sounds": "eat", "interact_text": "t"}}, "minecraft:health": {"value": 4, "max": 6}}}}"#,
            // Vanilla's `is_experimental`, kept as an unknown member of the description that
            // nothing tells of: the written text holds whatever it held.
            r#"{"format_version": "1.26.30", "minecraft:entity": {"description": {"identifier": "demo:y", "is_experimental": false}, "components": {}}}"#,
        ],
        "loot_table" => &[
            r#"{"pools": [{"rolls": 1, "entries": [{"type": "item", "name": "minecraft:stick", "weight": 3, "quality": 2, "functions": [{"function": "set_count", "count": {"min": 1, "max": 3}}, {"function": "set_potion", "id": "4"}]}]}]}"#,
        ],
        "feature" => &[
            r#"{"format_version": "1.13.0", "minecraft:scatter_feature": {"description": {"identifier": "demo:y"}, "places_feature": "demo:z", "iterations": 4, "scatter_chance": 25, "x": {"distribution": "uniform", "extent": [0, 15]}, "y": 3, "z": 5}}"#,
            r#"{"format_version": "1.13.0", "minecraft:single_block_feature": {"description": {"identifier": "demo:y"}, "places_block": {"name": "minecraft:cocoa", "states": {"age": 2}}, "enforce_placement_rules": true, "enforce_survivability_rules": true}}"#,
        ],
        "manifest" => &[
            r#"{"format_version": 2, "header": {"name": "n", "description": "d", "uuid": "b9c7b5a2-55a0-4a40-8e6b-1d4a2bd2f3c1", "version": [1, 2, 3], "min_engine_version": [1, 20, 0]}, "modules": [{"type": "data", "uuid": "0d1a2f6f-7f5c-4d4e-9a58-0c6a9d7b6e11", "version": [4, 5, 6]}], "dependencies": [{"uuid": "5f8d0c8e-3d0b-4b53-8f3a-7d7b6f6f2a10", "version": [7, 8, 9]}]}"#,
        ],
        _ => &[],
    }
}
