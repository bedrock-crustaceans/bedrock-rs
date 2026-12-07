//! Each step of the item chain on its own: a fixture pair runs one `Upgrade::upgrade` on
//! `<name>.before.json` and compares the result with `<name>.after.json` parsed by the target
//! struct at the source's `original_version` (`legacy.shared`, the raw values the legacy reader
//! keeps, is compared apart); a hand-built input runs through the step runner.

use std::fmt::Debug;

use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_core::document::ComponentRef;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::version::{FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::testing::{Checks, Run, StepOutput, step_output};
use bedrock_addon_core::versioning::{ParseCx, Upgrade, UpgradeCx, VersionStruct};
use bedrock_addon_family_item::Item;
use bedrock_addon_family_item::component::{
    Damage, Digger, Food, StartUsing, StorageWeightLimit, StorageWeightModifier, UseModifiers,
};
use bedrock_addon_family_item::history::{self, Component, ItemDocument};
use bedrock_addon_json::parse::{Options, parse as parse_text};
use bedrock_addon_json::{JsonPath, JsonSlice, Object, Value};
use bedrock_addon_shared_shapes::CreativeCategory;
use bedrock_addon_test_support::json::strict as json;

use super::super::common::*;

/// A fixture file of `upgrade/`.
fn fixture(name: &str) -> String {
    item_fixture(&format!("upgrade/{name}"))
}

/// The payload text and the version of a document.
fn split(text: &str) -> (String, FormatVersion) {
    let parsed = parse_text(text, Options::default()).unwrap();
    let version = parsed.value.as_object().unwrap()["format_version"]
        .as_str()
        .unwrap()
        .to_owned();
    let parts: Vec<u16> = version.split('.').map(|p| p.parse().unwrap()).collect();
    let payload = parsed.spans.root().member("minecraft:item").unwrap();
    (
        payload.text().text.to_owned(),
        FormatVersion::new(parts[0], parts[1], parts[2]),
    )
}

/// The parse context of a document at `original`.
fn parse_cx(load: &LoadContext, original: FormatVersion) -> ParseCx<'_> {
    let mut at = JsonPath::new();
    at.push("minecraft:item");
    ParseCx {
        load,
        written: FormatVersionInput {
            version: Some(original),
            beta_literal: false,
            prerelease: false,
        },
        original_version: original,
        at,
    }
}

/// The struct parses `payload` at `original`.
fn parse<S: VersionStruct>(
    payload: &str,
    cx: &LoadContext,
    original: FormatVersion,
) -> (S, Diagnostics) {
    let mut d = Diagnostics::default();
    let value = S::parse(JsonSlice::new(payload), &parse_cx(cx, original), &mut d)
        .unwrap_or_else(|| panic!("rejected: {d:#?}"));
    (value, d)
}

/// Runs `S`'s step.
fn upgrade<S: Upgrade>(
    value: S,
    cx: &LoadContext,
    original: FormatVersion,
    identifier: &str,
) -> (S::Next, Diagnostics) {
    let mut d = Diagnostics::default();
    let next = value.upgrade(&mut UpgradeCx {
        load: cx,
        original_version: original,
        identifier,
        actor_type: bedrock_addon_core::vanilla::ActorType::Mob,
        skip_section_a: false,
        reading: cx.reading,
        diagnostics: &mut d,
    });
    (next, d)
}

/// The raw values the legacy reader keeps differ by what each side's JSON holds.
trait Shared {
    fn clear_shared(&mut self);
}

impl<const V: u32> Shared for ItemDocument<V> {
    fn clear_shared(&mut self) {
        self.legacy.shared.clear();
        self.legacy.category = None;
    }
}

/// The newest format reads no side-car: the step's side-car is checked apart.
impl Shared for Item {
    fn clear_shared(&mut self) {
        self.legacy.shared.clear();
        self.legacy.category = None;
        self.deprecated = bedrock_addon_family_item::ItemDeprecatedData::default();
    }
}

