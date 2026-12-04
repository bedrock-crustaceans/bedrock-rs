//! The dialogue registry of a behaviour stack: the lowest-priority pack's scene of a tag
//! winning, the command version of each pack, and which files the walk visits
//! (`dialogue/**/*.json`, extension exactly `json`; packs shipped inside the app are walked
//! flat).

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::document::Document;
use bedrock_addon::families::dialogue::codes as dialogue_codes;
use bedrock_addon::families::dialogue::{DialogueScene, DialogueText, NpcAction};
use bedrock_addon::id::DialogueSceneTag;
use bedrock_addon::pack::PackOrigin;
use bedrock_addon::storage::PackPath;

use crate::dialogue::common::*;

/// A plain text.
fn plain(text: &str) -> DialogueText {
    DialogueText::Plain(text.to_owned())
}

/// A file of version 1.14.0 with these scenes.
fn file(scenes: &str) -> String {
    format!(r#"{{"format_version": "1.14.0", "minecraft:npc_dialogue": {{"scenes": [{scenes}]}}}}"#)
}

/// A user pack `uuid` with these dialogue files.
fn dialogue_pack(uuid: u128, files: &[(&str, String)]) -> bedrock_addon::pack::Pack {
    pack(
        uuid,
        files
            .iter()
            .map(|(path, text)| ((*path).to_owned(), text.clone().into_bytes()))
            .collect(),
    )
}

/// A one-scene file.
fn one(tag: &str) -> Vec<u8> {
    format!(
        r#"{{"format_version": "1.14.0", "minecraft:npc_dialogue": {{"scenes": [{{"scene_tag": "{tag}", "text": "x"}}]}}}}"#
    )
    .into_bytes()
}

/// The tags a pack of `origin` with `files` loads, sorted.
fn tags(origin: PackOrigin, files: &[(&str, &str)]) -> Vec<String> {
    let files = files
        .iter()
        .map(|(path, tag)| ((*path).to_owned(), one(tag)))
        .collect();
    let stack = stack(vec![pack_of(10, files, origin)]);
    let registry = stack.dialogue();
    assert_eq!(registry.diagnostics().count(), 0);
    let mut tags: Vec<String> = registry
        .iter()
        .map(|(tag, _)| tag.as_str().to_owned())
        .collect();
    tags.sort();
    tags
}

const TAG_A: &str = r#"{"scene_tag": "a", "text": "x"}"#;

#[test]
fn a_scene_tag_in_two_packs_keeps_the_lower_priority_pack_s_scene() {
    let stack = load_fixture("duplicate_across_packs");
    let registry = stack.dialogue();
    let shared = scene(registry, "shared");
    assert_eq!(shared.text, plain("From the bottom pack."));
    assert_eq!(shared.origin().pack.index(), Some(1));
    // The other scene of the top pack's file still loads.
    assert_eq!(scene(registry, "top_only").origin().pack.index(), Some(0));
    // "already exists" is about the top pack's scene.
    let error = registry
        .diagnostics()
        .find(|d| d.severity == Severity::Error)
        .expect("the error");
    assert!(error.code.is(&dialogue_codes::DUPLICATE));
    assert_eq!(
        error
            .location
            .pack
            .as_ref()
            .and_then(bedrock_addon::pack::PackRef::index),
        Some(0)
    );
    // The dropped scene is the shadowed layer.
    let layers: Vec<_> = registry
        .layers(&DialogueSceneTag::parse("shared"))
        .map(|d| d.text.clone())
        .collect();
    assert_eq!(
        layers,
        [plain("From the bottom pack."), plain("From the top pack.")]
    );
}

/// The game prints only its "already exists" error; we add a `ShadowedDefinition` info at the
/// higher-priority pack's file.
#[test]
fn the_higher_pack_s_scene_of_a_shared_tag_is_a_shadowed_definition_info() {
    let stack = load_fixture("duplicate_across_packs");
    let shadowed: Vec<_> = stack
        .dialogue()
        .diagnostics()
        .filter(|d| d.code.id() == "core/shadowed_definition")
        .collect();
    assert_eq!(shadowed.len(), 1);
    assert_eq!(shadowed[0].severity, Severity::Info);
    assert_eq!(
        shadowed[0]
            .location
            .pack
            .as_ref()
            .and_then(bedrock_addon::pack::PackRef::index),
        Some(0)
    );
    assert_eq!(
        shadowed[0]
            .location
            .path
            .as_ref()
            .map(bedrock_addon::storage::PackPath::as_str),
        Some("dialogue/shared.json")
    );
}

#[test]
fn three_packs_with_one_tag_keep_the_bottom_one_and_report_the_two_above() {
    let packs = (0..3)
        .map(|i| dialogue_pack(10 * (i + 1), &[("dialogue/a.json", file(TAG_A))]))
        .collect();
    let stack = stack(packs);
    let registry = stack.dialogue();
    assert_eq!(scene(registry, "a").origin().pack.index(), Some(2));
    let mut found: Vec<_> = registry
        .diagnostics()
        .map(|d| {
            (
                d.code.id(),
                d.location
                    .pack
                    .as_ref()
                    .and_then(bedrock_addon::pack::PackRef::index),
            )
        })
        .collect();
    found.sort();
    assert_eq!(
        found,
        [
            ("core/shadowed_definition", Some(0)),
            ("core/shadowed_definition", Some(1)),
            ("dialogue/duplicate", Some(0)),
            ("dialogue/duplicate", Some(1)),
        ]
    );
    // Without `keep_shadowed` only the effective scene is listed.
    assert_eq!(registry.layers(&DialogueSceneTag::parse("a")).count(), 1);
}

#[test]
fn the_same_tag_in_two_files_of_one_pack_keeps_the_first_file_s() {
    let stack = stack(vec![dialogue_pack(
        10,
        &[
            (
                "dialogue/z.json",
                file(r#"{"scene_tag": "a", "text": "from z"}"#),
            ),
            (
                "dialogue/b.json",
                file(r#"{"scene_tag": "a", "text": "from b"}"#),
            ),
        ],
    )]);
    let registry = stack.dialogue();
    assert_eq!(
        scene(registry, "a").text,
        DialogueText::Plain("from b".to_owned())
    );
    let found: Vec<_> = registry
        .diagnostics()
        .map(|d| (d.code.to_string(), d.severity))
        .collect();
    assert_eq!(
        found,
        [(
            "JSON: z.json has an error: \n A scene with a scene name of 'a' already exists. Skipping scene..."
                .to_owned(),
            Severity::Error
        )]
    );
    let located: Vec<_> = registry
        .diagnostics()
        .map(|d| {
            (
                d.code.id(),
                d.location.path.as_ref().map(PackPath::as_str),
                d.location.json_path.to_string(),
            )
        })
        .collect();
    assert_eq!(
        located,
        [(
            "dialogue/duplicate",
            Some("dialogue/z.json"),
            "minecraft:npc_dialogue/scenes/0".to_owned()
        )]
    );
    assert_eq!(registry.rejected().len(), 1);
}

#[test]
fn each_command_carries_its_pack_s_command_version() {
    let stack = load_fixture("command_version_from_pack");
    let registry = stack.dialogue();
    let versions = |document: &Document<DialogueScene>| -> Vec<u8> {
        document
            .actions()
            .iter()
            .flat_map(|action| match action {
                NpcAction::Command { commands, .. } => commands.clone(),
                _ => Vec::new(),
            })
            .map(|command| command.version)
            .collect()
    };
    let layers: Vec<_> = registry
        .layers(&DialogueSceneTag::parse("versioned"))
        .collect();
    assert_eq!(layers.len(), 2);
    // The bottom pack (1.21.0 → 39) is effective; the top pack (1.19.0 → 20) is shadowed.
    assert_eq!(versions(layers[0]), [39, 39, 39]);
    assert_eq!(versions(layers[1]), [20, 20, 20]);
}

#[test]
fn a_file_in_a_sub_folder_loads_and_its_texts_name_the_stem_only() {
    let stack = load_fixture("sub_folder");
    let nested = scene(stack.dialogue(), "nested");
    assert_eq!(nested.origin().path.as_str(), "dialogue/sub/x.json");
    assert_eq!(nested.origin().key.as_deref(), Some("nested"));
}

#[test]
fn only_files_below_dialogue_with_the_extension_json_are_visited() {
    let files = [
        ("dialogue/a.json", "a"),
        ("dialogue/deep/er/b.json", "b"),
        ("dialogue/c.d.json", "c"),
        ("dialogue/upper.JSON", "upper"),
        ("dialogue/mixed.Json", "mixed"),
        ("dialogue/backup.json.bak", "backup"),
        ("dialogue/json", "bare"),
        ("dialogue/jsonish.xjson", "jsonish"),
        ("dialogue.json", "root"),
        ("dialogues/e.json", "plural"),
        ("other/dialogue/f.json", "elsewhere"),
    ];
    assert_eq!(tags(PackOrigin::User, &files), ["a", "b", "c"]);
}

#[test]
fn sub_folders_are_walked_in_every_pack_outside_the_app_package() {
    let files = [
        ("dialogue/flat.json", "flat"),
        ("dialogue/sub/nested.json", "nested"),
    ];
    for origin in [PackOrigin::User, PackOrigin::Dev, PackOrigin::World] {
        assert_eq!(tags(origin, &files), ["flat", "nested"], "{origin:?}");
    }
}

#[test]
fn a_pack_shipped_inside_the_app_is_walked_flat() {
    let files = [
        ("dialogue/flat.json", "flat"),
        ("dialogue/sub/nested.json", "nested"),
        ("dialogue/sub/deep/er.json", "deeper"),
    ];
    assert_eq!(tags(PackOrigin::Package, &files), ["flat"]);
}
