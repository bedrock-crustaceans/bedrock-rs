//! The aim-assist group of a pack stack (`stack.aim_assist()`): which definition wins, which
//! files are read, what a refused file registers, and the references of the link pass. The
//! documents themselves are tested in `bedrock_addon_family_aim_assist`.

use bedrock_addon::diagnostic::{Diagnostics, Kind, Severity};
use bedrock_addon::id::{AimAssistCategoryId, AimAssistPresetId};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{Behavior, PackOrigin, PackRepository, PackStack, WorldPacks};

use super::common::*;
use super::pack_common::bp;
use super::stacks::{leak, stack};

fn preset_id(text: &str) -> AimAssistPresetId {
    AimAssistPresetId::parse(text)
}

/// Two packs, top first: the top one has preset `test:p` and category `test:c`; the one below
/// has its own `test:p` under another file name, a preset `test:q`, and a file with `test:c`
/// and `test:only_below`.
fn layered_stack() -> PackStack<Behavior> {
    stack(&[
        &[
            (
                "aim_assist/presets/p.json",
                preset_json(
                    "1.21.120",
                    r#""identifier": "test:p", "hand_settings": "test:top""#,
                ),
            ),
            (
                "aim_assist/categories/c.json",
                categories_json("1.21.50", &category("test:c", r#""entity_default": 9"#)),
            ),
        ],
        &[
            (
                "aim_assist/presets/other_name.json",
                preset_json(
                    "1.21.120",
                    r#""identifier": "test:p", "hand_settings": "test:bottom", "default_item_settings": "test:d""#,
                ),
            ),
            (
                "aim_assist/presets/q.json",
                preset_json("1.21.50", r#""identifier": "test:q""#),
            ),
            (
                "aim_assist/categories/c.json",
                categories_json(
                    "1.21.50",
                    &format!(
                        "{}, {}",
                        category("test:c", r#""entity_default": 1, "block_default": 2"#),
                        category("test:only_below", "")
                    ),
                ),
            ),
        ],
    ])
}

#[test]
fn the_higher_packs_preset_replaces_the_lower_one_whole() {
    let stack = layered_stack();
    let aim = stack.aim_assist();
    assert_eq!(aim.presets.len(), 2);
    let kept = aim.presets.get(&preset_id("test:p")).unwrap();
    assert_eq!(kept.hand_settings.as_ref().unwrap().as_str(), "test:top");
    assert_eq!(
        kept.default_item_settings, None,
        "replaced whole, not merged"
    );
    assert_eq!(kept.origin().pack.name(), "bp 1");
    assert!(aim.presets.contains(&preset_id("test:q")));
}

#[test]
fn categories_are_registered_one_by_one_so_the_lower_packs_other_category_stays() {
    let stack = layered_stack();
    let aim = stack.aim_assist();
    assert_eq!(aim.categories.len(), 2);
    let category = aim
        .categories
        .get(&AimAssistCategoryId::parse("test:c"))
        .unwrap();
    assert_eq!(category.priorities.entity_default(), 9);
    assert_eq!(category.priorities.block_default, None);
    assert_eq!(category.origin().pack.name(), "bp 1");
    assert!(
        aim.categories
            .contains(&AimAssistCategoryId::parse("test:only_below"))
    );
}

#[test]
fn each_replaced_definition_is_reported_as_shadowed_and_nothing_worse() {
    let stack = layered_stack();
    let aim = stack.aim_assist();
    assert!(aim.diagnostics().all(|f| f.severity < Severity::Warning));
    assert_eq!(
        aim.diagnostics()
            .filter(|f| f.code.id() == "core/shadowed_definition")
            .count(),
        2
    );
}

#[test]
fn the_stack_computes_its_aim_assist_group_once() {
    let stack = layered_stack();
    assert!(std::ptr::eq(stack.aim_assist(), stack.aim_assist()));
}

#[test]
fn within_one_pack_the_later_file_replaces_the_earlier_one() {
    let stack = stack(&[&[
        (
            "aim_assist/presets/a.json",
            preset_json(
                "1.21.120",
                r#""identifier": "test:p", "hand_settings": "test:a""#,
            ),
        ),
        (
            "aim_assist/presets/b.json",
            preset_json(
                "1.21.120",
                r#""identifier": "test:p", "hand_settings": "test:b""#,
            ),
        ),
    ]]);
    let kept = stack
        .aim_assist()
        .presets
        .get(&preset_id("test:p"))
        .unwrap();
    assert_eq!(kept.hand_settings.as_ref().unwrap().as_str(), "test:b");
}

/// One pack with json files at the walked places, and others that are not walked.
fn pack_with_walked_and_unwalked_files() -> PackStack<Behavior> {
    let preset =
        |identifier: &str| preset_json("1.21.120", &format!(r#""identifier": "{identifier}""#));
    stack(&[&[
        ("aim_assist/presets/x.json", preset("test:x")),
        ("aim_assist/presets/sub/x.json", preset("test:nested")),
        ("aim_assist/presets/x.JSON", preset("test:upper")),
        ("aim_assist/presets/x.jsonc", preset("test:jsonc")),
        ("aim_assist/x.json", preset("test:above")),
        ("cameras/presets/x.json", preset("test:in_cameras")),
        (
            "aim_assist/categories/c.json",
            categories_json("1.21.50", &category("test:c", "")),
        ),
        (
            "aim_assist/categories/sub/c.json",
            categories_json("1.21.50", &category("test:nested", "")),
        ),
        (
            "aim_assist/categories/c.JSON",
            categories_json("1.21.50", &category("test:upper", "")),
        ),
    ]])
}

#[test]
fn only_json_files_directly_in_the_presets_folder_are_read() {
    let stack = pack_with_walked_and_unwalked_files();
    let presets: Vec<&str> = stack
        .aim_assist()
        .presets
        .iter()
        .map(|(id, _)| id.as_str())
        .collect();
    assert_eq!(presets, ["test:x"]);
}

#[test]
fn only_json_files_directly_in_the_categories_folder_are_read() {
    let stack = pack_with_walked_and_unwalked_files();
    let categories: Vec<&str> = stack
        .aim_assist()
        .categories
        .iter()
        .map(|(id, _)| id.as_str())
        .collect();
    assert_eq!(categories, ["test:c"]);
}

#[test]
fn the_files_that_are_not_read_raise_nothing() {
    let stack = pack_with_walked_and_unwalked_files();
    assert_eq!(stack.aim_assist().diagnostics().count(), 0);
}

/// One pack with a categories file and a preset file that are each refused, and a good
/// categories file.
fn pack_with_refused_files() -> PackStack<Behavior> {
    stack(&[&[
        (
            "aim_assist/categories/bad.json",
            categories_json(
                "1.21.50",
                &format!(
                    "{}, {}",
                    category("test:melee", ""),
                    category("default", "")
                ),
            ),
        ),
        (
            "aim_assist/categories/good.json",
            categories_json("1.21.50", &category("test:ranged", "")),
        ),
        (
            "aim_assist/presets/bad.json",
            preset_json("1.21.120", r#""identifier": "nonamespace""#),
        ),
    ]])
}

#[test]
fn a_rejected_categories_file_registers_none_of_its_categories() {
    let stack = pack_with_refused_files();
    let aim = stack.aim_assist();
    let categories: Vec<&str> = aim.categories.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(categories, ["test:ranged"]);
    assert_eq!(aim.categories.rejected().len(), 1);
    assert_eq!(
        aim.categories.rejected()[0].origin.path.as_str(),
        "aim_assist/categories/bad.json"
    );
}

#[test]
fn a_rejected_preset_file_registers_no_preset() {
    let stack = pack_with_refused_files();
    let aim = stack.aim_assist();
    assert!(aim.presets.is_empty());
    assert_eq!(aim.presets.rejected().len(), 1);
}

#[test]
fn the_findings_of_rejected_files_are_those_of_the_documents() {
    let stack = pack_with_refused_files();
    assert_eq!(
        errors(stack.aim_assist().diagnostics()),
        [
            finding(
                "aim_assist/category_namespace",
                "minecraft:aim_assist_categories/categories/1/name",
                "Namespace required for category: default"
            ),
            finding(
                "aim_assist/preset_namespace",
                "minecraft:aim_assist_preset/identifier",
                "Namespace required for preset Id: nonamespace"
            )
        ]
    );
}

/// The link findings of one behaviour pack with `files`.
fn link(files: &[(&'static str, String)]) -> Diagnostics {
    let mut spec = bp(1);
    for (path, text) in files {
        spec = spec.file(path, leak(text.clone()).as_bytes());
    }
    let pack = spec.open();
    let world = WorldPacks::parse(
        Some(
            format!(
                r#"[{{"pack_id": "{}", "version": [1, 0, 0]}}]"#,
                pack.id().uuid
            )
            .as_bytes(),
        ),
        None,
    )
    .expect("a world list");
    let mut repository = PackRepository::new();
    repository.add_pack(pack, PackOrigin::User);
    repository.stacks(&world, LoadOptions::default()).link()
}

/// The names of the `UnresolvedReference` warnings of `d`, as each detail gives them.
fn unresolved(d: &Diagnostics) -> Vec<String> {
    d.iter()
        // A miss the rule tells (a warning) or the game's validator logs (a content-log
        // error).
        .filter(|f| {
            f.code.kind() == Kind::UnresolvedReference
                && matches!(f.severity, Severity::Warning | Severity::Error)
        })
        .map(|f| f.detail.as_ref().map_or_default(ToString::to_string))
        .collect()
}

#[cfg(feature = "block_server")]
#[test]
fn the_lookup_uses_the_normalised_item_and_entity_names() {
    // `minecraft:WOOL:3` is looked up as `minecraft:wool`, the entity without its event: both
    // are vanilla names, so the only miss is the block that does not exist.
    let d = link(&[(
        "aim_assist/presets/p.json",
        preset_json(
            "1.21.120",
            r#""identifier": "test:p", "item_settings": {"minecraft:WOOL:3": "minecraft:default"},
            "liquid_targeting_list": ["minecraft:Bucket:1"],
            "exclusion_settings": {"entities": ["minecraft:pig<minecraft:entity_born>"], "blocks": ["test:no_such_block"]}"#,
        ),
    )]);
    assert_eq!(unresolved(&d), [": block 'test:no_such_block'"], "{d:?}");
}

#[test]
fn an_unknown_category_reference_is_an_unresolved_reference_warning() {
    // A category no categories file defines. The game's linked-asset validator logs it only; we
    // tell it as a warning.
    let d = link(&[
        (
            "aim_assist/presets/p.json",
            preset_json(
                "1.21.120",
                r#""identifier": "test:p", "hand_settings": "test:known", "default_item_settings": "test:unknown""#,
            ),
        ),
        (
            "aim_assist/categories/c.json",
            categories_json("1.21.50", &category("test:known", "")),
        ),
    ]);
    assert_eq!(
        unresolved(&d),
        [": aim assist category 'test:unknown'"],
        "{d:?}"
    );
}

#[test]
fn a_camera_presets_aim_assist_preset_resolves_against_the_aim_assist_presets() {
    let d = link(&[(
        "cameras/presets/c.json",
        r#"{"format_version": "1.21.60", "minecraft:camera_preset": {"identifier": "test:c", "inherit_from": "minecraft:free", "aim_assist": {"preset": "test:no_such_preset"}}}"#.to_owned(),
    )]);
    // Neither folder checks it; the information is ours.
    let told: Vec<String> = d
        .iter()
        .filter(|f| f.code.kind() == Kind::UnresolvedReference && f.severity == Severity::Info)
        .map(|f| f.detail.as_ref().map_or_default(ToString::to_string))
        .collect();
    assert_eq!(told, [": aim assist preset 'test:no_such_preset'"], "{d:?}");
    assert!(unresolved(&d).is_empty(), "{d:?}");
}

/// A stack of one 1.21.50 preset whose `exclusion_list` has two entries.
fn upgraded_preset_stack() -> PackStack<Behavior> {
    stack(&[&[(
        "aim_assist/presets/p.json",
        preset_json(
            "1.21.50",
            r#""identifier": "test:p", "exclusion_list": ["minecraft:stone", "test:nothing"]"#,
        ),
    )]])
}

/// The step that copies a 1.21.50 `exclusion_list` into both lists of `exclusion_settings`
/// records no move, so an entry is placed where the document holds it (`Diagnostics::place_of`),
/// and the link pass names the old list itself (`told_as_the_file_has_it`).
#[test]
fn an_upgraded_preset_places_each_entry_where_the_document_holds_it() {
    use bedrock_addon::json::JsonPath;
    let stack = upgraded_preset_stack();
    let document = stack
        .aim_assist()
        .presets
        .get(&preset_id("test:p"))
        .expect("the preset loads");
    for list in ["blocks", "entities"] {
        let mut at = JsonPath::of_keys(["minecraft:aim_assist_preset", "exclusion_settings", list]);
        at.push_index(1);
        assert_eq!(document.diagnostics().place_of(&at), at, "{list}");
    }
}

#[test]
fn the_findings_of_an_upgraded_preset_stay_in_its_file() {
    let stack = upgraded_preset_stack();
    let document = stack
        .aim_assist()
        .presets
        .get(&preset_id("test:p"))
        .expect("the preset loads");
    for finding in document.diagnostics() {
        assert_eq!(
            finding.location.path.as_ref(),
            Some(&document.origin().path),
            "{finding:?}"
        );
    }
}