/// The 1.26.30 struct reads no side-car either.
impl Shared for history::v1_26_30::Item {
    fn clear_shared(&mut self) {
        self.legacy.shared.clear();
        self.legacy.category = None;
        self.deprecated = bedrock_addon_family_item::ItemDeprecatedData::default();
    }
}

/// Runs the step of fixture `name` from struct `S` at `original` (the before file's version
/// when `None`), compares it with the after file, and returns the result and the step's
/// findings.
#[track_caller]
fn step<S>(name: &str, original: Option<FormatVersion>, cx: &LoadContext) -> (S::Next, Diagnostics)
where
    S: Upgrade + VersionStruct,
    S::Next: VersionStruct + PartialEq + Debug + Shared + Clone,
{
    let (before, version) = split(&fixture(&format!("{name}.before.json")));
    let original = original.unwrap_or(version);
    let (after, _) = split(&fixture(&format!("{name}.after.json")));
    let (value, _) = parse::<S>(&before, cx, original);
    let (next, d) = upgrade(value, cx, original, "minecraft:x");
    let (mut expected, _) = parse::<S::Next>(&after, cx, original);
    let mut got = next.clone();
    got.clear_shared();
    expected.clear_shared();
    assert_eq!(got, expected, "{name}");
    (next, d)
}

/// The findings of `d` with code `name`.
fn codes(d: &Diagnostics, name: &str) -> usize {
    with_code(d, name).len()
}

#[test]
fn the_1_18_fixers_drop_a_name_list_of_repair_items() {
    let (_, d) = step::<history::v1_16_100::Item>(
        "1_16_100_food_durability_and_repair_items",
        None,
        &allowlisted(),
    );
    // the string list of repair items is removed as a whole member
    assert_eq!(codes(&d, "core/dropped_field"), 1);
}

