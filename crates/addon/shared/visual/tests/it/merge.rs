//! `EngineVersionMerge`: which of the definitions of one identifier across packs is kept, and
//! how two of equal standing merge, member by member.

use bedrock_addon_core::id::{RenderControllerId, TexturePath};
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_json::Value;
use bedrock_addon_shared_visual::{
    AnimateEntry, Color, ControllerUse, EngineVersionMerge, HeldItemScale, MergeStep, Scripts,
    ShadowReason, SharedDescription, VisualSlots, description_min_engine_version, merge_step,
};
use indexmap::IndexMap;

use crate::common::*;

const FULL_STACK: &str = "1.21.0";

fn stack() -> EngineVersionMerge<Description> {
    EngineVersionMerge::new(sem(FULL_STACK))
}

/// Offers a description at its own `min_engine_version` (format version 1.10.0).
fn offer(map: &mut EngineVersionMerge<Description>, json: &str) -> MergeStep {
    let description = description(json);
    let version = description_min_engine_version(
        FormatVersion::new(1, 10, 0),
        description.min_engine_version.as_ref(),
    );
    let identifier = description.identifier.clone();
    map.offer(&identifier, version, description)
}

#[test]
fn the_merge_step_follows_the_two_versions_and_the_stack() {
    let stack = sem("1.21.0");
    let (v16, v20, v21, v22) = (sem("1.16.0"), sem("1.20.0"), sem("1.21.0"), sem("1.22.0"));
    assert_eq!(merge_step(&stack, &v16, None), MergeStep::Create);
    assert_eq!(
        merge_step(&stack, &v21, None),
        MergeStep::Create,
        "equal to the stack"
    );
    assert_eq!(
        merge_step(&stack, &v22, None),
        MergeStep::Ignore(ShadowReason::MinEngineVersionAboveStack)
    );
    assert_eq!(
        merge_step(&stack, &v16, Some(&v20)),
        MergeStep::Ignore(ShadowReason::OlderMinEngineVersion)
    );
    assert_eq!(merge_step(&stack, &v20, Some(&v20)), MergeStep::Merge);
    assert_eq!(merge_step(&stack, &v20, Some(&v16)), MergeStep::Replace);
    assert_eq!(
        merge_step(&stack, &v22, Some(&v16)),
        MergeStep::Ignore(ShadowReason::MinEngineVersionAboveStack),
        "the stack check comes first"
    );
}

#[test]
fn versions_are_equal_when_their_numbers_and_pre_release_are() {
    let stack = sem("1.21.0");
    assert_eq!(
        merge_step(&stack, &sem("1.20.0+build"), Some(&sem("1.20.0"))),
        MergeStep::Merge
    );
    assert_eq!(
        merge_step(&stack, &sem("1.20.0-beta"), Some(&sem("1.20.0"))),
        MergeStep::Ignore(ShadowReason::OlderMinEngineVersion)
    );
}

/// The version an absent `min_engine_version` competes at.
#[test]
fn a_description_without_min_engine_version_competes_at_0_0_0() {
    assert_eq!(
        description_min_engine_version(FormatVersion::new(1, 8, 0), None),
        sem("0.0.0")
    );
}

