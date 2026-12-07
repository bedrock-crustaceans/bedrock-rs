//! The fixtures the unknown-member tests read: every JSON file below the `tests/fixtures` of
//! every add-on crate (this one's, the family crates', the shared and the infrastructure
//! crates'), the document types read from them (by the pack path a type claims), and the texts
//! with an unknown member put into their objects.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use bedrock_addon_json::Object;
use std::path::{Path, PathBuf};

use ba::json::Value;
use bedrock_addon as ba;

/// FNV-1a, 64 bits: a pin of a text.
pub fn hash(text: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        h ^= u64::from(byte);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// `path` is a `.json` file below `dir`.
pub fn below(path: &str, dir: &str, extension: &str) -> bool {
    path.starts_with(&format!("{dir}/")) && path.ends_with(extension)
}

/// Every `.json` fixture of the add-on crates, each with its name: its path below this crate's
/// `tests/fixtures`, or below another crate's prefixed with that crate's folder under
/// `crates/addon` (`storage/…`, `families/fog/…`), sorted by name.
pub fn every_fixture() -> Vec<(String, PathBuf)> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let own = manifest.join("tests/fixtures");
    let mut all = Vec::new();
    files(&own, &own, &mut all);
    let addon = manifest.join("..");
    let mut crates: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(&addon).expect("the add-on crates") {
        let name = entry.expect("a crate folder").file_name();
        let name = name.to_string_lossy().into_owned();
        if name == "addon" {
            continue;
        }
        if name == "families" || name == "shared" {
            for inner in std::fs::read_dir(addon.join(&name)).expect("a crate group") {
                let inner = inner.expect("a crate folder").file_name();
                crates.push(format!("{name}/{}", inner.to_string_lossy()));
            }
        } else {
            crates.push(name);
        }
    }
    for krate in crates {
        let fixtures = addon.join(&krate).join("tests/fixtures");
        let mut found = Vec::new();
        files(&fixtures, &fixtures, &mut found);
        all.extend(
            found
                .into_iter()
                .map(|(relative, path)| (format!("{krate}/{relative}"), path)),
        );
    }
    all.sort();
    all
}

/// The pack folder of the documents of a family, for the family crates whose fixtures hold
/// such documents directly in `tests/fixtures/` (a family crate's fixtures name no pack folder
/// of their own: `families/trade/flat_tiers.json` is a trade table).
const PACK_FOLDERS: &[(&str, &str)] = &[
    ("behavior_tree", "behavior_trees"),
    ("biome_client", "biomes"),
    ("biome_server", "biomes"),
    ("block_server", "blocks"),
    ("dialogue", "dialogue"),
    ("dimension", "dimensions"),
    ("entity_server", "entities"),
    ("feature", "features"),
    ("feature_rules", "feature_rules"),
    ("fog", "fogs"),
    ("item", "items"),
    ("loot", "loot_tables"),
    ("recipe", "recipes"),
    ("spawn_rules", "spawn_rules"),
    ("texture_ui_info", "textures/ui"),
    ("trade", "trading"),
];

/// The pack path a document type reads a fixture at: the first tail of the fixture's name it
/// claims, else, for a file directly in a family crate's fixtures, the file in the family's
/// pack folder when the type claims that.
pub fn pack_path(relative: &str, claims: fn(&str) -> bool) -> Option<String> {
    let segments: Vec<&str> = relative.split('/').collect();
    let tail = (0..segments.len())
        .map(|from| segments[from..].join("/"))
        .find(|tail| claims(tail));
    if tail.is_some() {
        return tail;
    }
    let ["families", family, file] = segments[..] else {
        return None;
    };
    let (_, folder) = PACK_FOLDERS.iter().find(|(name, _)| *name == family)?;
    Some(format!("{folder}/{file}")).filter(|path| claims(path))
}

/// Every `.json` file below `dir`, sorted, with its path relative to `root`.
pub fn files(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            files(root, &path, out);
        } else if path.extension().is_some_and(|ext| ext == "json") {
            let relative = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            out.push((relative, path));
        }
    }
}

/// `value` with `"zz_unknown": {"zz_inner": 1}` put into each object at a depth `at` takes
/// (the root object is at 0).
pub fn inject(value: &Value, depth: usize, at: &dyn Fn(usize) -> bool) -> Value {
    if let Some(array) = value.as_array() {
        let items: Vec<bedrock_addon_json::Value> =
            array.iter().map(|v| inject(v, depth + 1, at)).collect();
        return items.into();
    }
    let Some(object) = value.as_object() else {
        return value.clone();
    };
    let mut out = Object::new();
    for (key, member) in object {
        out.insert(key.as_str(), inject(member, depth + 1, at));
    }
    if at(depth) {
        let mut inner = Object::new();
        inner.insert("zz_inner", Value::from(1i64));
        out.insert("zz_unknown", Value::from(inner));
    }
    out.into()
}