/// A 1.16.100 food of `saturation_modifier` `name`, loaded.
fn food_of_saturation(name: &str) -> bedrock_addon_core::document::Document<Item> {
    let json = item(
        "1.16.100",
        "minecraft:x",
        &format!(r#""minecraft:food": {{"nutrition": 1, "saturation_modifier": "{name}"}}"#),
    );
    loads(&json, &allowlisted())
}

#[test]
fn the_1_18_fixers_map_every_saturation_name_to_its_value() {
    // every saturation name, `high` included, and an unknown one
    for (name, expected) in [
        ("poor", 0.1),
        ("low", 0.3),
        ("normal", 0.6),
        ("good", 0.8),
        ("max", 1.0),
        ("supernatural", 1.2),
        ("high", 0.6),
        ("weird", 0.6),
    ] {
        let document = food_of_saturation(name);
        let food = document.components.get::<Food>().unwrap();
        assert!(
            (food.saturation_modifier.unwrap() - expected).abs() < 1e-6,
            "{name}"
        );
    }
}

#[test]
fn the_1_18_fixers_tell_only_an_unknown_saturation_name() {
    for name in [
        "poor",
        "low",
        "normal",
        "good",
        "max",
        "supernatural",
        "high",
        "weird",
    ] {
        let told: Vec<(String, String)> = with_code(
            food_of_saturation(name).diagnostics(),
            "item/saturation_modifier",
        )
        .iter()
        .map(|f| (f.location.json_path.to_string(), f.code.to_string()))
        .collect();
        let expected: &[(String, String)] = if name == "weird" {
            &[(
                "minecraft:item/components/minecraft:food/saturation_modifier".to_owned(),
                "unknown saturation_modifier type 'weird' in food component, defaulted to 0.6"
                    .to_owned(),
            )]
        } else {
            &[]
        };
        assert_eq!(told, expected, "{name}");
    }
}

#[test]
fn the_1_18_fixers_leave_an_object_list_of_repair_items_intact() {
    let json = item(
        "1.16.100",
        "minecraft:x",
        r#""minecraft:repairable": {"repair_items": [{"items": ["minecraft:stick"], "repair_amount": 5}]}"#,
    );
    let document = loads(&json, &allowlisted());
    let repairable = document
        .components
        .get::<bedrock_addon_family_item::component::Repairable>()
        .unwrap();
    assert_eq!(repairable.repair_items.len(), 1);
}

#[test]
fn an_unknown_saturation_name_keeps_the_item() {
    // `FoodItem118Upgrade::upgradeToNext` logs it with `_contentLog(true, 3, 17)`
    // and goes on with 0.6: a kept error
    let json = item(
        "1.16.100",
        "minecraft:x",
        r#""minecraft:food": {"saturation_modifier": "weird"}"#,
    );
    let document = loads(&json, &allowlisted());
    let finding = document
        .diagnostics()
        .iter()
        .find(|f| f.code.id() == "item/saturation_modifier")
        .unwrap();
    assert_eq!((finding.severity, finding.kept), (Severity::Error, true));
}

#[test]
fn the_category_is_copied() {
    let (doc, _) =
        step::<history::v1_19_83::Item>("1_19_83_description_with_category", None, &allowlisted());
    assert_eq!(doc.description.category.as_deref(), Some("equipment"));
}

#[test]
fn a_missing_category_stays_none() {
    let (doc, _) = step::<history::v1_19_83::Item>(
        "1_19_83_description_without_category",
        None,
        &allowlisted(),
    );
    assert_eq!(doc.description.category, None);
}

/// The 1.20.0 step of the fixture of an armour, a category and a foil.
fn armor_category_and_foil() -> (<history::v1_20_0::Item as Upgrade>::Next, Diagnostics) {
    step::<history::v1_20_0::Item>("1_20_0_armor_category_and_foil", None, &allowlisted())
}

#[test]
fn armor_becomes_wearable_protection() {
    let (doc, _) = armor_category_and_foil();
    let Some(Component::Wearable(wearable)) = doc.components.get("minecraft:wearable") else {
        panic!("no wearable");
    };
    assert_eq!(wearable.protection, 3);
    assert!(!doc.components.contains_key("minecraft:armor"));
}

#[test]
fn the_category_becomes_the_menu_category() {
    let (doc, _) = armor_category_and_foil();
    assert_eq!(
        doc.description.menu_category.as_ref().unwrap().category,
        Some(CreativeCategory::Equipment)
    );
}

#[test]
fn foil_stays_a_legacy_read_and_makes_no_glint() {
    let (doc, _) = armor_category_and_foil();
    assert_eq!(doc.legacy.is_glint, Some(true));
    assert!(!doc.components.contains_key("minecraft:glint"));
}

#[test]
fn the_1_20_0_step_tells_the_members_no_later_format_reads() {
    let (_, d) = armor_category_and_foil();
    // `armor.texture_type`, and the fixture's `minecraft:foil`, which no format from 1.20.20
    // on reads: the step that leaves the formats that read it tells that it goes.
    assert_eq!(codes(&d, "core/dropped_field"), 2, "texture_type, foil");
}

#[test]
fn armor_without_wearable_is_an_error_and_removed() {
    let (doc, d) =
        step::<history::v1_20_0::Item>("1_20_0_armor_without_wearable", None, &allowlisted());
    assert!(!doc.components.contains_key("minecraft:armor"));
    let errors: Vec<(&str, String, String)> = d
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .map(|f| {
            (
                f.code.id(),
                f.location.json_path.to_string(),
                f.code.to_string(),
            )
        })
        .collect();
    assert_eq!(
        errors,
        [(
            "item/armor_without_wearable",
            "minecraft:item/components/minecraft:armor".to_owned(),
            "Item must have a 'minecraft:wearable' component to be equippable".to_owned()
        )]
    );
}

#[test]
fn on_consume_moves_to_the_side_car() {
    let (doc, _) = step::<history::v1_20_20::Item>("1_20_20_food_on_consume", None, &allowlisted());
    assert_eq!(
        doc.deprecated.on_consume.as_ref().unwrap().event.as_deref(),
        Some("demo:ate")
    );
}

#[test]
fn the_moved_on_consume_is_told_as_deprecated() {
    let (_, d) = step::<history::v1_20_20::Item>("1_20_20_food_on_consume", None, &allowlisted());
    assert_eq!(codes(&d, "core/deprecated_member"), 1);
}

/// The 1.20.30 step of the triggers fixture: `render_offsets` reaches the step only from a
/// document below its deprecation (1.20.10).
fn triggers() -> (<history::v1_20_30::Item as Upgrade>::Next, Diagnostics) {
    step::<history::v1_20_30::Item>(
        "1_20_30_triggers_and_render_offsets",
        Some(FormatVersion::new(1, 20, 0)),
        &allowlisted(),
    )
}

#[test]
fn the_six_triggers_and_render_offsets_move_whole() {
    let (doc, _) = triggers();
    let side = &doc.deprecated;
    assert_eq!(
        side.on_use.as_ref().unwrap().event.as_deref(),
        Some("demo:use")
    );
    assert_eq!(
        side.on_use_on.as_ref().unwrap().event.as_deref(),
        Some("demo:use_on")
    );
    assert_eq!(
        side.on_hurt_actor.as_ref().unwrap().event.as_deref(),
        Some("demo:hurt")
    );
    assert_eq!(
        side.on_hit_actor.as_ref().unwrap().event.as_deref(),
        Some("demo:miss")
    );
    assert_eq!(
        side.on_hit_block.as_ref().unwrap().event.as_deref(),
        Some("demo:block")
    );
    assert!(side.render_offsets.is_some());
    for gone in [
        "minecraft:on_use",
        "minecraft:on_use_on",
        "minecraft:weapon",
        "minecraft:render_offsets",
    ] {
        assert!(!doc.components.contains_key(gone), "{gone}");
    }
}

#[test]
fn each_moved_trigger_is_told_as_deprecated() {
    let (_, d) = triggers();
    assert_eq!(codes(&d, "core/deprecated_member"), 6);
}

/// The 1.20.40 step of the fixture of a chargeable, a digger and tag keys.
fn chargeable_digger_and_tag_keys() -> <history::v1_20_40::Item as Upgrade>::Next {
    step::<history::v1_20_40::Item>(
        "1_20_40_chargeable_digger_and_tag_keys",
        None,
        &allowlisted(),
    )
    .0
}

#[test]
fn chargeable_and_use_duration_become_use_modifiers() {
    let doc = chargeable_digger_and_tag_keys();
    let Some(Component::UseModifiers(modifiers)) = doc.components.get("minecraft:use_modifiers")
    else {
        panic!("no use_modifiers");
    };
    assert!((modifiers.use_duration - 1.6).abs() < 1e-6);
    assert_eq!(modifiers.movement_modifier, Some(0.35));
    // the defaults of a use_modifiers built by the moves (unverified)
    assert!(modifiers.emit_vibrations);
    assert!(!doc.components.contains_key("minecraft:chargeable"));
    assert_eq!(
        doc.deprecated
            .on_complete
            .as_ref()
            .unwrap()
            .event
            .as_deref(),
        Some("demo:charged")
    );
}

#[test]
fn the_on_dig_triggers_of_a_digger_move_to_its_deprecated_members() {
    let doc = chargeable_digger_and_tag_keys();
    let Some(Component::Digger(digger)) = doc.components.get("minecraft:digger") else {
        panic!("no digger");
    };
    assert_eq!(
        digger.deprecated_on_dig.as_ref().unwrap().event.as_deref(),
        Some("demo:dug")
    );
    assert_eq!(
        digger.destroy_speeds[0]
            .deprecated_on_dig
            .as_ref()
            .unwrap()
            .event
            .as_deref(),
        Some("demo:dirt")
    );
}

#[test]
fn the_tag_keys_become_the_tags_component() {
    let doc = chargeable_digger_and_tag_keys();
    let Some(Component::Tags(tags)) = doc.components.get("minecraft:tags") else {
        panic!("no tags");
    };
    assert_eq!(tags.tags, ["demo:blunt"]);
    assert!(doc.legacy.tags.is_empty());
}

#[test]
fn icon_texture_becomes_textures_default() {
    let (doc, _) = step::<history::v1_20_50::Item>("1_20_50_icon_texture", None, &allowlisted());
    let Some(Component::Icon(icon)) = doc.components.get("minecraft:icon") else {
        panic!("no icon");
    };
    assert_eq!(icon.default_texture(), Some("demo_sword"));
}

/// A plain-copy step: the output is the input.
fn copies<S>(version: &str, components: &str)
where
    S: Upgrade + VersionStruct + Clone,
    S::Next: VersionStruct + Debug,
{
    let json = item(version, "minecraft:x", components);
    let (payload, original) = split(&json);
    let (value, _) = parse::<S>(&payload, &allowlisted(), original);
    let written = value.write().unwrap();
    let (next, d) = upgrade(value, &allowlisted(), original, "minecraft:x");
    assert!(d.is_empty(), "{version}: {d:#?}");
    assert_eq!(next.write().unwrap(), written, "{version}");
}

#[test]
fn the_plain_copies_change_nothing() {
    let components = r#""minecraft:hand_equipped": true, "minecraft:max_stack_size": 16"#;
    copies::<history::v1_20_60::Item>("1.20.60", components);
    copies::<history::v1_20_80::Item>("1.20.80", components);
    copies::<history::v1_21_10::Item>("1.21.10", components);
    copies::<history::v1_21_40::Item>("1.21.40", components);
    copies::<history::v1_21_60::Item>("1.21.60", components);
    copies::<history::v1_21_80::Item>("1.21.80", components);
}

#[test]
fn the_1_21_30_step_gives_a_block_placer_replace_block_item_false() {
    let json = item(
        "1.21.30",
        "minecraft:x",
        r#""minecraft:block_placer": {"block": "minecraft:stone"}"#,
    );
    let (payload, original) = split(&json);
    let (value, _) = parse::<history::v1_21_30::Item>(&payload, &allowlisted(), original);
    let (next, _) = upgrade(value, &allowlisted(), original, "minecraft:x");
    let Some(Component::BlockPlacer(placer)) = next.components.get("minecraft:block_placer") else {
        panic!("no block placer");
    };
    assert_eq!(placer.replace_block_item, Some(false));
}

/// The 1.21.50 step of the fixture of a menu category and a storage item.
fn menu_category_and_storage_item() -> (<history::v1_21_50::Item as Upgrade>::Next, Diagnostics) {
    step::<history::v1_21_50::Item>(
        "1_21_50_menu_category_and_storage_item",
        None,
        &allowlisted(),
    )
}

#[test]
fn the_1_21_50_step_tells_the_group_prefix() {
    let (_, d) = menu_category_and_storage_item();
    assert_eq!(codes(&d, "core/deprecated_member"), 1, "the group prefix");
}

#[test]
fn the_1_21_50_step_gives_the_items_category_and_prefixes_the_group() {
    let (doc, _) = menu_category_and_storage_item();
    let menu = doc.description.menu_category.as_ref().unwrap();
    assert_eq!(menu.category, Some(CreativeCategory::Items));
    assert_eq!(
        menu.group.as_deref(),
        Some("minecraft:itemGroup.name.bundles")
    );
}

#[test]
fn the_1_21_50_step_splits_the_storage_item_into_its_weight_components() {
    let (doc, _) = menu_category_and_storage_item();
    let Some(Component::StorageItem(storage)) = doc.components.get("minecraft:storage_item") else {
        panic!("no storage item");
    };
    assert_eq!(storage.max_slots, 8);
    assert!(matches!(
        doc.components.get("minecraft:storage_weight_limit"),
        Some(Component::StorageWeightLimit(StorageWeightLimit {
            max_weight_limit: 32,
            ..
        }))
    ));
    assert!(matches!(
        doc.components.get("minecraft:storage_weight_modifier"),
        Some(Component::StorageWeightModifier(StorageWeightModifier {
            weight_in_storage_item: 2,
            ..
        }))
    ));
}

#[test]
fn the_1_21_110_step_keeps_the_damage() {
    let (doc, _) =
        step::<history::v1_21_110::Item>("1_21_110_damage_and_block_placer", None, &third_party());
    assert!(matches!(
        doc.components.get("minecraft:damage"),
        Some(Component::Damage(Damage { value: 300, .. }))
    ));
    for value in [200, 300] {
        let json = item(
            "1.21.110",
            "demo:x",
            &format!(r#""minecraft:damage": {value}"#),
        );
        assert_eq!(
            loads(&json, &third_party())
                .components
                .get::<Damage>()
                .unwrap()
                .value,
            value
        );
    }
}

#[test]
fn the_1_21_110_step_gives_a_block_placer_aligned_placement_false() {
    let (doc, _) =
        step::<history::v1_21_110::Item>("1_21_110_damage_and_block_placer", None, &third_party());
    let Some(Component::BlockPlacer(placer)) = doc.components.get("minecraft:block_placer") else {
        panic!("no block placer");
    };
    assert_eq!(placer.aligned_placement, Some(false));
}

/// The 1.26.0 step of the fixture of use modifiers, a digger and a custom component.
fn use_modifiers_digger_and_custom_component() -> <history::v1_26_0::Item as Upgrade>::Next {
    step::<history::v1_26_0::Item>(
        "1_26_0_use_modifiers_digger_and_custom_component",
        None,
        &third_party(),
    )
    .0
}

#[test]
fn the_1_26_0_step_starts_a_use_always() {
    assert_eq!(
        use_modifiers_digger_and_custom_component()
            .components
            .get::<UseModifiers>()
            .unwrap()
            .start_using,
        StartUsing::Always
    );
}

#[test]
fn the_1_26_0_step_keeps_the_digger_trigger_and_copies_it_to_the_side_car() {
    let doc = use_modifiers_digger_and_custom_component();
    assert!(
        doc.components.get::<Digger>().unwrap().destroy_speeds[0]
            .deprecated_on_dig
            .is_some()
    );
    assert!(doc.deprecated.legacy_on_dig.is_some());
}

#[test]
fn the_1_26_0_step_keeps_a_custom_component() {
    assert!(
        use_modifiers_digger_and_custom_component()
            .components
            .iter()
            .any(|e| matches!(e, ComponentRef::Custom(c) if c.name == "demo:spin"))
    );
}

/// The JSON at `path` (`/`-separated) of `value`.
fn at<'a>(value: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('/').try_fold(value, |v, key| {
        v.as_object()
            .and_then(|o| o.get(key))
            .or_else(|| key.parse::<usize>().ok().and_then(|i| v.as_array()?.get(i)))
    })
}

