//! The tests that read the game's files (`BEDROCK_ADDON_CORPUS`): the sample pack's legacy
//! items, and the shipped game's re-serialised vanilla items as a check of the upgrade chain
//! (1.26.20 development and 1.26.45 shipped data), never committed. Each is skipped without the
//! corpus.

use std::path::{Path, PathBuf};

use bedrock_addon_core::document::ComponentRef;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_family_item::component::{ItemComponent, MaxStackSize, StartUsing, UseModifiers};
use bedrock_addon_family_item::{Item, ItemFormat};
use bedrock_addon_shared_shapes::CreativeCategory;
use bedrock_addon_test_support::corpus;

use crate::item::common::*;

/// The sample pack's `behavior_pack/items/<name>.json`, from the corpus (never committed), or
/// `None` after printing the skip line of `check`: the variable is not set, or the file cannot
/// be read.
fn sample(check: &str, name: &str) -> Option<String> {
    let Some(root) = std::env::var_os(corpus::CORPUS) else {
        corpus::skipped(check, corpus::not_set(corpus::CORPUS));
        return None;
    };
    let path = std::path::Path::new(&root)
        .join("bedrock-samples/behavior_pack/items")
        .join(format!("{name}.json"));
    match std::fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(error) => {
            corpus::skipped(check, format_args!("{}: {error}", path.display()));
            None
        }
    }
}

/// The sample pack's legacy items the tests read.
const VANILLA_LEGACY_ITEMS: [&str; 5] = [
    "camera",
    "suspicious_stew",
    "beetroot_seeds",
    "chorus_fruit",
    "glow_berries",
];

/// The texts of [`VANILLA_LEGACY_ITEMS`], in order, or `None` after printing the skip line.
fn vanilla_legacy_items() -> Option<Vec<String>> {
    VANILLA_LEGACY_ITEMS
        .iter()
        .map(|n| sample("the vanilla legacy items", n))
        .collect()
}

#[test]
fn the_vanilla_legacy_items_load_as_the_legacy_format_in_any_pack() {
    let Some(texts) = vanilla_legacy_items() else {
        return;
    };
    for (name, text) in VANILLA_LEGACY_ITEMS.iter().zip(&texts) {
        let item = loads(text, &allowlisted());
        assert!(item.components.is_empty(), "{name}: components");
        assert_eq!(item.legacy.format, ItemFormat::Legacy, "{name}");
        assert!(item.legacy.format_item.is_some(), "{name}: format_item");
        assert!(
            above_info(item.diagnostics()).is_empty(),
            "{name}: {:?}",
            item.diagnostics()
        );
        // a third-party pack loads it the same way: no gate on the legacy format
        let third = loads(text, &third_party());
        assert_eq!(*third.value(), *item.value(), "{name}: third-party");
    }
}

/// The members of the legacy format the vanilla legacy items hold are read.
#[test]
fn the_vanilla_legacy_items_hold_their_format_item_members() {
    let Some(texts) = vanilla_legacy_items() else {
        return;
    };
    let camera = loads(&texts[0], &allowlisted());
    let format = camera.legacy.format_item.as_ref().unwrap();
    assert_eq!(format.use_duration, 100_000);
    assert_eq!(format.block.as_deref(), Some("minecraft:camera"));
    let lens = format.camera.as_ref().unwrap();
    assert!((lens.black_bars_screen_ratio - 0.08).abs() < 1e-6);
    assert!((lens.picture_duration - 1.0).abs() < 1e-6);
    let stew = loads(&texts[1], &allowlisted());
    let food = stew
        .legacy
        .format_item
        .as_ref()
        .unwrap()
        .food
        .as_ref()
        .unwrap();
    assert_eq!(food.nutrition, 6);
    assert!((food.saturation() - 0.6).abs() < 1e-6);
    assert_eq!(
        food.on_use_action.as_deref(),
        Some("suspicious_stew_effect")
    );
    assert!(food.can_always_eat);
    let chorus = loads(&texts[3], &allowlisted());
    let food = chorus
        .legacy
        .format_item
        .as_ref()
        .unwrap()
        .food
        .as_ref()
        .unwrap();
    assert_eq!(food.cooldown_time, 20);
    assert_eq!(food.cooldown_type.as_deref(), Some("chorusfruit"));
    let berries = loads(&texts[4], &allowlisted());
    let format = berries.legacy.format_item.as_ref().unwrap();
    // `is_meat` is no legacy key: kept for write-back, no finding
    assert!(format.food.as_ref().unwrap().extra.get("is_meat").is_some());
    let seed = format.seed.as_ref().unwrap();
    assert_eq!(seed.crop_result.as_deref(), Some("cave_vines"));
    assert_eq!(seed.plant_at_face.as_deref(), Some("DOWN"));
    assert!(seed.plant_at_any_solid_surface);
}