/// A 1.8.0 document competes at the version it writes (its `1.2.6`, not 0.0.0), as a
/// string, an array or a string of two numbers.
#[test]
fn a_min_engine_version_string_or_array_is_the_competing_version() {
    let v1_8 = FormatVersion::new(1, 8, 0);
    for (written, expected) in [
        (r#""1.2.6""#, "1.2.6"),
        ("[1, 16, 0]", "1.16.0"),
        (r#""1.13""#, "1.13.0"),
    ] {
        let value: Value = parse(written);
        assert_eq!(
            description_min_engine_version(v1_8, Some(&value)),
            sem(expected),
            "{written}"
        );
    }
}

#[test]
fn a_malformed_min_engine_version_competes_at_0_0_0() {
    let v1_8 = FormatVersion::new(1, 8, 0);
    for malformed in [r#""one""#, r#""*""#, "1.16", "true", "[1, 16]"] {
        let value: Value = parse(malformed);
        assert_eq!(
            description_min_engine_version(v1_8, Some(&value)),
            sem("0.0.0"),
            "{malformed} reads as 0.0.0"
        );
    }
}

#[test]
fn below_format_1_8_0_min_engine_version_is_not_read() {
    let value: Value = parse(r#""1.2.6""#);
    assert_eq!(
        description_min_engine_version(FormatVersion::new(1, 7, 0), Some(&value)),
        sem("0.0.0")
    );
}

#[test]
fn an_equal_version_merges_key_by_key() {
    let mut map = stack();
    let low = r#"{ "identifier": "demo:ghost",
        "geometry": { "default": "geometry.ghost" },
        "textures": { "default": "textures/low" } }"#;
    let high = r#"{ "identifier": "demo:ghost", "textures": { "default": "textures/high" } }"#;
    assert_eq!(offer(&mut map, low), MergeStep::Create);
    assert_eq!(offer(&mut map, high), MergeStep::Merge);
    let ghost = map.get("demo:ghost").unwrap();
    assert_eq!(ghost.geometry["default"].as_str(), "geometry.ghost");
    assert_eq!(ghost.textures["default"].as_str(), "textures/high");
    assert_eq!(map.len(), 1);
}

#[test]
fn a_lower_version_is_ignored() {
    let low = r#"{ "identifier": "demo:ghost", "min_engine_version": "1.16.0",
        "geometry": { "default": "geometry.low" }, "textures": { "default": "textures/low" } }"#;
    let high = r#"{ "identifier": "demo:ghost", "min_engine_version": "1.8.0",
        "geometry": { "default": "geometry.high" } }"#;
    let mut map = stack();
    offer(&mut map, low);
    assert_eq!(
        offer(&mut map, high),
        MergeStep::Ignore(ShadowReason::OlderMinEngineVersion)
    );
    assert_eq!(
        map.get("demo:ghost").unwrap().geometry["default"].as_str(),
        "geometry.low"
    );
}

/// No key of the replaced definition survives, and the definition takes the newer version.
#[test]
fn a_higher_version_replaces_the_whole_definition() {
    let low = r#"{ "identifier": "demo:ghost", "min_engine_version": "1.7.0",
        "geometry": { "default": "geometry.low" }, "textures": { "default": "textures/low" } }"#;
    let high = r#"{ "identifier": "demo:ghost", "min_engine_version": "1.16.0",
        "geometry": { "default": "geometry.high" } }"#;
    let mut map = stack();
    offer(&mut map, low);
    assert_eq!(offer(&mut map, high), MergeStep::Replace);
    let ghost = map.get("demo:ghost").unwrap();
    assert_eq!(ghost.geometry["default"].as_str(), "geometry.high");
    assert!(ghost.textures.is_empty());
    assert_eq!(map.min_engine_version("demo:ghost"), Some(&sem("1.16.0")));
}

#[test]
fn a_version_above_the_stack_is_ignored() {
    let mut map = EngineVersionMerge::<Description>::new(sem("1.16.0"));
    let step = offer(
        &mut map,
        r#"{ "identifier": "demo:ghost", "min_engine_version": "1.20.0" }"#,
    );
    assert_eq!(
        step,
        MergeStep::Ignore(ShadowReason::MinEngineVersionAboveStack)
    );
    assert!(map.is_empty());
}

#[test]
fn the_versioned_file_of_a_vanilla_pair_wins_in_either_order() {
    let versioned = r#"{ "identifier": "minecraft:guardian", "min_engine_version": "1.8.0",
        "geometry": { "default": "geometry.guardian.v1.8" } }"#;
    let legacy = r#"{ "identifier": "minecraft:guardian",
        "geometry": { "default": "geometry.guardian" } }"#;
    for order in [[versioned, legacy], [legacy, versioned]] {
        let mut map = stack();
        for json in order {
            offer(&mut map, json);
        }
        assert_eq!(
            map.get("minecraft:guardian").unwrap().geometry["default"].as_str(),
            "geometry.guardian.v1.8"
        );
    }
}

