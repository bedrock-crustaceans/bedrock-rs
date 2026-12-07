//! `minecraft:item` bodies.

use super::{Body, assert_unsupported, document};
use bedrock_addon_storage::mcb::to_json_text;

const VERSION: (u16, u16, u32) = (1, 26, 30);

#[expect(
    clippy::needless_pass_by_value,
    reason = "a test hands over what it built"
)]
fn item(body: Body) -> Result<String, bedrock_addon_storage::StorageError> {
    to_json_text(&document("minecraft:item", VERSION, &body.0))
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "a test hands over what it built"
)]
fn item_at(
    version: (u16, u16, u32),
    body: Body,
) -> Result<String, bedrock_addon_storage::StorageError> {
    to_json_text(&document("minecraft:item", version, &body.0))
}

/// The description: identifier, menu category, the two pinned bytes.
fn description(identifier: &str, category: &str) -> Body {
    Body::default()
        .string(identifier)
        .string(category)
        .raw(&[0, 0])
}

#[test]
fn an_item_decodes_component_by_component() {
    let body = description("demo:ruby", "items")
        .u32(14)
        .component("minecraft:block_placer")
        .string("demo:ruby_block")
        .raw(&[0, 1, 0])
        .component("minecraft:bundle_interaction")
        .i32(12)
        .component("minecraft:compostable")
        .raw(&[45])
        .component("minecraft:cooldown")
        .string("gem")
        .f32(0.25)
        .string("use")
        .component("minecraft:display_name")
        .string("item.ruby.name")
        .component("minecraft:hand_equipped")
        .raw(&[1])
        .component("minecraft:icon")
        .raw(&[2])
        .string("default")
        .string("ruby")
        .string("dyed")
        .string("ruby_dyed")
        .component("minecraft:max_stack_size")
        .raw(&[1, 0])
        .component("minecraft:projectile")
        .f32(0.0)
        .string("demo:thrown_ruby")
        .component("minecraft:storage_item")
        .i32(64)
        .raw(&[1, 1])
        .raw(&[1])
        .string("name")
        .string("demo:box")
        .raw(&[0])
        .component("minecraft:storage_weight_limit")
        .i32(64)
        .component("minecraft:storage_weight_modifier")
        .i32(4)
        .component("minecraft:tags")
        .raw(&[2])
        .string("demo:gem")
        .string("demo:red")
        .component("minecraft:throwable")
        .raw(&[1])
        .f32s(&[0.0, 0.0, 1.5, 1.5])
        .raw(&[0]);
    assert_eq!(
        item(body).unwrap(),
        concat!(
            r#"{"format_version":"1.26.30","minecraft:item":{"description":{"#,
            r#""identifier":"demo:ruby","menu_category":{"category":"items"}},"#,
            r#""components":{"#,
            r#""minecraft:block_placer":{"block":"demo:ruby_block","replace_block_item":true},"#,
            r#""minecraft:bundle_interaction":{},"#,
            r#""minecraft:compostable":{"composting_chance":45},"#,
            r#""minecraft:cooldown":{"category":"gem","duration":0.25},"#,
            r#""minecraft:display_name":{"value":"item.ruby.name"},"#,
            r#""minecraft:hand_equipped":{"value":true},"#,
            r#""minecraft:icon":{"textures":{"default":"ruby","dyed":"ruby_dyed"}},"#,
            r#""minecraft:max_stack_size":{"value":1},"#,
            r#""minecraft:projectile":{"projectile_entity":"demo:thrown_ruby"},"#,
            r#""minecraft:storage_item":{"banned_items":[{"name":"demo:box"}]},"#,
            r#""minecraft:storage_weight_limit":{},"#,
            r#""minecraft:storage_weight_modifier":{},"#,
            r#""minecraft:tags":{"tags":["demo:gem","demo:red"]},"#,
            r#""minecraft:throwable":{"do_swing_animation":true,"launch_power_scale":1.5,"#,
            r#""max_launch_power":1.5}}}}"#
        )
    );
}