/// The corpus entry `entry`, or `None` after printing the skip line of `check`: the variable
/// is not set, or the corpus has no such entry.
fn corpus(check: &str, entry: &str) -> Option<PathBuf> {
    let Some(root) = std::env::var_os(corpus::CORPUS) else {
        corpus::skipped(check, corpus::not_set(corpus::CORPUS));
        return None;
    };
    let path = Path::new(&root).join(entry);
    if path.exists() {
        Some(path)
    } else {
        corpus::skipped(check, format_args!("{} is missing", path.display()));
        None
    }
}

/// The 22 pairs: pack folder and item file.
fn pairs() -> Vec<(&'static str, String)> {
    let mut out = vec![("vanilla_1.20.50", "apple".to_owned())];
    for name in ["ominous_trial_key", "trial_key", "wind_charge"] {
        out.push(("vanilla_1.21.0", name.to_owned()));
    }
    out.push(("vanilla_1.21.10", "breeze_rod".to_owned()));
    for colour in [
        "",
        "black_",
        "blue_",
        "brown_",
        "cyan_",
        "gray_",
        "green_",
        "light_blue_",
        "light_gray_",
        "lime_",
        "magenta_",
        "orange_",
        "pink_",
        "purple_",
        "red_",
        "white_",
        "yellow_",
    ] {
        out.push(("vanilla_1.21.40", format!("{colour}bundle")));
    }
    out
}

/// A base-game behaviour pack's context.
fn base_game() -> LoadContext {
    let mut cx = allowlisted();
    cx.is_base_game_pack = true;
    cx
}

/// `item` normalised for comparison: its components by name (the writer reorders them), its
/// description without unknown members (the shipped game drops them), no legacy reading (each
/// side read its own JSON) and no side-car (the newest format reads none).
fn normalised(item: &Item) -> (String, Vec<String>) {
    // the shorthand and object forms of an item descriptor are the same item
    let mut components: Vec<String> = item
        .components
        .iter()
        .map(|e| {
            format!("{e:?}")
                .replace("form: Name", "form: String")
                .replace("form: Item,", "form: String,")
        })
        .collect();
    components.sort();
    (format!("{:?}", item.description), components)
}

#[test]
fn the_full_chain_matches_the_retail_reserialisation() {
    let Some(dev) = corpus("the full chain against the retail items", "gdk-dev") else {
        return;
    };
    let Some(retail) = corpus("the full chain against the retail items", "gdk-retail") else {
        return;
    };
    let pairs = pairs();
    assert_eq!(pairs.len(), 22);
    for (pack, name) in pairs {
        let path = |root: &Path| {
            root.join("behavior_packs")
                .join(pack)
                .join("items")
                .join(format!("{name}.json"))
        };
        let before = std::fs::read_to_string(path(&dev)).unwrap();
        let after = std::fs::read_to_string(path(&retail)).unwrap();
        let old = loads(&before, &base_game());
        let new = loads(&after, &base_game());
        for d in [old.diagnostics(), new.diagnostics()] {
            assert!(above_info(d).is_empty(), "{pack}/{name}: {d:#?}");
        }
        let (a, b) = (normalised(old.value()), normalised(new.value()));
        let only = |x: &[String], y: &[String]| -> Vec<String> {
            x.iter().filter(|e| !y.contains(e)).cloned().collect()
        };
        assert_eq!(a.0, b.0, "{pack}/{name}: description");
        assert!(
            a.1 == b.1,
            "{pack}/{name}: before only {:#?}\nafter only {:#?}",
            only(&a.1, &b.1),
            only(&b.1, &a.1)
        );
        assert_eq!(
            new.description.menu_category.category,
            Some(CreativeCategory::Items),
            "{name}"
        );
        if let Some(modifiers) = new.components.get::<UseModifiers>() {
            assert_eq!(modifiers.start_using, StartUsing::Always, "{name}");
        }
        if name.ends_with("bundle") {
            // `max_stack_size {}` reads as 1 (inferred)
            assert_eq!(
                new.components.get::<MaxStackSize>().unwrap().value,
                1,
                "{name}"
            );
        }
    }
}

#[test]
fn the_new_1_26_30_items_load_and_upgrade_to_1_26_50() {
    let Some(retail) = corpus("the new 1.26.30 items", "gdk-retail") else {
        return;
    };
    for name in ["red_shrub", "shelf_mushroom"] {
        let path = retail
            .join("behavior_packs/experimental_y_2026_drop_3/items")
            .join(format!("{name}.json"));
        let document = loads(&std::fs::read_to_string(path).unwrap(), &base_game());
        assert!(
            document.diagnostics().is_empty(),
            "{name}: {:#?}",
            document.diagnostics()
        );
        // the 1.26.30 struct, then the step to the newest format, 1.26.50
        assert!(document.version().upgraded, "{name}");
        assert_eq!(
            document.version().parsed_as,
            bedrock_addon_core::version::FormatVersion::new(1, 26, 30),
            "{name}"
        );
        assert_eq!(
            document.description.menu_category.category,
            Some(CreativeCategory::ItemCommandOnly),
            "{name}"
        );
        assert!(document.components.iter().all(|e| matches!(e, ComponentRef::Typed { value, .. } if !matches!(value, ItemComponent::Unknown(_)))));
    }
}
