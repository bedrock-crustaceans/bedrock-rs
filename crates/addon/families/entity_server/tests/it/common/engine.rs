//! The engine's loose entity documents of 1.26.60, copied under `tests/fixtures/engine/`: the
//! mobs the freezing, fall-damage, path-finder and powder-snow server tests spawn, the
//! projectile helper's template and the experimental-field template of the game's beta-load
//! tests. A runtime identifier the game does not hold is filled in by the crate.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Content;

use super::{cx, fixture, reparse, stable};

/// A loose document by file name, its runtime identifiers filled in.
pub fn engine(name: &str) -> String {
    fixture(&format!("engine/{name}"))
        .replace(
            "<PowderSnowServerTestInternal::CAN_STAND_ON_POWDER_SNOW_WALKING_MOB_NAME>",
            "server_test:can_stand_on_powder_snow_walking_mob",
        )
        .replace(
            "<PowderSnowServerTestInternal::CAN_STAND_ON_POWDER_SNOW_MOB_NAME>",
            "test:can_stand_on_powder_snow_mob",
        )
        .replace(
            "<PowderSnowServerTestInternal::DEFAULT_MOB_NAME>",
            "test:default_mob",
        )
}

/// `text` with the first placeholder that starts with `start` (up to its matching `>`, nested
/// placeholders included) replaced by `with`.
fn placeholder(text: &str, start: &str, with: &str) -> String {
    let from = text.find(start).expect("the placeholder");
    let mut depth = 0;
    let mut to = from;
    for (i, c) in text[from..].char_indices() {
        match c {
            '<' => depth += 1,
            '>' => {
                depth -= 1;
                if depth == 0 {
                    to = from + i + 1;
                    break;
                }
            }
            _ => {}
        }
    }
    format!("{}{with}{}", &text[..from], &text[to..])
}

/// The six 1.26.50 mobs of the freezing, fall-damage, path-finder and powder-snow tests.
pub const TEST_MOBS: [&str; 6] = [
    "freezing_immune_mob.json",
    "fall_damage_test_mob.json",
    "path_finder_test_mob.json",
    "powder_snow_block_test_mob.json",
    "powder_snow_test_mob.json",
    "powder_snow_default_mob.json",
];

/// The projectile server tests' custom source actor template, instantiated as one user of it
/// shoots (offsets, no ignite or events). Its `"anchor": 1` is the integer spelling the
/// 1.26.40 → 1.26.50 step converts (at 1.26.50 the typed member is a name), so the helper's
/// format is below 1.26.50: 1.26.40 here.
pub fn custom_projectile() -> String {
    let template = fixture("engine/custom_projectile.fmt.txt");
    let text = placeholder(&template, "<template", "")
        .replace("<format_version>", "1.26.40")
        .replace("<identifier>", "test:custom_projectile")
        .replace("<runtime_identifier>", "minecraft:arrow")
        .replace("<isolated_physics>", "false")
        .replace("<reflect_on_hurt>", "false")
        .replace("<destroy_on_hurt>", "false")
        .replace("<power>", "1.6")
        .replace("<gravity>", "0.05")
        .replace("<potion_effect>", "-1")
        .replace("<angle_offset>", "0.0")
        .replace("<offset x>", "0.0")
        .replace("<offset y>", "-0.1")
        .replace("<offset z>", "0.5");
    let text = placeholder(&text, "<on_hit", r#""impact_damage": {"damage": 4}"#);
    let text = placeholder(&text, "<optional:", "");
    let text = placeholder(&text, "<optional:", "");
    assert!(!text.contains('<'), "{text}");
    text
}

/// The game's pushable upgrade tests' documents, `pushable_upgrade_<version>.json`, each with
/// whether its mob `server_test:test_mob` has the `PushableByBlock` and `PushableByEntity`
/// components: at 1.12.1 without a component (the pre-1.13 `pushable` insert, then the 1.26.10
/// split), none at 1.13.0, both from 1.26.0's `minecraft:pushable {is_pushable,
/// is_pushable_by_piston}` and both from 1.26.10's empty `pushable_by_block` /
/// `pushable_by_entity`.
pub const PUSHABLE_UPGRADE: [(&str, bool); 4] = [
    ("pushable_upgrade_1_12_1.json", true),
    ("pushable_upgrade_1_13_0.json", false),
    ("pushable_upgrade_1_26_0.json", true),
    ("pushable_upgrade_1_26_10.json", true),
];

/// Loads without a warning or an error.
#[track_caller]
pub fn loads_cleanly(name: &str, text: &str) {
    let (_, found) = stable(text, &cx());
    assert!(
        found.iter().all(|d| d.severity < Severity::Warning),
        "{name}: {found:#?}"
    );
}

/// Written, read back equal, and written the same.
#[track_caller]
pub fn round_trips(name: &str, text: &str) {
    let (entity, _) = stable(text, &cx());
    let again = reparse(&entity);
    assert_eq!(again, entity, "{name}");
    assert_eq!(
        again.to_json().unwrap(),
        entity.to_json().unwrap(),
        "{name}"
    );
}
