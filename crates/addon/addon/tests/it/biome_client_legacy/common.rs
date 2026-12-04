//! What the `biomes_client.json` tests share: the pack context, a client biome document's text,
//! one resource pack of in-memory files, the stacks of a world, and what a stack merged.

#![allow(dead_code, reason = "each test file uses part of the helpers")]
use std::path::PathBuf;

use bedrock_addon::diagnostic::{Code, Diagnostic};
use bedrock_addon::document::{Merged, RawLayer};
use bedrock_addon::families::biome_client_legacy::{BiomeClientLegacy, BiomesClientLegacy};
use bedrock_addon::id::BiomeId;
use bedrock_addon::load::{LoadContext, LoadOptions};
use bedrock_addon::pack::{OpenOptions, Pack, PackOrigin, PackStack, PackType, Resource};
use bedrock_addon::storage::PackPath;
use bedrock_addon::version::{BaseGameVersion, MinEngineVersion};
use bedrock_addon_json::Value;
use uuid::Uuid;

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use bedrock_addon_test_support::json;

/// The file every single-file test loads from.
pub const PATH: &str = "biomes/demo.client_biome.json";

/// A resource-pack context of a pack other than a base-game pack: the engine version, no
/// toggles, no world version (every world-gated entry applies).
pub fn context() -> LoadContext {
    LoadContext::for_pack(
        &LoadOptions::default(),
        Uuid::from_u128(7),
        PackType::Resource,
        Some(MinEngineVersion::new(1, 26, 30)),
        false,
    )
}

/// The path every single-file test loads from.
pub fn path() -> PackPath {
    PackPath::from_static(PATH)
}

/// The fixture `<rest>` of the legacy family's `tests/fixtures`.
pub fn fixture_dir(rest: &str) -> PathBuf {
    bedrock_addon_test_support::fixture::of("families/biome_client_legacy").join(rest)
}

