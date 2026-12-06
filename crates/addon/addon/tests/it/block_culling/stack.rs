//! `rp.block_culling()` and the walk of `block_culling/`.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::document::Registry;
use bedrock_addon::families::block_culling::CullingRules;
use bedrock_addon::id::CullingRulesId;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{
    PackOrigin, PackRepository, PackSelection, PackStack, Resource, StackSet, WorldPacks,
};

use super::common::document;
use super::pack_common::{Spec, rp};

fn id(text: &str) -> CullingRulesId {
    CullingRulesId::new(text).unwrap()
}

/// Text that lives as long as the test binary (a `Spec` holds `'static` bytes).
fn leak(text: String) -> &'static [u8] {
    Box::leak(text.into_boxed_str()).as_bytes()
}

/// A 1.21.80 document named `identifier` whose one rule hides the bone `bone` against `up`.
fn rules(identifier: &str, bone: &str) -> &'static [u8] {
    let rule = format!(r#"{{"geometry_part": {{"bone": "{bone}"}}, "direction": "up"}}"#);
    leak(document("1.21.80", identifier, &[&rule]))
}

/// The resource stack of `packs`, top first, none of them the base game's.
fn stack(packs: &[Spec]) -> PackStack<Resource> {
    PackStack::<Resource>::of(packs.iter().map(Spec::open), LoadOptions::default()).unwrap()
}

/// The stacks of a world that lists the resource packs `packs`, top first, each registered
/// with its origin.
fn world(packs: &[(Spec, PackOrigin)]) -> StackSet {
    let mut repository = PackRepository::new();
    let mut resource = Vec::new();
    for (spec, origin) in packs {
        repository.add_pack(spec.open(), *origin);
        let id = spec.id();
        resource.push(PackSelection {
            pack_id: id.uuid,
            version: id.version,
            subpack: None,
        });
    }
    let world = WorldPacks {
        behavior: Vec::new(),
        resource,
    };
    repository.stacks(&world, LoadOptions::default())
}

/// The bone of the one rule of `identifier`'s effective document.
fn bone(registry: &Registry<CullingRules>, identifier: &str) -> String {
    registry.get(&id(identifier)).unwrap().rules[0]
        .geometry_part
        .bone
        .clone()
}

/// `(code name, severity, pack name, file)` of every finding of the registry.
fn findings(registry: &Registry<CullingRules>) -> Vec<(&'static str, Severity, String, String)> {
    registry
        .diagnostics()
        .map(|f| {
            (
                f.code.id(),
                f.severity,
                f.location
                    .pack
                    .as_ref()
                    .map_or_default(|pack| pack.name().to_owned()),
                f.location
                    .path
                    .as_ref()
                    .map_or_default(|path| path.as_str().to_owned()),
            )
        })
        .collect()
}

#[test]
fn the_higher_pack_s_document_wins() {
    let stack = stack(&[
        rp(1).file("block_culling/a.json", rules("demo:hedge", "top")),
        rp(2).file("block_culling/a.json", rules("demo:hedge", "bottom")),
    ]);
    let registry = stack.block_culling();
    assert_eq!(registry.len(), 1);
    assert_eq!(bone(registry, "demo:hedge"), "top");
    assert_eq!(
        registry
            .get(&id("demo:hedge"))
            .unwrap()
            .origin()
            .pack
            .name(),
        "rp 1"
    );
    assert!(registry.rejected().is_empty());
    assert_eq!(
        findings(registry),
        [],
        "vanilla overwrites without a message"
    );
}