/// Runs `S`'s step on `input` with the allowlisted load context.
fn run<S>(input: &Value) -> StepOutput
where
    S: Upgrade + VersionStruct,
    S::Next: VersionStruct,
{
    let checks = Checks {
        load: allowlisted(),
        identifier: "minecraft:x",
        ..Checks::default()
    };
    step_output::<S>(input, Run::default(), &checks)
        .unwrap_or_else(|failure| panic!("the step failed: {failure:#?}"))
}

#[test]
fn the_legacy_format_is_carried_to_the_next_struct_without_components() {
    let input = json(
        r#"{"description": {"identifier": "minecraft:camera", "category": "items"}, "components": {"minecraft:max_damage": 5, "minecraft:use_duration": 100000}}"#,
    );
    let out = run::<history::v1_10_0::Item>(&input);
    let components = at(&out.payload, "components").expect("no components");
    assert!(
        components.as_object().is_some_and(Object::is_empty),
        "the components are not empty: {components:?}"
    );
    assert!(
        at(&out.payload, "description/category").is_none(),
        "description.category was not moved to legacy"
    );
    assert!(
        at(&out.payload, "description/menu_category").is_none(),
        "a menu_category was created"
    );
}

#[test]
fn a_digger_without_triggers_is_not_copied_to_the_side_car() {
    let plain = json(
        r#"{"description": {"identifier": "minecraft:x"}, "components": {"minecraft:digger": {"destroy_speeds": [{"block": "minecraft:dirt", "speed": 6}]}}}"#,
    );
    let out = run::<history::v1_26_0::Item>(&plain);
    assert!(
        at(
            &out.payload,
            "__deprecated_components/legacy_on_dig_trigger"
        )
        .is_none(),
        "a digger without triggers was copied"
    );
}