/// The texts a file is read as: as written, then with unknown members put in.
pub fn variants(bytes: &[u8]) -> Vec<(&'static str, Vec<u8>)> {
    let mut out = vec![("as written", bytes.to_vec())];
    let Ok(text) = std::str::from_utf8(bytes) else {
        return out;
    };
    let Ok(value) = ba::json::from_str_jsonc(text) else {
        return out;
    };
    let depths: [(&'static str, &dyn Fn(usize) -> bool); 5] = [
        ("every object", &|_| true),
        ("depth 0..=1", &|d| d <= 1),
        ("depth 2", &|d| d == 2),
        ("depth 3", &|d| d == 3),
        ("depth 4..", &|d| d >= 4),
    ];
    for (name, at) in depths {
        if let Ok(text) = ba::json::to_text(&inject(&value, 0, at)) {
            out.push((name, text.into_bytes()));
        }
    }
    out
}

/// Every document type of the list, each as `$m!(name, type, claims[, chain])`.
macro_rules! each_kind {
    ($m:ident) => {{
        use ba::families as f;
        use fixtures::below;
        vec![
            $m!(
                "block_server",
                f::block_server::Block,
                |k| below(k, "blocks", ".json"),
                chain
            ),
            $m!("item", f::item::Item, |k| below(k, "items", ".json"), chain),
            $m!(
                "entity_server",
                f::entity_server::Entity,
                |k| below(k, "entities", ".json"),
                chain
            ),
            $m!(
                "biome_server",
                f::biome_server::Biome,
                |k| below(k, "biomes", ".json"),
                chain
            ),
            $m!(
                "biome_client",
                f::biome_client::BiomeClient,
                |k| below(k, "biomes", ".json"),
                chain
            ),
            $m!("spawn_rules", f::spawn_rules::SpawnRules, |k| below(
                k,
                "spawn_rules",
                ".json"
            )),
            $m!(
                "feature",
                f::feature::Feature,
                |k| below(k, "features", ".json"),
                chain
            ),
            $m!("feature_rules", f::feature_rules::FeatureRule, |k| below(
                k,
                "feature_rules",
                ".json"
            )),
            $m!(
                "dimension",
                f::dimension::Dimension,
                |k| below(k, "dimensions", ".json"),
                chain
            ),
            $m!(
                "trade",
                f::trade::TradeTable,
                |k| below(k, "trading", ".json"),
                chain
            ),
            $m!("jigsaw_structure", f::jigsaw::JigsawStructure, |k| below(
                k,
                "worldgen/structures",
                ".json"
            )),
            $m!("template_pool", f::jigsaw::TemplatePool, |k| below(
                k,
                "worldgen/template_pools",
                ".json"
            )),
            $m!("structure_set", f::jigsaw::StructureSet, |k| below(
                k,
                "worldgen/structure_sets",
                ".json"
            )),
            $m!("processor_list", f::jigsaw::ProcessorList, |k| below(
                k,
                "worldgen/processors",
                ".json"
            )),
            $m!(
                "sound_definitions_server",
                f::sound_definitions_server::SoundMetadataFile,
                |k| k == "sounds/sound_definitions.json"
            ),
            $m!("shifts", f::shifts::ShiftsFile, |k| k == "shifts.json"),
            $m!("recipe", f::recipe::Recipe, |k| below(
                k, "recipes", ".json"
            )),
            $m!("dialogue", f::dialogue::DialogueFile, |k| below(
                k, "dialogue", ".json"
            )),
            $m!("loot", f::loot::LootTable, |k| below(
                k,
                "loot_tables",
                ".json"
            )),
            $m!("behavior_tree", f::behavior_tree::BehaviorTree, |k| below(
                k,
                "behavior_trees",
                ".json"
            )),
            $m!("texture_ui_info", f::texture_ui_info::TextureUiInfo, |k| {
                below(k, "textures/ui", ".json")
            }),
            $m!(
                "fog",
                f::fog::FogSettings,
                |k| below(k, "fogs", ".json"),
                chain
            ),
            $m!("lighting", f::deferred_settings::LightingSettings, |k| k
                == "lighting/global.json"),
            $m!(
                "atmosphere",
                f::deferred_settings::AtmosphereSettings,
                |k| below(k, "atmospherics", ".json")
            ),
            $m!("water", f::deferred_settings::WaterSettings, |k| below(
                k, "water", ".json"
            )),
            $m!(
                "color_grading",
                f::deferred_settings::ColorGradingSettings,
                |k| below(k, "color_grading", ".json")
            ),
        ]
    }};
}
pub(crate) use each_kind;
