//! A legacy preset upgraded to the newest shape, and the history path that stops before the
//! upgrade.

use bedrock_addon_core::document::{Content, JsonDocument};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_camera::CameraPreset;
use bedrock_addon_family_camera::history::{self, PresetHistory};

use crate::common::*;

fn history_text() -> String {
    preset_with("1.21.60", r#""radius": 0.1, "listener": "player""#)
}

fn history_path() -> PackPath {
    PackPath::from_static("cameras/presets/a.json")
}

#[test]
fn a_1_19_50_preset_is_marked_upgraded_and_keeps_the_version_it_was_written_at() {
    let document = loads(preset(
        r#"{"format_version": "1.19.50", "minecraft:camera_preset": {"identifier": "ex:a", "inherit_from": "minecraft:free"}}"#,
    ));
    let version = document.version();
    assert_eq!(version.written, Some(FormatVersion::new(1, 19, 50)));
    assert_eq!(version.parsed_as, FormatVersion::new(1, 19, 50));
    assert!(version.upgraded);
}

#[test]
fn the_step_sets_the_apply_inherited_flag_and_a_native_document_keeps_it_unset() {
    let old = loads(preset(&preset_json("1.19.50", EVERY_PRESET_MEMBER)));
    let new = loads(preset(&preset_json("1.26.50", EVERY_PRESET_MEMBER)));
    assert!(old.version().upgraded && !new.version().upgraded);
    // The step stores 1 in the inherited-starting-rotation flag and touches nothing else; a
    // document read at 1.26.50 keeps the constructor's 0.
    assert!(old.applies_inherited_starting_rotation());
    assert!(!new.applies_inherited_starting_rotation());
}

#[test]
fn the_step_copies_every_member_unchanged() {
    let old = loads(preset(&preset_json("1.19.50", EVERY_PRESET_MEMBER)));
    let new = loads(preset(&preset_json("1.26.50", EVERY_PRESET_MEMBER)));
    let mut copied = old.value().clone();
    copied.apply_inherited_starting_rotation = false;
    assert_eq!(&copied, new.value());
}

#[test]
fn an_upgraded_preset_applies_the_inherited_starting_rotation_up_to_1_26_49() {
    for version in ["1.19.50", "1.26.49"] {
        let document = loads(preset(&preset_with(version, r#""pos_x": 1"#)));
        assert!(document.version().upgraded, "{version}");
        assert!(document.applies_inherited_starting_rotation(), "{version}");
    }
}

#[test]
fn a_preset_read_at_1_26_50_does_not_apply_it() {
    // The constructor's zero fill.
    let document = loads(preset(&preset_with("1.26.50", r#""pos_x": 1"#)));
    assert!(!document.applies_inherited_starting_rotation());
    assert!(!document.apply_inherited_starting_rotation);
}

#[test]
fn the_history_path_reads_a_1_21_60_preset_as_its_first_struct() {
    let cx = LoadContext::detached();
    let written =
        CameraPreset::parse_as_written(&history_path(), history_text().as_bytes(), &cx).unwrap();
    assert_eq!(written.version().parsed_as, FormatVersion::new(1, 19, 50));
    assert!(matches!(written.value(), PresetHistory::V1_19_50(_)));
}

#[test]
fn upgrading_the_history_value_gives_the_preset_the_direct_parse_gives() {
    let cx = LoadContext::detached();
    let text = history_text();
    let written = CameraPreset::parse_as_written(&history_path(), text.as_bytes(), &cx).unwrap();
    let upgraded = history::upgrade(written, &cx).unwrap();
    let direct = <CameraPreset as Content>::parse(&history_path(), text.as_bytes(), &cx).unwrap();
    assert_eq!(upgraded.value(), direct.value());
    assert_eq!(upgraded.diagnostics(), direct.diagnostics());
}

#[test]
fn a_rejected_preset_is_rejected_on_the_history_path_with_the_same_findings() {
    let cx = LoadContext::detached();
    let bad = preset_with("1.21.60", r#""radius": 100"#);
    let a = CameraPreset::parse_as_written(&history_path(), bad.as_bytes(), &cx).unwrap_err();
    let b = <CameraPreset as Content>::parse(&history_path(), bad.as_bytes(), &cx).unwrap_err();
    assert_eq!(errors(&a.diagnostics), errors(&b.diagnostics));
}

#[test]
fn the_vanilla_presets_apply_the_inherited_starting_rotation() {
    for name in VANILLA_PRESETS {
        let text = fixture(&format!("vanilla/cameras/presets/{name}.json"));
        let document = loads(preset(&text));
        assert!(document.applies_inherited_starting_rotation(), "{name}");
    }
}

/// The 1.26.60 vanilla presets (copied verbatim): every one a legacy-slice document (1.19.50,
/// 1.21.0, 1.21.80, 1.21.90), loaded upgraded with the apply-inherited flag set.
#[test]
fn the_1_26_60_vanilla_presets_load_upgraded_with_the_flag_set() {
    for name in VANILLA_PRESETS {
        let document = loads(preset(&fixture(&format!(
            "vanilla_current/cameras/presets/{name}.json"
        ))));
        assert!(document.version().upgraded, "{name}");
        assert!(document.applies_inherited_starting_rotation(), "{name}");
    }
}

#[test]
fn the_1_26_60_vanilla_presets_are_the_presets_the_1_26_36_copy_gives() {
    for name in VANILLA_PRESETS {
        let document = loads(preset(&fixture(&format!(
            "vanilla_current/cameras/presets/{name}.json"
        ))));
        let older = loads(preset(&fixture(&format!(
            "vanilla/cameras/presets/{name}.json"
        ))));
        assert_eq!(document.value(), older.value(), "{name}");
    }
}