#[test]
fn sound_events_are_written_by_their_canonical_name() {
    let input = json(
        r#"{"description": {"identifier": "minecraft:x"}, "components": {"minecraft:use_modifiers": {"use_duration": 1.0, "start_sound": "HURT"}, "minecraft:swing_sounds": {"attack_hit": "attack.strong"}, "minecraft:durability_sensor": {"durability_thresholds": [{"durability": 5, "sound_event": "break"}]}}}"#,
    );
    let out = run::<history::v1_26_30::Item>(&input);
    for (path, name) in [
        ("components/minecraft:use_modifiers/start_sound", "hurt"),
        (
            "components/minecraft:swing_sounds/attack_hit",
            "attack.strong",
        ),
        (
            "components/minecraft:durability_sensor/durability_thresholds/0/sound_event",
            "break",
        ),
    ] {
        assert_eq!(at(&out.payload, path), Some(&Value::from(name)), "{path}");
    }
}

/// A projectile item whose `minecraft:projectile` is `body`.
fn projectile_item(body: &str) -> Value {
    json(&format!(
        r#"{{"description": {{"identifier": "test:projectile_item"}}, "components": {{"minecraft:projectile": {{{body}}}}}}}"#
    ))
}

/// Runs the 1.26.50 -> 1.26.70 step on `input` as a document first written at `original`.
fn run_projectile_step(input: &Value, original: FormatVersion) -> StepOutput {
    let checks = Checks {
        load: allowlisted(),
        identifier: "test:projectile_item",
        ..Checks::default()
    };
    let run = Run {
        original_version: Some(original),
        ..Run::default()
    };
    step_output::<history::v1_26_50::Item>(input, run, &checks)
        .unwrap_or_else(|failure| panic!("the step failed: {failure:#?}"))
}