#[test]
fn a_failed_override_keeps_the_lower_document() {
    // The game writes its map only on success, so the lower pack's document stays
    // registered.
    let broken = leak(document(
        "1.21.80",
        "demo:hedge",
        &[r#"{"direction": "up"}"#],
    ));
    let stack = stack(&[
        rp(1).file("block_culling/a.json", broken),
        rp(2).file("block_culling/a.json", rules("demo:hedge", "bottom")),
    ]);
    let registry = stack.block_culling();
    assert_eq!(bone(registry, "demo:hedge"), "bottom");
    assert_eq!(registry.rejected().len(), 1);
    assert_eq!(registry.rejected()[0].origin.pack.name(), "rp 1");
    let errors: Vec<&str> = registry
        .diagnostics()
        .filter(|f| f.severity == Severity::Error)
        .map(|f| f.code.id())
        .collect();
    assert_eq!(
        errors,
        [
            "core/missing_required_field_worded",
            "block_culling/failed_to_parse"
        ]
    );
}

#[test]
fn a_sub_folder_is_read_in_a_user_pack_and_not_in_a_base_game_pack() {
    // The game's directory walk takes `false` as "top level only" (read from the dialogue
    // loader's same call, not seen for this family): a pack outside the app package is walked
    // with its sub-folders, a pack inside it flat. So `block_culling/sub/x.json` is loaded
    // from a user pack and skipped in a base-game pack.
    let user = stack(&[rp(1).file("block_culling/sub/deeper/x.json", rules("demo:hedge", "x"))]);
    assert_eq!(user.block_culling().len(), 1);
    assert_eq!(
        user.block_culling()
            .get(&id("demo:hedge"))
            .unwrap()
            .origin()
            .path
            .as_str(),
        "block_culling/sub/deeper/x.json"
    );
    let set = world(&[(
        rp(1)
            .file("block_culling/sub/x.json", rules("minecraft:nested", "x"))
            .file("block_culling/flat.json", rules("minecraft:flat", "y")),
        PackOrigin::Package,
    )]);
    let registry = set.resource.block_culling();
    assert_eq!(registry.len(), 1, "{:#?}", findings(registry));
    assert!(registry.get(&id("minecraft:flat")).is_some());
    assert!(
        registry.rejected().is_empty(),
        "the nested file is not read at all"
    );
}

#[test]
fn the_default_path_of_a_minecraft_document_is_read_back_by_a_base_game_pack() {
    use bedrock_addon::document::{Content, Placed};
    // Only a base-game pack may use the namespace, and its walk is flat.
    let written = CullingRules::new(id("minecraft:culling.leaves"), Vec::new());
    let path: &'static str = Box::leak(written.default_path().as_str().to_owned().into_boxed_str());
    assert_eq!(path, "block_culling/culling.leaves.json");
    let set = world(&[(
        rp(1).file(path, leak(written.to_json().unwrap())),
        PackOrigin::Package,
    )]);
    let registry = set.resource.block_culling();
    assert!(
        registry.get(&id("minecraft:culling.leaves")).is_some(),
        "{:#?}",
        findings(registry)
    );
}

/// `minecraft:a/b` and `minecraft:a_b`, which share the default path `block_culling/a_b.json`.
fn sharing_a_default_path() -> [CullingRules; 2] {
    [
        CullingRules::new(id("minecraft:a/b"), Vec::new()),
        CullingRules::new(id("minecraft:a_b"), Vec::new()),
    ]
}

#[test]
fn either_document_of_a_shared_default_path_is_read_back_as_itself() {
    use bedrock_addon::document::Content;
    for written in &sharing_a_default_path() {
        let set = world(&[(
            rp(1).file("block_culling/a_b.json", leak(written.to_json().unwrap())),
            PackOrigin::Package,
        )]);
        let registry = set.resource.block_culling();
        assert_eq!(registry.len(), 1, "{:#?}", findings(registry));
        assert!(registry.get(&written.description.identifier).is_some());
    }
}

#[test]
fn one_pack_holds_both_documents_of_a_shared_default_path_under_two_names() {
    use bedrock_addon::document::Content;
    // The default path is a default, and the document's text does not depend on it.
    let [slash, underscore] = sharing_a_default_path();
    let set = world(&[(
        rp(1)
            .file("block_culling/a_b.json", leak(slash.to_json().unwrap()))
            .file(
                "block_culling/a_b_2.json",
                leak(underscore.to_json().unwrap()),
            ),
        PackOrigin::Package,
    )]);
    let registry = set.resource.block_culling();
    assert_eq!(registry.len(), 2, "{:#?}", findings(registry));
    assert!(registry.get(&id("minecraft:a/b")).is_some());
    assert!(registry.get(&id("minecraft:a_b")).is_some());
    assert!(findings(registry).is_empty());
}

#[test]
fn the_default_path_of_a_document_is_read_back_by_a_user_pack() {
    use bedrock_addon::document::{Content, Placed};
    let written = CullingRules::new(id("demo:hedge"), Vec::new());
    let path: &'static str = Box::leak(written.default_path().as_str().to_owned().into_boxed_str());
    assert_eq!(path, "block_culling/demo/hedge.json");
    let stack = stack(&[rp(1).file(path, leak(written.to_json().unwrap()))]);
    assert!(stack.block_culling().get(&id("demo:hedge")).is_some());
}

#[test]
fn the_minecraft_namespace_follows_the_pack_s_origin() {
    let set = world(&[
        (
            rp(1).file("block_culling/a.json", rules("minecraft:culling.x", "user")),
            PackOrigin::User,
        ),
        (
            rp(2).file(
                "block_culling/a.json",
                rules("minecraft:culling.x", "vanilla"),
            ),
            PackOrigin::Package,
        ),
    ]);
    let registry = set.resource.block_culling();
    assert_eq!(bone(registry, "minecraft:culling.x"), "vanilla");
    assert_eq!(registry.rejected().len(), 1);
    assert_eq!(registry.rejected()[0].origin.pack.name(), "rp 1");
}