#[test]
fn render_controllers_are_replaced_not_appended() {
    let mut map = stack();
    offer(
        &mut map,
        r#"{ "identifier": "demo:ghost", "render_controllers": ["controller.render.a", "controller.render.b"] }"#,
    );
    offer(
        &mut map,
        r#"{ "identifier": "demo:ghost", "render_controllers": [{ "controller.render.c": "q.is_baby" }] }"#,
    );
    offer(&mut map, r#"{ "identifier": "demo:ghost" }"#);
    let ghost = map.get("demo:ghost").unwrap();
    let controllers: Vec<_> = ghost
        .visuals()
        .render_controllers
        .iter()
        .filter_map(ControllerUse::controller)
        .collect();
    assert_eq!(
        controllers,
        [RenderControllerId::parse("controller.render.c")]
    );
}

#[test]
fn animate_is_replaced_not_appended() {
    let mut map = stack();
    offer(
        &mut map,
        r#"{ "identifier": "demo:ghost", "scripts": { "animate": ["a", "b"], "scale": "2.0" } }"#,
    );
    offer(
        &mut map,
        r#"{ "identifier": "demo:ghost", "scripts": { "animate": ["c"] } }"#,
    );
    let scripts = map.get("demo:ghost").unwrap().scripts.as_ref().unwrap();
    assert_eq!(
        scripts.animate,
        Some(vec![AnimateEntry::Always("c".to_owned())])
    );
    assert_eq!(expression(scripts.scale.as_ref()), Some("2.0"), "untouched");
}

#[test]
fn a_later_spawn_egg_replaces_the_earlier_one_whole() {
    let mut map = stack();
    offer(
        &mut map,
        r#"{ "identifier": "demo:ghost", "spawn_egg": { "texture": "x", "texture_index": 3 } }"#,
    );
    offer(
        &mut map,
        r##"{ "identifier": "demo:ghost", "spawn_egg": { "base_color": "#00ff00" } }"##,
    );
    let egg = map
        .get("demo:ghost")
        .unwrap()
        .spawn_egg
        .as_ref()
        .unwrap()
        .resolved();
    assert_eq!((egg.texture, egg.texture_index), ("", 0));
    assert_eq!(
        egg.base_color,
        Color {
            r: 0.0,
            g: 1.0,
            b: 0.0,
            a: 0.0
        }
    );
}

/// The merged definition has `animations` / `sound_effects` when one of the two
/// documents has the member, an authored empty object included; no merge invents one.
#[test]
fn a_merged_definition_has_a_slot_map_when_one_of_its_documents_has() {
    let ghost = |earlier: &str, later: &str| {
        let mut map = stack();
        offer(
            &mut map,
            &format!(r#"{{ "identifier": "demo:ghost"{earlier} }}"#),
        );
        assert_eq!(
            offer(
                &mut map,
                &format!(r#"{{ "identifier": "demo:ghost"{later} }}"#)
            ),
            MergeStep::Merge
        );
        map.get("demo:ghost").unwrap().clone()
    };
    let neither = ghost("", "");
    assert_eq!(neither.animations, None);
    assert_eq!(neither.sound_effects, None);
    let empty_later = ghost("", r#", "animations": {}"#);
    assert_eq!(empty_later.animations, Some(IndexMap::new()));
    assert_eq!(empty_later.sound_effects, None);
    let empty_earlier = ghost(r#", "sound_effects": {}"#, "");
    assert_eq!(empty_earlier.sound_effects, Some(IndexMap::new()));
    assert_eq!(empty_earlier.animations, None);
    let one = ghost(
        r#", "animations": {"walk": "animation.walk"}"#,
        r#", "animations": {}"#,
    );
    assert_eq!(one.animations.as_ref().unwrap().len(), 1);
    let later = ghost("", r#", "animations": {"walk": "animation.walk"}"#);
    assert_eq!(later.animations.as_ref().unwrap().len(), 1);
}

/// Two documents, each with `particle_effects` and `sound_effects`, merged.
fn merged_effects() -> Description {
    let mut map = stack();
    offer(
        &mut map,
        r#"{ "identifier": "demo:ghost",
            "particle_effects": { "smoke": "minecraft:basic_smoke_particle", "flame": "minecraft:basic_flame_particle" },
            "sound_effects": { "step": "mob.ghost.step" } }"#,
    );
    offer(
        &mut map,
        r#"{ "identifier": "demo:ghost",
            "particle_effects": { "smoke": "demo:smoke" },
            "sound_effects": { "hurt": "mob.ghost.hurt" } }"#,
    );
    map.get("demo:ghost").unwrap().clone()
}

#[test]
fn particle_effects_are_replaced_whole() {
    let ghost = merged_effects();
    let particles = ghost.particle_effects.as_ref().unwrap();
    assert_eq!(particles.len(), 1);
    assert_eq!(particles["smoke"].as_str(), "demo:smoke");
}

#[test]
fn sound_effects_merge_key_by_key() {
    let ghost = merged_effects();
    assert_eq!(ghost.sound_effects.as_ref().unwrap().len(), 2);
}

#[test]
fn map_keys_merge_without_ascii_case() {
    let mut map = stack();
    offer(
        &mut map,
        r#"{ "identifier": "demo:ghost", "textures": { "Default": "textures/low", "eyes": "textures/eyes" } }"#,
    );
    offer(
        &mut map,
        r#"{ "identifier": "demo:ghost", "textures": { "default": "textures/high" } }"#,
    );
    let textures = &map.get("demo:ghost").unwrap().textures;
    let entries: Vec<_> = textures
        .iter()
        .map(|(slot, path)| (slot.as_str(), path.as_str()))
        .collect();
    assert_eq!(
        entries,
        [("default", "textures/high"), ("eyes", "textures/eyes")]
    );
}

/// The key a later document spells differently is found by its new spelling afterwards:
/// the map is one a lookup works on.
#[test]
fn a_key_respelt_by_a_later_document_is_found_by_its_new_spelling() {
    let mut map = stack();
    offer(
        &mut map,
        r#"{ "identifier": "demo:ghost", "textures": { "Default": "textures/low", "eyes": "textures/eyes" }, "animations": { "Walk": "animation.walk" } }"#,
    );
    offer(
        &mut map,
        r#"{ "identifier": "demo:ghost", "textures": { "default": "textures/high", "EYES": "textures/eyes2", "new": "textures/new" }, "animations": { "walk": "animation.walk2" } }"#,
    );
    let ghost = map.get("demo:ghost").unwrap();
    let path = |slot: &str| ghost.textures.get(slot).map(TexturePath::as_str);
    assert_eq!(path("default"), Some("textures/high"));
    assert_eq!(path("EYES"), Some("textures/eyes2"));
    assert_eq!(path("new"), Some("textures/new"));
    assert_eq!(path("Default"), None);
    assert_eq!(path("eyes"), None);
    let slots: Vec<&str> = ghost.textures.keys().map(String::as_str).collect();
    assert_eq!(slots, ["default", "EYES", "new"]);
    let animations = ghost.animations.as_ref().unwrap();
    assert!(animations.contains_key("walk"));
    assert_eq!(animations.len(), 1);
}

/// Two documents of a hundred thousand slot names each, every later name a respelling of
/// an earlier one: each later key is looked up, not searched for. A
/// search per key is ten thousand million comparisons here.
#[test]
fn merging_many_slot_names_looks_each_one_up() {
    const SLOTS: usize = 100_000;
    let document = |upper: bool| {
        let mut description = Description {
            identifier: "demo:ghost".to_owned(),
            ..Description::default()
        };
        for index in 0..SLOTS {
            let slot = if upper {
                format!("SLOT_{index}")
            } else {
                format!("slot_{index}")
            };
            description
                .textures
                .insert(slot, parse(&format!("\"textures/t{index}_{upper}\"")));
        }
        description
    };
    let (mut earlier, mut later) = (document(false), document(true));
    earlier.slots.merge(&mut later.slots);
    assert_eq!(earlier.textures.len(), SLOTS);
    assert!(later.textures.is_empty());
    let (first, path) = earlier.textures.get_index(0).unwrap();
    assert_eq!(
        (first.as_str(), path.as_str()),
        ("SLOT_0", "textures/t0_true")
    );
    let last = earlier
        .textures
        .get(&format!("SLOT_{}", SLOTS - 1))
        .unwrap();
    assert_eq!(last.as_str(), format!("textures/t{}_true", SLOTS - 1));
}

#[test]
fn identifiers_compare_in_lower_case() {
    let mut map = stack();
    offer(
        &mut map,
        r#"{ "identifier": "Demo:Ghost", "hide_armor": true }"#,
    );
    assert_eq!(
        offer(
            &mut map,
            r#"{ "identifier": "demo:ghost", "enable_attachables": true }"#
        ),
        MergeStep::Merge
    );
    let ghost = map.get("DEMO:GHOST").unwrap();
    assert_eq!(
        (ghost.hide_armor, ghost.enable_attachables),
        (Some(true), Some(true))
    );
    assert_eq!(
        map.iter().map(|(key, _)| key).collect::<Vec<_>>(),
        ["demo:ghost"]
    );
}

/// A definition of scalar members, then a later one that sets two of them again.
fn merged_scalars() -> Description {
    let mut map = stack();
    offer(
        &mut map,
        r#"{ "identifier": "demo:ghost", "enable_attachables": true, "hide_armor": true,
            "held_item_ignores_lighting": true, "queryable_geometry": "geometry.a" }"#,
    );
    offer(
        &mut map,
        r#"{ "identifier": "demo:ghost", "enable_attachables": false, "queryable_geometry": "geometry.b" }"#,
    );
    map.get("demo:ghost").unwrap().clone()
}

/// A later `false` overrides an earlier `true`, as a later text overrides an earlier one.
#[test]
fn a_later_scalar_member_replaces_the_earlier_one() {
    let ghost = merged_scalars();
    assert_eq!(ghost.enable_attachables, Some(false));
    assert_eq!(ghost.queryable_geometry.as_deref(), Some("geometry.b"));
}

#[test]
fn a_scalar_member_the_later_document_lacks_keeps_the_earlier_value() {
    let ghost = merged_scalars();
    assert_eq!(ghost.hide_armor, Some(true));
    assert_eq!(ghost.held_item_ignores_lighting, Some(true));
}

/// A definition whose `held_item_scale` is 2.0.
fn scaled_by_two() -> EngineVersionMerge<Description> {
    let mut map = stack();
    offer(
        &mut map,
        r#"{ "identifier": "demo:ghost", "held_item_scale": 2.0 }"#,
    );
    map
}

/// The game stores a scale only above zero.
#[test]
#[expect(clippy::float_cmp, reason = "the reader gives exact values")]
fn a_later_held_item_scale_at_or_below_zero_is_not_stored() {
    let mut map = scaled_by_two();
    offer(
        &mut map,
        r#"{ "identifier": "demo:ghost", "held_item_scale": 0 }"#,
    );
    offer(
        &mut map,
        r#"{ "identifier": "demo:ghost", "held_item_scale": -1.5 }"#,
    );
    let ghost = map.get("demo:ghost").unwrap();
    assert!(matches!(ghost.held_item_scale, Some(HeldItemScale::Number(s)) if s == 2.0));
}

#[test]
#[expect(clippy::float_cmp, reason = "the reader gives exact values")]
fn a_later_held_item_scale_above_zero_replaces_the_earlier_one() {
    let mut map = scaled_by_two();
    offer(
        &mut map,
        r#"{ "identifier": "demo:ghost", "held_item_scale": 0.5 }"#,
    );
    let ghost = map.get("demo:ghost").unwrap();
    assert!(matches!(ghost.held_item_scale, Some(HeldItemScale::Number(s)) if s == 0.5));
}

/// From engine 1.26.30 a Molang value is stored.
#[test]
fn a_later_molang_held_item_scale_replaces_the_earlier_one() {
    let mut map = scaled_by_two();
    offer(
        &mut map,
        r#"{ "identifier": "demo:ghost", "held_item_scale": "query.is_on_screen ? 1.5 : 1.0" }"#,
    );
    let ghost = map.get("demo:ghost").unwrap();
    assert_eq!(
        expression(match &ghost.held_item_scale {
            Some(HeldItemScale::Molang(molang)) => Some(molang),
            _ => None,
        }),
        Some("query.is_on_screen ? 1.5 : 1.0")
    );
}

/// The scripts of two documents, merged.
fn merged_scripts() -> Scripts {
    let mut map = stack();
    offer(
        &mut map,
        r#"{ "identifier": "demo:ghost", "scripts": {
            "variables": { "variable.a": "public" },
            "initialize": ["variable.x = 1;"],
            "pre_animation": ["variable.y = 1;"],
            "scale": "1.5", "scaleX": "2.0", "parent_setup": "variable.p = 1;" } }"#,
    );
    offer(
        &mut map,
        r#"{ "identifier": "demo:ghost", "scripts": {
            "variables": { "variable.b": "public" },
            "pre_animation": ["variable.y = 2;"],
            "scale": 0.5, "scalex": "3.0", "parent_setup": "" } }"#,
    );
    map.get("demo:ghost").unwrap().scripts.clone().unwrap()
}