/// `srv_LegacyFormatProjectileItemWithoutMinimumCriticalPower_ShootProjectile_
/// ProjectileIsCritical`: 1.26.50 reads an absent `minimum_critical_power` as 0 (every shot can be
/// critical), 1.26.70 as -1; the step writes the 0 out so the item keeps its critical hits.
#[test]
fn a_1_26_50_projectile_without_minimum_critical_power_is_written_with_0() {
    let input = projectile_item(r#""projectile_entity": "minecraft:snowball""#);
    let out = run_projectile_step(&input, FormatVersion::new(1, 26, 50));
    assert_eq!(
        at(
            &out.payload,
            "components/minecraft:projectile/minimum_critical_power"
        ),
        Some(&Value::from(0.0)),
        "{:?}",
        out.payload
    );
    assert!(out.diagnostics.is_empty(), "{:#?}", out.diagnostics);
}

#[test]
fn an_explicit_minimum_critical_power_is_kept_by_the_1_26_70_step() {
    for written in ["-1", "0.5"] {
        let input = projectile_item(&format!(
            r#""minimum_critical_power": {written}, "projectile_entity": "minecraft:snowball""#
        ));
        let out = run_projectile_step(&input, FormatVersion::new(1, 26, 50));
        let expected: f64 = written.parse().unwrap();
        assert_eq!(
            at(
                &out.payload,
                "components/minecraft:projectile/minimum_critical_power"
            ),
            Some(&Value::from(expected)),
            "{written}"
        );
    }
}

/// A document first written below 1.26.30 is read by the legacy loader, whose projectile type
/// defaults the member to 0.0, so the game carries an explicit 0.0 into the newest format for it
/// too: the item keeps its critical hits.
#[test]
fn a_legacy_projectile_without_minimum_critical_power_is_written_with_0() {
    let input = projectile_item(r#""projectile_entity": "minecraft:snowball""#);
    let out = run_projectile_step(&input, FormatVersion::new(1, 26, 0));
    assert_eq!(
        at(
            &out.payload,
            "components/minecraft:projectile/minimum_critical_power"
        ),
        Some(&Value::from(0.0)),
        "{:?}",
        out.payload
    );
}