/// A fixture file's text.
pub fn fixture(rest: &str) -> String {
    let path = fixture_dir(rest);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A format-2 resource-pack manifest.
pub fn manifest(uuid: u128, name: &str) -> String {
    format!(
        r#"{{"format_version": 2, "header": {{"name": "{name}", "uuid": "{}", "version": [1, 0, 0], "min_engine_version": [1, 26, 30]}}, "modules": [{{"type": "resources", "uuid": "{}", "version": [1, 0, 0]}}]}}"#,
        Uuid::from_u128(uuid),
        Uuid::from_u128(uuid + 1000),
    )
}

/// A resource pack of `origin` named `name` with `files`.
pub fn pack(uuid: u128, name: &str, origin: PackOrigin, files: Vec<(&str, String)>) -> Pack {
    let mut all = vec![(
        "manifest.json".to_owned(),
        manifest(uuid, name).into_bytes(),
    )];
    all.extend(
        files
            .into_iter()
            .map(|(path, text)| (path.to_owned(), text.into_bytes())),
    );
    let files = all
        .into_iter()
        .map(|(path, bytes)| (PackPath::new(&path).expect("a pack path"), bytes));
    let options = OpenOptions {
        origin,
        ..OpenOptions::default()
    };
    Pack::from_files(files, &options).expect("the pack opens")
}

/// The stacks of a world that lists `packs` as its resource packs, top first, in a world with
/// `options`: what the linking pass runs over.
pub fn world_stacks(
    packs: Vec<Pack>,
    options: bedrock_addon::load::LoadOptions,
) -> bedrock_addon::pack::StackSet {
    use bedrock_addon::pack::{PackRepository, PackSelection, WorldPacks};
    let mut repository = PackRepository::new();
    let mut resource = Vec::new();
    for pack in packs {
        resource.push(PackSelection {
            pack_id: pack.id().uuid,
            version: pack.id().version.clone(),
            subpack: None,
        });
        repository.add_pack(pack, PackOrigin::User);
    }
    let world = WorldPacks {
        behavior: Vec::new(),
        resource,
    };
    repository.stacks(&world, options)
}

/// A document of `version` with `payload` as `minecraft:client_biome`.
pub fn document(version: &str, payload: &str) -> String {
    format!(r#"{{"format_version": "{version}", "minecraft:client_biome": {payload}}}"#)
}

/// A document of `version` named `identifier` with `components` (a JSON object's members).
pub fn biome(version: &str, identifier: &str, components: &str) -> String {
    document(
        version,
        &format!(
            r#"{{"description": {{"identifier": "{identifier}"}}, "components": {{{components}}}}}"#
        ),
    )
}

/// The file the tests merge.
pub const FILE: &str = "biomes_client.json";

/// The biome most tests merge an entry of.
pub const PLAINS: &str = "minecraft:plains";

/// A user pack named `name` with `text` as its `biomes_client.json`.
pub fn user(uuid: u128, name: &str, text: &str) -> Pack {
    pack(uuid, name, PackOrigin::User, vec![(FILE, text.to_owned())])
}

/// The stack of `packs` (top first) in a world of `world`.
pub fn stack_in(packs: Vec<Pack>, world: BaseGameVersion) -> PackStack<Resource> {
    let options = LoadOptions {
        base_game_version: world,
        ..LoadOptions::default()
    };
    PackStack::<Resource>::of(packs, options).expect("a stack")
}

/// The stack of `packs` (top first), without a world version.
pub fn stack(packs: Vec<Pack>) -> PackStack<Resource> {
    stack_in(packs, BaseGameVersion::EMPTY)
}

/// The merged settings of files given lowest first, each in its own user pack `pack<index>`.
pub fn merged(files: &[&str]) -> PackStack<Resource> {
    let packs: Vec<Pack> = files
        .iter()
        .enumerate()
        .map(|(index, text)| user(index as u128 + 1, &format!("pack{index}"), text))
        .rev()
        .collect();
    stack(packs)
}

/// The merged legacy file of `stack`.
pub fn legacy(stack: &PackStack<Resource>) -> &Merged<BiomesClientLegacy, RawLayer> {
    stack.biomes_client_legacy()
}

/// The merged entry of the plains.
pub fn plains(stack: &PackStack<Resource>) -> &BiomeClientLegacy {
    legacy(stack)
        .biomes
        .get(&BiomeId::from_static(PLAINS))
        .expect("a plains entry")
}

/// The merged JSON of the entry `key`.
pub fn raw(stack: &PackStack<Resource>, key: &str) -> Value {
    legacy(stack)
        .merged
        .as_object()
        .and_then(|root| root.get("biomes"))
        .and_then(Value::as_object)
        .and_then(|biomes| biomes.get(key))
        .cloned()
        .unwrap_or_else(|| panic!("no entry {key}"))
}

/// The findings of the merge whose code `code` accepts.
pub fn found(stack: &PackStack<Resource>, code: impl Fn(&Code) -> bool) -> Vec<Diagnostic> {
    legacy(stack)
        .diagnostics()
        .filter(|d| code(&d.code))
        .cloned()
        .collect()
}

/// The fog names an entry merges.
pub fn ids(entry: &BiomeClientLegacy) -> Vec<&str> {
    entry
        .fog_ids_to_merge
        .iter()
        .map(bedrock_addon::id::Id::as_str)
        .collect()
}

/// `#RRGGBB` as RGBA from 0 to 1.
pub fn rgba(r: u8, g: u8, b: u8) -> [f32; 4] {
    [
        f32::from(r) / 255.0,
        f32::from(g) / 255.0,
        f32::from(b) / 255.0,
        1.0,
    ]
}

/// The water surface of `biome` after a client biome (if any) and the legacy file.
#[cfg(feature = "biome_client")]
pub fn effective(
    client: Option<&bedrock_addon::families::biome_client::BiomeClient>,
    legacy: &BiomesClientLegacy,
    biome: &BiomeId,
) -> bedrock_addon::families::biome_client_legacy::WaterSurface {
    let (color, opacity) = client.map_or(
        (None, None),
        bedrock_addon::families::biome_client::BiomeClient::water_surface,
    );
    legacy.effective_water_surface(color, opacity, biome)
}