#[test]
fn script_variables_merge_key_by_key() {
    let scripts = merged_scripts();
    let variables: Vec<_> = scripts.variables.as_ref().unwrap().keys().collect();
    assert_eq!(variables, ["variable.a", "variable.b"]);
}

#[test]
fn a_script_list_is_replaced_by_a_later_one_and_kept_without_one() {
    let scripts = merged_scripts();
    assert_eq!(strings(scripts.initialize.as_ref()), ["variable.x = 1;"]);
    assert_eq!(strings(scripts.pre_animation.as_ref()), ["variable.y = 2;"]);
}

/// A number builds no script, so the earlier one stays.
#[test]
fn a_later_number_keeps_the_earlier_named_script() {
    let scripts = merged_scripts();
    assert_eq!(expression(scripts.scale.as_ref()), Some("1.5"));
}

/// `scalex` and `scaleX` are one script, so the later `scalex` replaces the earlier `scaleX`.
#[test]
fn a_later_scalex_replaces_an_earlier_scale_x() {
    let scripts = merged_scripts();
    assert_eq!(
        scripts
            .effective_scale_x()
            .map(bedrock_addon_core::molang::MolangSource::as_str),
        Some("3.0")
    );
}

/// An empty source builds no script, so the earlier one stays.
#[test]
fn a_later_empty_named_script_keeps_the_earlier_one() {
    let scripts = merged_scripts();
    assert_eq!(
        expression(scripts.parent_setup.as_ref()),
        Some("variable.p = 1;")
    );
}