#[test]
fn an_item_without_a_menu_category_has_the_category_none() {
    let body = description("demo:ruby", "none")
        .u32(1)
        .component("minecraft:display_name")
        .string("item.ruby.name");
    assert_eq!(
        item(body).unwrap(),
        concat!(
            r#"{"format_version":"1.26.30","minecraft:item":{"description":{"#,
            r#""identifier":"demo:ruby"},"components":{"#,
            r#""minecraft:display_name":{"value":"item.ruby.name"}}}}"#
        )
    );
}

#[test]
fn a_component_vanilla_does_not_bake_is_unsupported() {
    // nothing says where an unknown component ends
    let body = description("demo:ruby", "items")
        .u32(1)
        .component("minecraft:food")
        .i32(4);
    assert_unsupported(item(body));
}

#[test]
fn a_field_seen_at_one_value_is_read_at_that_value_only() {
    // `bundle_interaction` is 12 in every vanilla bundle, and the twins have `{}`
    let slots = |count: i32| {
        description("demo:bag", "items")
            .u32(1)
            .component("minecraft:bundle_interaction")
            .i32(count)
    };
    assert!(item(slots(12)).is_ok());
    assert_unsupported(item(slots(8)));
}

#[test]
fn a_component_twice_is_unsupported() {
    let body = description("demo:ruby", "items")
        .u32(2)
        .component("minecraft:display_name")
        .string("a")
        .component("minecraft:display_name")
        .string("b");
    assert_unsupported(item(body));
}

#[test]
fn a_component_count_past_the_body_is_unsupported() {
    let body = description("demo:ruby", "items")
        .u32(u32::MAX)
        .component("minecraft:display_name")
        .string("a");
    assert_unsupported(item(body));
}

/// A body of one `projectile` component, `minimum_critical_power` then the entity.
fn projectile(power: f32) -> Body {
    description("demo:snowball", "items")
        .u32(1)
        .component("minecraft:projectile")
        .f32(power)
        .string("demo:thrown_snowball")
}

/// Before 1.26.70 a projectile's `minimum_critical_power` is the one byte value 0.0 in every
/// bake; from 1.26.70 it is a float, left out of the text at the slice's default -1.0.
#[test]
fn the_critical_power_of_a_projectile_is_read_from_1_26_70_on() {
    assert_unsupported(item_at((1, 26, 30), projectile(-1.0)));
    assert_eq!(
        item_at((1, 26, 70), projectile(2.5)).unwrap(),
        concat!(
            r#"{"format_version":"1.26.70","minecraft:item":{"description":{"#,
            r#""identifier":"demo:snowball","menu_category":{"category":"items"}},"#,
            r#""components":{"minecraft:projectile":{"minimum_critical_power":2.5,"#,
            r#""projectile_entity":"demo:thrown_snowball"}}}}"#
        )
    );
}

/// The item bodies the game bakes at 1.26.50 (`red_shrub`, `shelf_mushroom` and the Drop 4
/// `ice_ball`) and at 1.26.40 (the Drop 4 `ice_crystal` and `icicle`): the layout of 1.26.30.
/// `red_shrub` and `shelf_mushroom` read as their published JSON twins read (members in name
/// order); `ice_ball` has no twin, and its stack size and its two launch powers are read as
/// the bytes give them.
mod baked_after_1_26_30 {
    use crate::common::fixture;
    use bedrock_addon_storage::mcb::to_json_text;

    fn decoded(name: &str) -> String {
        to_json_text(&fixture(&format!("mcb/{name}.json")))
            .unwrap_or_else(|error| panic!("{name}: {error:?}"))
    }

