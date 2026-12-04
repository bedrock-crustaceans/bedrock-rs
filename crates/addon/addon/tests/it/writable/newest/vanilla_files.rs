//! The sample of the game's files a document type's probe takes when `BEDROCK_ADDON_CORPUS`
//! is set.

use std::path::{Path, PathBuf};

use bedrock_addon_test_support::corpus;

use crate::writable::places::parse;

/// The corpus files a family takes at most.
const FILES: usize = 40;

/// Where a family's vanilla files are, below the corpus root: a directory (every `.json` and
/// `.material` file below it) or a file, each with the pack root its paths are relative to.
#[expect(
    clippy::too_many_lines,
    reason = "one match over the table of the vanilla files of each family: no seam to split at"
)]
fn sources(family: &str) -> &'static [(&'static str, &'static str)] {
    const BP: &str = "bedrock-samples/behavior_pack";
    const RP: &str = "bedrock-samples/resource_pack";
    const GDK_BP: &str = "gdk-retail/behavior_packs/vanilla";
    const GDK_RP: &str = "gdk-retail/resource_packs/vanilla";
    const DEFINITIONS: &str = "gdk-retail/definitions";
    const DDUI_RP: &str = "gdk-retail/resource_packs/vanilla_1.21.130";
    const PERSONA: &str = "gdk-retail/resource_packs/persona";
    match family {
        "block" => &[(BP, "blocks")],
        "voxel_shape" => &[(BP, "shapes")],
        "item" => &[(BP, "items")],
        "crafting_catalog" => &[(GDK_BP, "item_catalog")],
        "entity" => &[(BP, "entities")],
        "spawn_rules" => &[(BP, "spawn_rules")],
        "spawn_group" => &[(DEFINITIONS, "spawn_groups")],
        "biome" => &[(BP, "biomes")],
        "feature" => &[(DEFINITIONS, "features")],
        "feature_rule" => &[(DEFINITIONS, "feature_rules")],
        "loot_table" => &[(BP, "loot_tables")],
        "recipe" => &[(BP, "recipes")],
        "trade_table" => &[(BP, "trading")],
        "camera_preset" => &[(GDK_BP, "cameras/presets")],
        "aim_assist_preset" => &[(GDK_BP, "aim_assist/presets")],
        "aim_assist_categories" => &[(GDK_BP, "aim_assist/categories")],
        "behavior_tree" => &[(GDK_BP, "behavior_trees")],
        "manifest" => &[(BP, "manifest.json"), (RP, "manifest.json")],
        "block_client" => &[(RP, "blocks.json")],
        "attachable" => &[(RP, "attachables")],
        "entity_client" => &[(RP, "entity")],
        "biome_client" => &[(RP, "biomes")],
        "biome_client_legacy" => &[(RP, "biomes_client.json")],
        "particle" => &[(RP, "particles")],
        "animation" => &[(RP, "animations")],
        "animation_controller" => &[(RP, "animation_controllers")],
        "geometry" => &[(RP, "models")],
        "render_controller" => &[(RP, "render_controllers")],
        "material_file" => &[(GDK_RP, "materials")],
        "fog" => &[(RP, "fogs")],
        "atmosphere" => &[(RP, "atmospherics")],
        "color_grading" => &[(RP, "color_grading")],
        "lighting" => &[(RP, "lighting")],
        "water" => &[(RP, "water")],
        "terrain_texture" => &[
            (RP, "textures/terrain_texture.json"),
            (RP, "textures/item_texture.json"),
        ],
        "flipbook_textures" => &[(RP, "textures/flipbook_textures.json")],
        "textures_list" => &[(RP, "textures/textures_list.json")],
        "sound_definitions" => &[(RP, "sounds/sound_definitions.json")],
        "sounds" => &[(RP, "sounds.json")],
        "music_definitions" => &[(RP, "sounds/music_definitions.json")],
        "ui_file" => &[(RP, "ui")],
        "ui_defs" => &[(RP, "ui/_ui_defs.json")],
        "ui_global_variables" => &[(RP, "ui/_global_variables.json")],
        "splashes" => &[(GDK_RP, "splashes.json")],
        "loading_messages" => &[(GDK_RP, "loading_messages.json")],
        "credits" => &[("gdk-retail", "credits/credits.json")],
        "font_metadata" => &[(GDK_RP, "font/font_metadata.json")],
        "emoticons" => &[(GDK_RP, "font/emoticons.json")],
        "texture_ui_info" => &[(RP, "textures/ui")],
        "ddui_root" => &[
            (DDUI_RP, "ddui/root"),
            (
                "gdk-dev/test/assets/OreUIDataDrivenScreenTests/TestRP",
                "ddui/root",
            ),
        ],
        "skin_pack" => &[
            ("gdk-retail/skin_packs/vanilla", "skins.json"),
            ("gdk-retail/skin_packs/custom", "skins.json"),
            ("gdk-retail/skin_packs/persona", "skins.json"),
        ],
        // A piece's files lie side by side in its folder and a source that is a directory
        // takes every `.json` below it, so the two types name their files one by one: of
        // the 66 metadata files the eleven that between them have every member the vanilla
        // pieces write, and every fifth of the others; every sixth of the 58 store files.
        "persona_piece_meta" => &[
            (PERSONA, "pieces/alex_hair/alex_hair.meta.json"),
            (PERSONA, "pieces/alex_pants/alex_pants.meta.json"),
            (PERSONA, "pieces/ari_pants/ari_pants.meta.json"),
            (PERSONA, "pieces/body/medium/medium.meta.json"),
            (
                PERSONA,
                "pieces/body/medium_skeleton/medium_skeleton.meta.json",
            ),
            (PERSONA, "pieces/body/small/small.meta.json"),
            (PERSONA, "pieces/body/smaller/smaller.meta.json"),
            (
                PERSONA,
                "pieces/body/smaller_skeleton/smaller_skeleton.meta.json",
            ),
            (PERSONA, "pieces/efe_hair/efe_hair.meta.json"),
            (PERSONA, "pieces/efe_skin/efe_skin.meta.json"),
            (
                PERSONA,
                "pieces/emote_followMe/communication_follow_me.meta.json",
            ),
            (
                PERSONA,
                "pieces/emote_overThere/communication_point.meta.json",
            ),
            (PERSONA, "pieces/emote_simpleClap/basic_clap.meta.json"),
            (PERSONA, "pieces/kai_shoes/kai_shoes.meta.json"),
            (PERSONA, "pieces/makena_shoes/makena_shoes.meta.json"),
            (PERSONA, "pieces/noor_shirt/noor_shirt.meta.json"),
            (PERSONA, "pieces/standard_eyes/standard_eyes.meta.json"),
            (PERSONA, "pieces/standard_mouth/standard_mouth.meta.json"),
            (PERSONA, "pieces/steve_mouth/steve_mouth.meta.meta.json"),
            (PERSONA, "pieces/straight/straight.meta.json"),
            (PERSONA, "pieces/sunny_hair/sunny_hair.meta.json"),
            (PERSONA, "pieces/zuri_hair/zuri_hair.meta.json"),
        ],
        "persona_piece_store_info" => &[
            (PERSONA, "pieces/alex_hair/alex_hair.store_info.json"),
            (PERSONA, "pieces/ari_pants/ari_pants.store_info.json"),
            (PERSONA, "pieces/efe_hair/efe_hair.store_info.json"),
            (
                PERSONA,
                "pieces/emote_followMe/communication_follow_me.store_info.json",
            ),
            (PERSONA, "pieces/kai_jacket/kai_jacket.store_info.json"),
            (PERSONA, "pieces/makena_shoes/makena_shoes.store_info.json"),
            (PERSONA, "pieces/noor_shoes/noor_shoes.store_info.json"),
            (PERSONA, "pieces/steve_mouth/steve_mouth.store_info.json"),
            (PERSONA, "pieces/sunny_hair/sunny_hair.store_info.json"),
            (PERSONA, "pieces/zuri_pants/zuri_pants.store_info.json"),
        ],
        "languages" => &[(RP, "texts/languages.json")],
        "language_names" => &[(RP, "texts/language_names.json")],
        _ => &[],
    }
}

