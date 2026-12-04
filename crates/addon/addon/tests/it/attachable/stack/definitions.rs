//! Which definition of an identifier a stack ends up with, by `description.min_engine_version`
//! (the resolver shared with client entities): merged, replaced or ignored.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::document::{Document, Registry};
use bedrock_addon::families::attachable::Attachable;
use bedrock_addon::id::AttachableId;
use bedrock_addon::pack::StackSet;
use bedrock_addon::visual::{Color, HasVisuals};

use crate::attachable::common::*;
use crate::attachable::stacks::*;

fn ghost_of(set: &StackSet) -> Option<&Document<Attachable>> {
    attachables(set).get(&AttachableId::parse("demo:ghost"))
}

fn attachables(set: &StackSet) -> &Registry<Attachable> {
    set.resource.attachables()
}

/// The files of the `AttachableShadowed` infos, as `pack name/path`.
fn shadowed(set: &StackSet) -> Vec<String> {
    attachables(set)
        .diagnostics()
        .filter(|f| {
            matches!(
                f.code.id(),
                "core/attachable_shadowed"
                    | "core/attachable_shadowed_older"
                    | "core/attachable_shadowed_above_stack"
            )
        })
        .map(|f| {
            assert_eq!(f.severity, Severity::Info);
            format!(
                "{}/{}",
                f.location.pack.as_ref().unwrap().name(),
                f.location.path.as_ref().unwrap()
            )
        })
        .collect()
}