    #[test]
    fn the_1_26_50_vanilla_items_decode() {
        assert_eq!(
            decoded("red_shrub_1_26_50"),
            concat!(
                r#"{"format_version":"1.26.50","minecraft:item":{"description":{"#,
                r#""identifier":"minecraft:red_shrub"},"components":{"#,
                r#""minecraft:block_placer":{"block":"minecraft:red_shrub","replace_block_item":true},"#,
                r#""minecraft:compostable":{"composting_chance":30},"#,
                r#""minecraft:display_name":{"value":"tile.red_shrub.name"},"#,
                r#""minecraft:icon":{"textures":{"default":"red_shrub"}}}}}"#
            )
        );
        assert_eq!(
            decoded("shelf_mushroom_1_26_50"),
            concat!(
                r#"{"format_version":"1.26.50","minecraft:item":{"description":{"#,
                r#""identifier":"minecraft:shelf_mushroom"},"components":{"#,
                r#""minecraft:block_placer":{"block":"minecraft:shelf_mushroom","replace_block_item":true},"#,
                r#""minecraft:compostable":{"composting_chance":65},"#,
                r#""minecraft:display_name":{"value":"tile.shelf_mushroom.name"},"#,
                r#""minecraft:tags":{"tags":["minecraft:mushrooms_for_stew"]}}}}"#
            )
        );
        assert_eq!(
            decoded("ice_ball_1_26_50"),
            concat!(
                r#"{"format_version":"1.26.50","minecraft:item":{"description":{"#,
                r#""identifier":"minecraft:ice_ball"},"components":{"#,
                r#""minecraft:display_name":{"value":"item.ice_ball.name"},"#,
                r#""minecraft:icon":{"textures":{"default":"ice_ball"}},"#,
                r#""minecraft:max_stack_size":{"value":16},"#,
                r#""minecraft:projectile":{"projectile_entity":"ice_ball"},"#,
                r#""minecraft:throwable":{"do_swing_animation":true,"launch_power_scale":1.0,"#,
                r#""max_launch_power":1.0}}}}"#
            )
        );
    }

    #[test]
    fn the_1_26_40_vanilla_items_decode() {
        for (name, identifier, display) in [
            (
                "ice_crystal_1_26_40",
                "ice_crystal",
                "tile.ice_crystal.name",
            ),
            ("icicle_1_26_40", "icicle", "tile.icicle.name"),
        ] {
            assert_eq!(
                decoded(name),
                format!(
                    concat!(
                        r#"{{"format_version":"1.26.40","minecraft:item":{{"description":{{"#,
                        r#""identifier":"minecraft:{id}"}},"components":{{"#,
                        r#""minecraft:block_placer":{{"block":"minecraft:{id}","replace_block_item":true}},"#,
                        r#""minecraft:display_name":{{"value":"{display}"}},"#,
                        r#""minecraft:icon":{{"textures":{{"default":"{id}"}}}}}}}}}}"#
                    ),
                    id = identifier,
                    display = display
                )
            );
        }
    }

    /// `ice_ball` is baked at 1.26.70 with the slice's default critical power, -1.0, which its
    /// twin leaves out.
    #[test]
    fn a_1_26_70_projectile_at_its_default_critical_power_is_left_out() {
        assert_eq!(
            decoded("ice_ball_1_26_70"),
            decoded("ice_ball_1_26_50").replacen("1.26.50", "1.26.70", 1)
        );
    }

    /// `wind_charge` is a 1.26.30 document upgraded: it keeps the old default 0.0, which is
    /// off the new one and so written.
    #[test]
    fn a_1_26_70_projectile_off_its_default_critical_power_is_written() {
        assert_eq!(
            decoded("wind_charge_1_26_70"),
            concat!(
                r#"{"format_version":"1.26.70","minecraft:item":{"description":{"#,
                r#""identifier":"minecraft:wind_charge","menu_category":{"category":"items"}},"#,
                r#""components":{"minecraft:cooldown":{"category":"wind_charge","duration":0.5},"#,
                r#""minecraft:display_name":{"value":"item.wind_charge.name"},"#,
                r#""minecraft:icon":{"textures":{"default":"wind_charge"}},"#,
                r#""minecraft:projectile":{"minimum_critical_power":0.0,"#,
                r#""projectile_entity":"wind_charge_projectile"},"#,
                r#""minecraft:throwable":{"do_swing_animation":true,"launch_power_scale":1.5,"#,
                r#""max_launch_power":1.5}}}}"#
            )
        );
    }

    /// From 1.26.70 the game bakes an item at the version of its newest slice, where it baked
    /// the source's `format_version` before: `ice_crystal` is the body it had at 1.26.40.
    #[test]
    fn the_1_26_70_vanilla_items_decode() {
        assert_eq!(
            decoded("ice_crystal_1_26_70"),
            decoded("ice_crystal_1_26_40").replacen("1.26.40", "1.26.70", 1)
        );
    }
}