#[test]
fn scripts_merge_into_a_definition_that_had_none() {
    let mut map = stack();
    offer(&mut map, r#"{ "identifier": "demo:ghost" }"#);
    offer(
        &mut map,
        r#"{ "identifier": "demo:ghost", "scripts": { "animate": ["walk"] } }"#,
    );
    let scripts = map.get("demo:ghost").unwrap().scripts.as_ref().unwrap();
    assert_eq!(scripts.animate.as_ref().unwrap().len(), 1);
}

#[test]
fn a_replaced_definition_keeps_its_place() {
    let mut map = stack();
    offer(&mut map, r#"{ "identifier": "demo:a" }"#);
    offer(&mut map, r#"{ "identifier": "demo:b" }"#);
    offer(
        &mut map,
        r#"{ "identifier": "demo:a", "min_engine_version": "1.16.0" }"#,
    );
    let order: Vec<_> = map.iter().map(|(key, _)| key).collect();
    assert_eq!(order, ["demo:a", "demo:b"]);
    let definitions: Vec<_> = map.into_definitions().map(|(key, _)| key).collect();
    assert_eq!(definitions, ["demo:a", "demo:b"]);
}

/// A family member outside the shared slots (an attachable's `item`), and what its merge saw
/// of the shared slots.
#[derive(Debug)]
struct WithOwn {
    description: Description,
    own: Vec<&'static str>,
    /// Whether the later document's texture was among this one's when `merge_own` ran.
    saw_the_later_texture: Option<bool>,
}

impl SharedDescription for WithOwn {
    fn slots_mut(&mut self) -> &mut VisualSlots {
        self.description.slots_mut()
    }

    fn merge_own(&mut self, later: &mut Self) {
        self.saw_the_later_texture = Some(self.description.textures.contains_key("later"));
        self.own.append(&mut later.own);
    }
}

#[test]
fn a_family_merges_its_own_members_after_the_shared_ones() {
    let mut map = EngineVersionMerge::new(sem(FULL_STACK));
    for (own, json) in [
        ("first", r#"{ "identifier": "demo:wand" }"#),
        (
            "second",
            r#"{ "identifier": "demo:wand", "textures": { "later": "textures/later" } }"#,
        ),
    ] {
        map.offer(
            "demo:wand",
            sem("0.0.0"),
            WithOwn {
                description: description(json),
                own: vec![own],
                saw_the_later_texture: None,
            },
        );
    }
    let wand = map.get("demo:wand").unwrap();
    assert_eq!(wand.own, ["first", "second"]);
    assert_eq!(wand.saw_the_later_texture, Some(true));
}