/// A 1.10.0 `demo:ghost` with `members`, at `min_engine_version` `mev` when given.
fn at_mev(mev: Option<&str>, members: &str) -> String {
    let mev = mev.map_or(String::new(), |v| format!(r#""min_engine_version": "{v}""#));
    let all: Vec<&str> = [mev.as_str(), members]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect();
    ghost("1.10.0", &all.join(", "))
}

const FILE: &str = "attachables/ghost.json";

#[test]
fn two_documents_of_equal_version_merge() {
    let low = at_mev(
        None,
        r#""geometry": {"default": "geometry.low"}, "textures": {"default": "textures/low"}"#,
    );
    let high = at_mev(None, r#""textures": {"default": "textures/other"}"#);
    let set = stack(&[pack(&[(FILE, &high)]), pack(&[(FILE, &low)])]);
    let ghost = ghost_of(&set).unwrap();
    let visuals = ghost.visuals();
    assert_eq!(
        visuals.geometry("default").unwrap().as_str(),
        "geometry.low"
    );
    assert_eq!(
        visuals.texture("default").unwrap().as_str(),
        "textures/other"
    );
    // The merged definition is the higher pack's document, with the lower one contributing.
    assert_eq!(ghost.origin().pack.name(), "pack 1");
    assert_eq!(ghost.origin().contributors.len(), 1);
    assert_eq!(ghost.origin().contributors[0].name(), "pack 2");
    assert!(shadowed(&set).is_empty());
    assert_eq!(attachables(&set).len(), 1);
}

/// In a merge a later `false` overrides an earlier `true` and a later scale replaces the
/// earlier one; a member only the earlier document has stays.
#[test]
fn a_later_document_s_members_override_the_earlier_ones_in_a_merge() {
    let low = at_mev(
        None,
        r#""textures": {"default": "textures/low"}, "enable_attachables": true, "hide_armor": true, "scripts": {"scale": "2.0", "parent_setup": "variable.a = 1;"}"#,
    );
    let high = at_mev(
        None,
        r#""textures": {"default": "textures/high"}, "enable_attachables": false, "scripts": {"scale": "3.0"}"#,
    );
    let set = stack(&[pack(&[(FILE, &high)]), pack(&[(FILE, &low)])]);
    let ghost = ghost_of(&set).unwrap();
    assert_eq!(
        ghost.description.slots.textures["default"].as_str(),
        "textures/high"
    );
    assert!(!ghost.enable_attachables());
    assert!(ghost.hide_armor());
    let scripts = ghost.description.slots.scripts.as_ref().unwrap();
    assert_eq!(
        scripts.scale.as_ref().unwrap().source().unwrap().as_str(),
        "3.0"
    );
    assert!(scripts.parent_setup.is_some());
}

/// Keys that differ only in case are one key of the merged map.
#[test]
fn map_keys_that_differ_only_in_case_merge_into_one() {
    let low = at_mev(None, r#""textures": {"Default": "textures/low"}"#);
    let high = at_mev(None, r#""textures": {"default": "textures/high"}"#);
    let set = stack(&[pack(&[(FILE, &high)]), pack(&[(FILE, &low)])]);
    let ghost = ghost_of(&set).unwrap();
    assert_eq!(ghost.description.slots.textures.len(), 1);
    assert_eq!(
        ghost.description.slots.textures["default"].as_str(),
        "textures/high"
    );
}

/// Identifiers that differ only in case are one identifier.
#[test]
fn identifiers_that_differ_only_in_case_merge_into_one() {
    let low = at_mev(None, r#""hide_armor": true"#);
    let upper = doc(
        "1.10.0",
        r#"{"identifier": "Demo:Ghost", "hide_armor": false}"#,
    );
    let set = stack(&[pack(&[(FILE, &upper)]), pack(&[(FILE, &low)])]);
    assert_eq!(attachables(&set).len(), 1);
    assert!(!ghost_of(&set).unwrap().hide_armor());
}

#[test]
fn a_later_scale_at_or_below_zero_keeps_the_earlier_one() {
    let low = ghost("1.26.0", r#""held_item_scale": 2.0"#);
    let high = ghost("1.26.0", r#""held_item_scale": 0"#);
    let set = stack(&[pack(&[(FILE, &high)]), pack(&[(FILE, &low)])]);
    assert_eq!(ghost_of(&set).unwrap().held_item_scale(), 2.0);
    // Above 0 it replaces.
    let high = ghost("1.26.0", r#""held_item_scale": 0.5"#);
    let set = stack(&[pack(&[(FILE, &high)]), pack(&[(FILE, &low)])]);
    assert_eq!(ghost_of(&set).unwrap().held_item_scale(), 0.5);
}

/// A higher pack's document with a lower `min_engine_version` is ignored, and is no layer
/// unless the load keeps shadowed definitions.
#[test]
fn a_higher_pack_s_document_with_a_lower_version_is_ignored() {
    let old = at_mev(Some("1.8.0"), r#""geometry": {"a": "geometry.a"}"#);
    let new = at_mev(Some("1.16.0"), r#""textures": {"b": "textures/b"}"#);
    let set = stack(&[pack(&[(FILE, &old)]), pack(&[(FILE, &new)])]);
    let ghost = ghost_of(&set).unwrap();
    assert_eq!(ghost.origin().pack.name(), "pack 2");
    assert!(ghost.description.slots.geometry.is_empty());
    assert_eq!(shadowed(&set), ["pack 1/attachables/ghost.json"]);
    assert_eq!(
        attachables(&set)
            .layers(&AttachableId::parse("demo:ghost"))
            .count(),
        1
    );
}

/// A higher pack's document with a higher `min_engine_version` replaces the definition whole:
/// no key of the lower pack survives.
#[test]
fn a_higher_version_replaces_the_definition_whole() {
    let old = at_mev(Some("1.8.0"), r#""geometry": {"a": "geometry.a"}"#);
    let new = at_mev(Some("1.16.0"), r#""textures": {"b": "textures/b"}"#);
    let set = stack(&[pack(&[(FILE, &new)]), pack(&[(FILE, &old)])]);
    let ghost = ghost_of(&set).unwrap();
    assert_eq!(ghost.origin().pack.name(), "pack 1");
    assert!(ghost.description.slots.geometry.is_empty());
    assert_eq!(ghost.description.slots.textures.len(), 1);
    assert!(ghost.origin().contributors.is_empty());
    assert!(shadowed(&set).is_empty());
}

#[test]
fn a_document_above_the_stack_s_version_is_ignored() {
    let future = at_mev(Some("1.20.0"), "");
    let files = [(FILE, future.as_str())];
    let at_1_16 = |files| TestPack {
        min_engine_version: (1, 16, 0),
        files,
    };
    let set = stack(&[at_1_16(&files), at_1_16(&[])]);
    assert!(ghost_of(&set).is_none());
    assert!(attachables(&set).is_empty());
    assert_eq!(shadowed(&set), ["pack 1/attachables/ghost.json"]);
    // The stack's version is its highest manifest's: one pack at 1.20.0 lets the document in,
    // and exactly at the stack's version is not above it.
    let set = stack(&[
        at_1_16(&files),
        TestPack {
            min_engine_version: (1, 20, 0),
            files: &[],
        },
    ]);
    assert!(ghost_of(&set).is_some());
    assert!(shadowed(&set).is_empty());
}

#[test]
fn the_document_with_a_min_engine_version_wins_over_one_without_in_either_order() {
    let modern = doc(
        "1.10.0",
        r#"{"identifier": "minecraft:guardian", "min_engine_version": "1.8.0", "textures": {"default": "textures/entity/guardian"}}"#,
    );
    let legacy = doc(
        "1.8.0",
        r#"{"identifier": "minecraft:guardian", "textures": {"default": "textures/entity/old"}}"#,
    );
    let id = AttachableId::parse("minecraft:guardian");
    // Whichever file the walk reaches first, the 1.8.0 one wins.
    for (first, second) in [
        (
            ("attachables/guardian.json", modern.as_str()),
            ("attachables/guardian.v1.0.json", legacy.as_str()),
        ),
        (
            ("attachables/a.json", legacy.as_str()),
            ("attachables/b.json", modern.as_str()),
        ),
    ] {
        let set = stack(&[pack(&[first, second])]);
        let guardian = attachables(&set).get(&id).unwrap();
        assert_eq!(
            guardian.description.slots.textures["default"].as_str(),
            "textures/entity/guardian"
        );
        assert_eq!(attachables(&set).len(), 1);
    }
}

#[test]
fn a_later_render_controllers_list_replaces_the_earlier_one() {
    let low = at_mev(
        None,
        r#""render_controllers": ["controller.render.a", "controller.render.b"]"#,
    );
    let high = at_mev(None, r#""render_controllers": ["controller.render.c"]"#);
    let set = stack(&[pack(&[(FILE, &high)]), pack(&[(FILE, &low)])]);
    let ghost = ghost_of(&set).unwrap();
    let controllers: Vec<String> = ghost
        .visuals()
        .render_controllers
        .iter()
        .map(|c| c.controller().unwrap().as_str().to_owned())
        .collect();
    assert_eq!(controllers, ["controller.render.c"]);
}

/// A later document without `render_controllers` keeps the earlier list.
#[test]
fn a_later_document_without_render_controllers_keeps_the_earlier_list() {
    let low = at_mev(
        None,
        r#""render_controllers": ["controller.render.a", "controller.render.b"]"#,
    );
    let silent_high = at_mev(None, "");
    let set = stack(&[pack(&[(FILE, &silent_high)]), pack(&[(FILE, &low)])]);
    assert_eq!(
        ghost_of(&set).unwrap().visuals().render_controllers.len(),
        2
    );
}

#[test]
fn a_version_below_1_8_0_still_outranks_an_absent_one() {
    let low = at_mev(Some("1.2.6"), r#""geometry": {"a": "geometry.a"}"#);
    let none = at_mev(None, r#""geometry": {"b": "geometry.b"}"#);
    // 1.2.6 is above an absent version's 0.0.0: the higher pack's document is ignored.
    let set = stack(&[pack(&[(FILE, &none)]), pack(&[(FILE, &low)])]);
    assert!(
        ghost_of(&set)
            .unwrap()
            .description
            .slots
            .geometry
            .contains_key("a")
    );
    assert_eq!(shadowed(&set).len(), 1);
    // And it is 1.2.6, not more: 1.2.7 replaces it.
    let above = at_mev(Some("1.2.7"), r#""geometry": {"c": "geometry.c"}"#);
    let set = stack(&[pack(&[(FILE, &above)]), pack(&[(FILE, &low)])]);
    let ghost = ghost_of(&set).unwrap();
    assert!(ghost.description.slots.geometry.contains_key("c"));
    assert!(!ghost.description.slots.geometry.contains_key("a"));
}

#[test]
fn a_later_animate_list_replaces_the_earlier_one() {
    let animations =
        r#""animations": {"a": "animation.a", "b": "animation.b", "c": "animation.c"}"#;
    let low = at_mev(
        None,
        &format!(r#"{animations}, "scripts": {{"animate": ["a", "b"]}}"#),
    );
    let high = at_mev(
        None,
        &format!(r#"{animations}, "scripts": {{"animate": ["c"]}}"#),
    );
    let set = stack(&[pack(&[(FILE, &high)]), pack(&[(FILE, &low)])]);
    let ghost = ghost_of(&set).unwrap();
    let animate = ghost
        .description
        .slots
        .scripts
        .as_ref()
        .unwrap()
        .animate
        .as_ref()
        .unwrap();
    let names: Vec<_> = animate.iter().map(|entry| entry.name().unwrap()).collect();
    assert_eq!(names, ["c"]);
}

#[test]
fn a_later_spawn_egg_replaces_the_earlier_one_whole() {
    let low = at_mev(None, r#""spawn_egg": {"texture": "x", "texture_index": 3}"#);
    let high = at_mev(None, r##""spawn_egg": {"base_color": "#00ff00"}"##);
    let set = stack(&[pack(&[(FILE, &high)]), pack(&[(FILE, &low)])]);
    let ghost = ghost_of(&set).unwrap();
    let egg = ghost
        .description
        .slots
        .spawn_egg
        .as_ref()
        .unwrap()
        .resolved();
    assert_eq!(egg.texture, "");
    assert_eq!(egg.texture_index, 0);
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

#[test]
fn a_rejected_document_takes_no_part_and_is_listed() {
    let good = at_mev(None, r#""geometry": {"a": "geometry.a"}"#);
    let bad = at_mev(Some("1.20.0"), r#""render_distance": 3"#);
    let set = stack(&[pack(&[(FILE, &bad)]), pack(&[(FILE, &good)])]);
    assert!(
        ghost_of(&set)
            .unwrap()
            .description
            .slots
            .geometry
            .contains_key("a")
    );
    assert_eq!(attachables(&set).rejected().len(), 1);
}

#[test]
fn a_merge_invents_no_member() {
    // `animations` and `sound_effects` are absent from both documents: the merged definition
    // has neither, and writes neither.
    let low = at_mev(None, r#""textures": {"default": "a"}"#);
    let high = at_mev(None, r#""textures": {"other": "b"}"#);
    let set = stack(&[pack(&[(FILE, &high)]), pack(&[(FILE, &low)])]);
    let wand = ghost_of(&set).unwrap();
    assert_eq!(wand.description.slots.textures.len(), 2);
    assert_eq!(wand.description.slots.animations, None);
    assert_eq!(wand.description.slots.sound_effects, None);
    let written = wand.to_json().unwrap();
    assert!(!written.contains("animations"), "{written}");
    assert!(!written.contains("sound_effects"), "{written}");
    // One side's member, empty or not, is the merged one's.
    let low = at_mev(None, r#""animations": {}"#);
    let high = at_mev(None, r#""sound_effects": {"s": "mob.wand"}"#);
    let set = stack(&[pack(&[(FILE, &high)]), pack(&[(FILE, &low)])]);
    let wand = ghost_of(&set).unwrap();
    assert!(
        wand.description
            .slots
            .animations
            .as_ref()
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        wand.description.slots.sound_effects.as_ref().unwrap().len(),
        1
    );
}

#[test]
fn a_stack_of_2_000_identifiers_merges_and_ignores_by_min_engine_version() {
    fn borrowed(files: &[(String, String)]) -> Vec<(&str, &str)> {
        files
            .iter()
            .map(|(path, text)| (path.as_str(), text.as_str()))
            .collect()
    }

    // 3 000 files in two packs: the lower pack defines 2 000 identifiers; the upper pack
    // defines the first 1 000 again, alternately with the same `min_engine_version` (merged
    // into the lower definition) and with a lower one (ignored, with a
    // `AttachableShadowed` info). What the registry holds, without a time bound: the cost
    // of the merge is pinned on the combine alone (`entity/client/load.rs`).
    const IDENTIFIERS: usize = 2_000;
    let file = |i: usize, mev: &str, texture: &str| {
        (
            format!("attachables/e{i}.json"),
            doc(
                "1.26.0",
                &format!(
                    r#"{{"identifier": "demo:e{i}", "min_engine_version": "{mev}", "textures": {{"default": "textures/{texture}"}}}}"#
                ),
            ),
        )
    };
    let lower: Vec<(String, String)> = (0..IDENTIFIERS)
        .map(|i| file(i, "1.20.0", "lower"))
        .collect();
    let upper: Vec<(String, String)> = (0..IDENTIFIERS / 2)
        .map(|i| file(i, if i % 2 == 0 { "1.20.0" } else { "1.10.0" }, "upper"))
        .collect();
    let (upper, lower) = (borrowed(&upper), borrowed(&lower));
    let set = stack(&[pack(&upper), pack(&lower)]);
    let registry = attachables(&set);
    assert_eq!(registry.len(), IDENTIFIERS);
    assert_eq!(registry.rejected().len(), 0);
    // A quarter of the identifiers is merged from both packs, a quarter keeps the lower
    // pack's definition with the upper one ignored, and half is the lower pack's alone.
    assert_eq!(shadowed(&set).len(), IDENTIFIERS / 4);
    assert_eq!(registry.diagnostics().count(), IDENTIFIERS / 4);
    let mut merged = 0;
    for i in 0..IDENTIFIERS {
        let entity = registry
            .get(&AttachableId::parse(format!("demo:e{i}")))
            .unwrap();
        let texture = entity
            .visuals()
            .texture("default")
            .unwrap()
            .as_str()
            .to_owned();
        let contributors = entity.origin().contributors.len();
        if i < IDENTIFIERS / 2 && i % 2 == 0 {
            assert_eq!(
                (texture.as_str(), contributors),
                ("textures/upper", 1),
                "{i}"
            );
            assert_eq!(entity.origin().pack.name(), "pack 1");
            merged += 1;
        } else {
            assert_eq!(
                (texture.as_str(), contributors),
                ("textures/lower", 0),
                "{i}"
            );
            assert_eq!(entity.origin().pack.name(), "pack 2");
        }
    }
    assert_eq!(merged, IDENTIFIERS / 4);
}

/// `example:wand` at 1.10.0 with `members`, at `attachables/wand.json`.
fn wand(members: &str) -> String {
    let comma = if members.is_empty() { "" } else { ", " };
    doc(
        "1.10.0",
        &format!(r#"{{"identifier": "example:wand"{comma}{members}}}"#),
    )
}

#[test]
fn an_attachable_and_a_client_entity_of_one_identifier_load_apart() {
    // What loading does today, with or without the link pass: neither merges into the other.
    const ENTITY: &str = r#"{"format_version": "1.10.0", "minecraft:client_entity": {"description": {"identifier": "Example:Wand", "textures": {"default": "textures/entity"}}}}"#;
    let wand = wand(r#""textures": {"other": "textures/attachable"}"#);
    let files = [
        ("entity/wand.entity.json", ENTITY),
        ("attachables/wand.json", wand.as_str()),
    ];
    let set = stack(&[pack(&files)]);
    let attachables = set.resource.attachables();
    let own = attachables
        .get(&AttachableId::parse("example:wand"))
        .unwrap();
    assert_eq!(own.description.slots.textures.len(), 1);
    assert_eq!(
        own.description.slots.textures["other"].as_str(),
        "textures/attachable"
    );
    assert_eq!(attachables.len(), 1);
    assert!(
        attachables
            .diagnostics()
            .all(|f| f.severity < Severity::Warning)
    );
    #[cfg(feature = "entity_client")]
    {
        let entities = set.resource.entities_client();
        let entity = entities
            .get(&bedrock_addon::id::EntityId::parse("example:wand"))
            .unwrap();
        assert_eq!(entity.description.slots.textures.len(), 1);
        assert!(entity.description.slots.textures.contains_key("default"));
    }
}

/// Until the link pass runs, a document with references nothing defines loads, and loading
/// says nothing of them.
#[test]
fn loading_alone_resolves_no_reference() {
    let wand = wand(
        r#""item": {"example:nothing": "1"}, "materials": {"default": "no_such_material"}, "geometry": {"default": "geometry.nope"}, "particle_effects": {"x": "demo:nope"}, "animations": {"a": "animation.nope"}, "render_controllers": ["controller.render.nope"], "sound_effects": {"s": "nope"}"#,
    );
    let files = [("attachables/wand.json", wand.as_str())];
    let set = stack(&[pack(&files)]);
    let attachables = set.resource.attachables();
    let own = attachables
        .get(&AttachableId::parse("example:wand"))
        .unwrap();
    assert!(
        own.diagnostics()
            .iter()
            .all(|f| f.code.id() == "core/molang_not_checked")
    );
    assert!(
        attachables
            .diagnostics()
            .all(|f| f.code.id() == "core/molang_not_checked")
    );
    assert_eq!(own.bound_items().len(), 1);
    assert!(
        own.description
            .slots
            .particle_effects
            .as_ref()
            .unwrap()
            .contains_key("x")
    );
}