/// Every `.json` and `.material` file below `at`, sorted.
fn files_below(at: &Path, out: &mut Vec<PathBuf>) {
    if at.is_file() {
        out.push(at.to_path_buf());
        return;
    }
    let mut entries: Vec<PathBuf> = std::fs::read_dir(at)
        .map_or_default(|entries| entries.filter_map(|e| e.ok().map(|e| e.path())).collect());
    entries.sort();
    for path in entries {
        if path.is_dir() {
            files_below(&path, out);
        } else if path
            .extension()
            .is_some_and(|ext| ext == "json" || ext == "material")
        {
            out.push(path);
        }
    }
}

/// The family's sample of the corpus: at most [`FILES`] files, evenly spaced over the sorted
/// list, each as its pack path and its text as plain JSON (comments gone, one line).
pub(super) fn vanilla_sample(family: &str) -> Vec<(String, String)> {
    let Some(root) = std::env::var_os("BEDROCK_ADDON_CORPUS").filter(|root| !root.is_empty())
    else {
        corpus::skipped(
            format_args!("the corpus sample of {family}"),
            corpus::not_set(corpus::CORPUS),
        );
        return Vec::new();
    };
    let root = PathBuf::from(root);
    let mut all: Vec<(PathBuf, PathBuf)> = Vec::new();
    for (pack, below) in sources(family) {
        let pack = root.join(pack);
        let mut files = Vec::new();
        files_below(&pack.join(below), &mut files);
        all.extend(files.into_iter().map(|file| (pack.clone(), file)));
    }
    let step = all.len().div_ceil(FILES).max(1);
    all.into_iter()
        .step_by(step)
        .filter_map(|(pack, file)| {
            let bytes = std::fs::read(&file).ok()?;
            let text = String::from_utf8(bytes).ok()?;
            let value = parse(text.trim_start_matches('\u{feff}'))?;
            let plain = bedrock_addon::json::to_text(&value).ok()?;
            let path = file.strip_prefix(&pack).ok()?.to_str()?.replace('\\', "/");
            Some((path, plain))
        })
        .collect()
}
