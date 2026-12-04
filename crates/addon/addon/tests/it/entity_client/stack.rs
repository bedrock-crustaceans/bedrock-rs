//! Which definition of an identifier a resource stack ends up with, by
//! `description.min_engine_version`, and which family takes a file by its folder and payload.
//! Packs are listed highest priority first; every manifest is at 1.21.0 unless a test says
//! otherwise.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::document::{Document, Registry};
use bedrock_addon::families::entity_client::EntityClient;
use bedrock_addon::id::EntityId;
use bedrock_addon::pack::StackSet;
use bedrock_addon::visual::{Color, HasVisuals};

use super::common::*;
use super::stacks::*;

fn ghost_of(set: &StackSet) -> Option<&Document<EntityClient>> {
    entities(set).get(&EntityId::parse("demo:ghost"))
}

fn entities(set: &StackSet) -> &Registry<EntityClient> {
    set.resource.entities_client()
}

/// The files of the `EntityClientShadowed` infos, as `pack name/path`.
fn shadowed(set: &StackSet) -> Vec<String> {
    entities(set)
        .diagnostics()
        .filter(|f| {
            matches!(
                f.code.id(),
                "core/entity_client_shadowed"
                    | "core/entity_client_shadowed_older"
                    | "core/entity_client_shadowed_above_stack"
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

/// The texts of the `EntityClientShadowed` infos.
fn shadow_texts(set: &StackSet) -> Vec<String> {
    entities(set)
        .diagnostics()
        .filter(|f| {
            matches!(
                f.code.id(),
                "core/entity_client_shadowed"
                    | "core/entity_client_shadowed_older"
                    | "core/entity_client_shadowed_above_stack"
            )
        })
        .map(|f| f.code.to_string())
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

const FILE: &str = "entity/ghost.entity.json";

#[test]
fn at_one_min_engine_version_the_lower_pack_s_definition_is_merged_under_the_higher() {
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
    assert_eq!(entities(&set).len(), 1);
}

/// Two documents at one `min_engine_version`: the lower pack's with keys of another case, a
/// `true`, and two scripts; the higher pack's with a `false` and one script.
fn merge_details() -> (String, String) {
    let low = at_mev(
        None,
        r#""textures": {"Default": "textures/low"}, "enable_attachables": true, "hide_armor": true, "scripts": {"scale": "2.0", "parent_setup": "variable.a = 1;"}"#,
    );
    let high = at_mev(
        None,
        r#""textures": {"default": "textures/high"}, "enable_attachables": false, "scripts": {"scale": "3.0"}"#,
    );
    (low, high)
}

/// Keys that differ only in case are one key.
#[test]
fn merged_texture_keys_that_differ_only_in_case_are_one_key() {
    let (low, high) = merge_details();
    let set = stack(&[pack(&[(FILE, &high)]), pack(&[(FILE, &low)])]);
    let ghost = ghost_of(&set).unwrap();
    assert_eq!(ghost.description.slots.textures.len(), 1);
    assert_eq!(
        ghost.description.slots.textures["default"].as_str(),
        "textures/high"
    );
}

/// A later `false` overrides an earlier `true`; a member the later document leaves out keeps
/// the earlier value.
#[test]
fn a_merged_false_overrides_an_earlier_true() {
    let (low, high) = merge_details();
    let set = stack(&[pack(&[(FILE, &high)]), pack(&[(FILE, &low)])]);
    let ghost = ghost_of(&set).unwrap();
    assert!(!ghost.enable_attachables());
    assert!(ghost.hide_armor());
}

#[test]
fn a_merged_script_replaces_the_earlier_one_and_keeps_the_others() {
    let (low, high) = merge_details();
    let set = stack(&[pack(&[(FILE, &high)]), pack(&[(FILE, &low)])]);
    let ghost = ghost_of(&set).unwrap();
    let scripts = ghost.description.slots.scripts.as_ref().unwrap();
    assert_eq!(
        scripts.scale.as_ref().unwrap().source().unwrap().as_str(),
        "3.0"
    );
    assert!(scripts.parent_setup.is_some());
}

#[test]
fn identifiers_that_differ_only_in_case_are_one_identifier() {
    let (low, _) = merge_details();
    let upper = doc(
        "1.10.0",
        r#"{"identifier": "Demo:Ghost", "hide_armor": false}"#,
    );
    let set = stack(&[pack(&[(FILE, &upper)]), pack(&[(FILE, &low)])]);
    assert_eq!(entities(&set).len(), 1);
    assert!(!ghost_of(&set).unwrap().hide_armor());
}

/// A stack whose lower pack's scale is 2.0 and whose higher pack's is `high`.
fn scales(high: &str) -> StackSet {
    let low = ghost("1.26.0", r#""held_item_scale": 2.0"#);
    let high = ghost("1.26.0", &format!(r#""held_item_scale": {high}"#));
    stack(&[pack(&[(FILE, &high)]), pack(&[(FILE, &low)])])
}

#[test]
fn a_later_scale_at_or_below_zero_keeps_the_earlier_one() {
    assert_eq!(ghost_of(&scales("0")).unwrap().held_item_scale(), 2.0);
}

#[test]
fn a_later_scale_above_zero_replaces_the_earlier_one() {
    assert_eq!(ghost_of(&scales("0.5")).unwrap().held_item_scale(), 0.5);
}

/// A document at `min_engine_version` 1.8.0 and one at 1.16.0.
fn old_and_new() -> (String, String) {
    let old = at_mev(Some("1.8.0"), r#""geometry": {"a": "geometry.a"}"#);
    let new = at_mev(Some("1.16.0"), r#""textures": {"b": "textures/b"}"#);
    (old, new)
}

/// The low pack has the higher version: the high pack's document is ignored, and the reason
/// is in the text.
#[test]
fn a_higher_pack_s_document_below_the_loaded_min_engine_version_is_ignored_with_a_note() {
    let (old, new) = old_and_new();
    let set = stack(&[pack(&[(FILE, &old)]), pack(&[(FILE, &new)])]);
    let ghost = ghost_of(&set).unwrap();
    assert_eq!(ghost.origin().pack.name(), "pack 2");
    assert!(ghost.description.slots.geometry.is_empty());
    assert_eq!(shadowed(&set), ["pack 1/entity/ghost.entity.json"]);
    assert_eq!(
        shadow_texts(&set),
        ["client entity ignored: its min_engine_version is below the loaded definition's"]
    );
}

/// The ignored document is no layer unless the load keeps shadowed definitions.
#[test]
fn an_ignored_document_is_no_layer() {
    let (old, new) = old_and_new();
    let set = stack(&[pack(&[(FILE, &old)]), pack(&[(FILE, &new)])]);
    assert_eq!(
        entities(&set)
            .layers(&EntityId::parse("demo:ghost"))
            .count(),
        1
    );
}

/// The high pack's document at the higher version replaces the definition whole; no key of
/// the low pack survives.
#[test]
fn a_higher_pack_s_document_at_a_higher_version_replaces_the_definition_whole() {
    let (old, new) = old_and_new();
    let set = stack(&[pack(&[(FILE, &new)]), pack(&[(FILE, &old)])]);
    let ghost = ghost_of(&set).unwrap();
    assert_eq!(ghost.origin().pack.name(), "pack 1");
    assert!(ghost.description.slots.geometry.is_empty());
    assert_eq!(ghost.description.slots.textures.len(), 1);
    assert!(ghost.origin().contributors.is_empty());
    assert!(shadowed(&set).is_empty());
}

/// A document at `min_engine_version` 1.20.0.
fn future() -> String {
    at_mev(Some("1.20.0"), "")
}

/// A pack at manifest `min_engine_version` 1.16.0.
fn at_1_16<'a>(files: &'a [(&'a str, &'a str)]) -> TestPack<'a> {
    TestPack {
        min_engine_version: (1, 16, 0),
        files,
    }
}

/// The reason is in the text: no other document exists.
#[test]
fn a_document_above_the_stack_s_min_engine_version_is_ignored_with_a_note() {
    let future = future();
    let files = [(FILE, future.as_str())];
    let set = stack(&[at_1_16(&files), at_1_16(&[])]);
    assert!(ghost_of(&set).is_none());
    assert!(entities(&set).is_empty());
    assert_eq!(shadowed(&set), ["pack 1/entity/ghost.entity.json"]);
    assert_eq!(
        shadow_texts(&set),
        ["client entity ignored: its min_engine_version is above the stack's"]
    );
}

/// The stack's version is its highest manifest's: one pack at 1.20.0 lets the document in,
/// and exactly at the stack's version is not above it.
#[test]
fn a_document_at_the_stack_s_min_engine_version_loads() {
    let future = future();
    let files = [(FILE, future.as_str())];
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
fn of_the_vanilla_pair_the_document_at_min_engine_version_1_8_0_wins_in_either_order() {
    let modern = doc(
        "1.10.0",
        r#"{"identifier": "minecraft:guardian", "min_engine_version": "1.8.0", "textures": {"default": "textures/entity/guardian"}}"#,
    );
    let legacy = doc(
        "1.8.0",
        r#"{"identifier": "minecraft:guardian", "textures": {"default": "textures/entity/old"}}"#,
    );
    let id = EntityId::parse("minecraft:guardian");
    // Whichever file the walk reaches first, the 1.8.0 one wins.
    for (first, second) in [
        (
            ("entity/guardian.entity.json", modern.as_str()),
            ("entity/guardian.v1.0.entity.json", legacy.as_str()),
        ),
        (
            ("entity/a.json", legacy.as_str()),
            ("entity/b.json", modern.as_str()),
        ),
    ] {
        let set = stack(&[pack(&[first, second])]);
        let guardian = entities(&set).get(&id).unwrap();
        assert_eq!(
            guardian.description.slots.textures["default"].as_str(),
            "textures/entity/guardian"
        );
        assert_eq!(entities(&set).len(), 1);
    }
}

/// The lower pack's render controllers, `a` and `b`.
fn two_render_controllers() -> String {
    at_mev(
        None,
        r#""render_controllers": ["controller.render.a", "controller.render.b"]"#,
    )
}

#[test]
fn a_merged_render_controller_list_replaces_the_earlier_one() {
    let low = two_render_controllers();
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

#[test]
fn a_merged_document_without_render_controllers_keeps_the_earlier_list() {
    let low = two_render_controllers();
    let silent_high = at_mev(None, "");
    let set = stack(&[pack(&[(FILE, &silent_high)]), pack(&[(FILE, &low)])]);
    assert_eq!(
        ghost_of(&set).unwrap().visuals().render_controllers.len(),
        2
    );
}

/// A document at the legacy `min_engine_version` 1.2.6.
fn legacy() -> String {
    at_mev(Some("1.2.6"), r#""geometry": {"a": "geometry.a"}"#)
}

/// 1.2.6 is above an absent version's 0.0.0: the higher pack's document is ignored.
#[test]
fn a_legacy_min_engine_version_of_1_2_6_is_above_an_absent_one() {
    let low = legacy();
    let none = at_mev(None, r#""geometry": {"b": "geometry.b"}"#);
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
}

/// And it is 1.2.6, not more: 1.2.7 replaces it.
#[test]
fn a_min_engine_version_of_1_2_7_replaces_one_of_1_2_6() {
    let low = legacy();
    let above = at_mev(Some("1.2.7"), r#""geometry": {"c": "geometry.c"}"#);
    let set = stack(&[pack(&[(FILE, &above)]), pack(&[(FILE, &low)])]);
    let ghost = ghost_of(&set).unwrap();
    assert!(ghost.description.slots.geometry.contains_key("c"));
    assert!(!ghost.description.slots.geometry.contains_key("a"));
}

#[test]
fn a_merged_animate_list_replaces_the_earlier_one() {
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
fn a_merged_spawn_egg_replaces_the_earlier_one_whole() {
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
    assert_eq!(entities(&set).rejected().len(), 1);
}

/// The folder of a client entity outside `entity/`.
const ELSEWHERE: &str = "attachables/ghost.json";

/// A client entity whose texture is `textures/attached`.
fn attached() -> String {
    at_mev(None, r#""textures": {"default": "textures/attached"}"#)
}

/// The directory does not matter: an `attachables/` file with a `minecraft:client_entity`
/// payload is a client entity.
#[test]
fn a_client_entity_under_attachables_loads() {
    let alone = attached();
    let set = stack(&[pack(&[(ELSEWHERE, &alone)])]);
    let ghost = ghost_of(&set).expect("the client entity under attachables/");
    assert_eq!(ghost.origin().path.as_str(), ELSEWHERE);
    assert_eq!(entities(&set).diagnostics().count(), 0);
}

/// Every `entity/` folder is processed before any `attachables/` folder: the lower pack's
/// `attachables/` file is read after the higher pack's `entity/` file, and at one
/// `min_engine_version` it is merged over it.
#[test]
fn a_client_entity_under_attachables_is_merged_over_the_entity_folder_s() {
    let alone = attached();
    let in_entity = at_mev(
        None,
        r#""geometry": {"default": "geometry.e"}, "textures": {"default": "textures/entity"}"#,
    );
    let set = stack(&[pack(&[(FILE, &in_entity)]), pack(&[(ELSEWHERE, &alone)])]);
    let visuals = ghost_of(&set).unwrap().visuals();
    assert_eq!(visuals.geometry.unwrap()["default"].as_str(), "geometry.e");
    assert_eq!(
        visuals.textures.unwrap()["default"].as_str(),
        "textures/attached"
    );
    assert_eq!(entities(&set).len(), 1);
}

#[test]
fn a_file_with_both_payloads_under_attachables_is_a_client_entity() {
    let both = attached().replacen(
        r#""minecraft:client_entity""#,
        r#""minecraft:attachable": {"description": {"identifier": "demo:hat"}}, "minecraft:client_entity""#,
        1,
    );
    let set = stack(&[pack(&[(ELSEWHERE, &both)])]);
    assert!(ghost_of(&set).is_some());
}

/// An `entity/` file whose payload is `minecraft:attachable` is the attachable family's: the
/// client entity registry takes nothing from it and says nothing.
#[test]
fn an_attachable_payload_under_entity_is_left_to_the_attachables() {
    let attachable = r#"{"format_version": "1.8.0", "minecraft:attachable": {"description": {"identifier": "demo:sword", "animation_controllers": [{"a": "controller.animation.a"}]}}}"#;
    let ghost = ghost("1.10.0", "");
    let files = [
        ("entity/sword.json", attachable),
        ("entity/ghost.json", ghost.as_str()),
    ];
    let set = stack(&[pack(&files)]);
    let entities = set.resource.entities_client();
    assert_eq!(entities.len(), 1);
    assert!(entities.rejected().is_empty());
    assert!(entities.diagnostics().next().is_none());
}

#[test]
fn a_file_with_both_payloads_under_entity_loads_one_client_entity() {
    let text = both_payloads("1.10.0");
    let files = [("entity/both.json", text.as_str())];
    let set = stack(&[pack(&files)]);
    assert_eq!(set.resource.entities_client().len(), 1);
}

/// `item` is no member of a client entity: the file gives no client entity, from either
/// folder, and the one beside it loads.
#[test]
fn a_client_entity_with_an_item_member_is_skipped_from_either_folder() {
    let with_item = ghost("1.10.0", r#""item": "demo:sword""#);
    let other = with_item
        .replace("demo:ghost", "demo:other")
        .replace(r#", "item": "demo:sword""#, "");
    for folder in ["entity", "attachables"] {
        let path = format!("{folder}/ghost.json");
        let files = [
            (path.as_str(), with_item.as_str()),
            ("entity/other.json", other.as_str()),
        ];
        let set = stack(&[pack(&files)]);
        let entities = set.resource.entities_client();
        assert_eq!(entities.len(), 1, "{folder}");
        assert!(
            entities.get(&EntityId::parse("demo:other")).is_some(),
            "{folder}"
        );
        assert_eq!(entities.rejected().len(), 1, "{folder}");
        assert_eq!(
            entities.rejected()[0].origin.path.as_str(),
            path,
            "{folder}"
        );
        assert!(
            entities.rejected()[0].diagnostics.iter().any(|f| {
                f.code.id() == "core/child_not_valid"
                    && f.severity == Severity::Error
                    && f.location.json_path.to_string()
                        == "minecraft:client_entity/description/item"
            }),
            "{folder}"
        );
    }
}

/// Which payload a file holds is read as any member written twice: the last
/// `minecraft:client_entity` is no object, so with the attachable beside it the file is the
/// attachable family's.
#[test]
fn of_a_payload_written_twice_the_last_decides_the_family() {
    let twice = r#"{"format_version": "1.26.0", "minecraft:client_entity": {"description": {"identifier": "demo:ghost"}}, "minecraft:client_entity": 1, "minecraft:attachable": {}}"#;
    let once = r#"{"format_version": "1.26.0", "minecraft:client_entity": 1, "minecraft:client_entity": {"description": {"identifier": "demo:ghost"}}, "minecraft:attachable": {}}"#;
    let files = [("entity/twice.json", twice), ("entity/once.json", once)];
    let set = stack(&[pack(&files)]);
    let entities = set.resource.entities_client();
    assert_eq!(entities.len(), 1);
    assert_eq!(entities.rejected().len(), 0);
    assert_eq!(
        entities.iter().next().unwrap().1.origin().path.as_str(),
        "entity/once.json"
    );
}

/// What is no client entity under `attachables/` is the attachable family's: an attachable,
/// a file without a payload, a file that is no JSON. The client entities say nothing of it.
#[test]
fn an_attachables_file_that_is_no_entity_client_is_left_to_the_attachables() {
    let set = stack(&[pack(&[
        (
            "attachables/hat.json",
            r#"{"format_version": "1.10.0", "minecraft:attachable": {"description": {"identifier": "demo:hat"}}}"#,
        ),
        ("attachables/empty.json", "{}"),
        ("attachables/broken.json", "{ not json"),
        ("attachables/notes.txt", "x"),
    ])]);
    assert!(entities(&set).is_empty());
    assert!(entities(&set).rejected().is_empty());
    assert_eq!(entities(&set).diagnostics().count(), 0);
}

// ---- a larger stack ----

#[test]
fn a_2_000_identifier_stack_merges_and_ignores_by_min_engine_version() {
    fn borrowed(files: &[(String, String)]) -> Vec<(&str, &str)> {
        files
            .iter()
            .map(|(path, text)| (path.as_str(), text.as_str()))
            .collect()
    }

    // 3 000 files in two packs: the lower pack defines 2 000 identifiers; the upper pack
    // defines the first 1 000 again, alternately with the same `min_engine_version` (merged
    // into the lower definition) and with a lower one (ignored, with a
    // `EntityClientShadowed` info). What the registry holds, without a time bound: the cost
    // of the merge is pinned on the combine alone (`entity/client/load.rs`).
    const IDENTIFIERS: usize = 2_000;
    let file = |i: usize, mev: &str, texture: &str| {
        (
            format!("entity/e{i}.entity.json"),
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
    let registry = entities(&set);
    assert_eq!(registry.len(), IDENTIFIERS);
    assert_eq!(registry.rejected().len(), 0);
    // A quarter of the identifiers is merged from both packs, a quarter keeps the lower
    // pack's definition with the upper one ignored, and half is the lower pack's alone.
    assert_eq!(shadowed(&set).len(), IDENTIFIERS / 4);
    assert_eq!(registry.diagnostics().count(), IDENTIFIERS / 4);
    let mut merged = 0;
    for i in 0..IDENTIFIERS {
        let entity = registry
            .get(&EntityId::parse(format!("demo:e{i}")))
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

/// An `entity/` file is walked by the client entities and by the attachables, and the driver
/// tells each collection of a file it cannot read. A report lists the file once per pack:
/// the same file of two packs is two files, the same file of two collections one.
#[cfg(feature = "item")]
#[test]
fn an_unreadable_entity_file_is_reported_once_by_the_stack() {
    fn unread<'a>(findings: impl Iterator<Item = &'a Diagnostic>) -> Vec<(String, Severity)> {
        let mut found: Vec<(String, Severity)> = findings
            .filter(|f| f.code.id() == "core/read_error")
            .map(|f| {
                (
                    format!(
                        "{}/{}",
                        f.location.pack.as_ref().unwrap().name(),
                        f.location.path.as_ref().unwrap()
                    ),
                    f.severity,
                )
            })
            .collect();
        found.sort_by(|a, b| a.0.cmp(&b.0));
        found
    }

    use bedrock_addon::diagnostic::Diagnostic;

    let files = [("entity/ghost.json", "{}"), ("entity/other.json", "{}")];
    let set = stack_with_unread(
        &[pack(&files), pack(&files)],
        &["p1/entity/ghost.json", "p2/entity/ghost.json"],
    );
    let once = [
        ("pack 1/entity/ghost.json".to_owned(), Severity::Error),
        ("pack 2/entity/ghost.json".to_owned(), Severity::Error),
    ];
    // Both collections were loaded and neither has a definition from the unread file.
    assert!(entities(&set).iter().next().is_none());
    assert!(set.resource.attachables().iter().next().is_none());
    assert_eq!(unread(set.resource.report().iter()), once);
    assert_eq!(unread(set.load_all().iter()), once);
}

/// Until the link pass runs, a document with references nothing defines loads, and loading
/// says nothing of them: vanilla resolves geometry, animations and render controllers lazily
/// and checks particles and materials against other groups.
#[test]
fn loading_alone_resolves_no_reference_and_keeps_every_entry() {
    let ghost = ghost(
        "1.10.0",
        r#""materials": {"default": "no_such_material"}, "geometry": {"default": "geometry.nope"}, "particle_effects": {"x": "demo:nope"}, "animations": {"a": "animation.nope"}, "render_controllers": ["controller.render.nope"], "sound_effects": {"s": "nope"}"#,
    );
    let files = [(FILE, ghost.as_str())];
    let set = stack(&[pack(&files)]);
    let entities = entities(&set);
    let entity = entities.get(&EntityId::parse("demo:ghost")).unwrap();
    silent(entity.diagnostics());
    assert!(entities.diagnostics().next().is_none());
    // The entry vanilla would skip is kept: nothing here knows the particle group.
    assert!(
        entity
            .description
            .slots
            .particle_effects
            .as_ref()
            .unwrap()
            .contains_key("x")
    );
}
