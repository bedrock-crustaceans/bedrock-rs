//! Writing the camera documents back: round trips and the written shape.

use bedrock_addon_core::document::{Content, JsonDocument};
use bedrock_addon_core::id::{CameraListId, CameraPresetId};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_camera::history::PresetHistory;
use bedrock_addon_family_camera::{CameraList, CameraPreset, CameraSpline, Easing};
use bedrock_addon_json::Value;

use crate::common::*;

/// Writes `value`, reads the text back and requires the same value and an identical rewrite;
/// the written text.
#[track_caller]
fn rewritten<T: Content + PartialEq + std::fmt::Debug>(path: &'static str, value: &T) -> String {
    let written = value.to_json().unwrap();
    let again = loads(load::<T>(path, &written));
    assert_eq!(again.value(), value);
    assert_eq!(again.to_json().unwrap(), written);
    written
}

fn payload(value: &Value) -> Value {
    value
        .as_object()
        .unwrap()
        .get("minecraft:camera_preset")
        .unwrap()
        .clone()
}

fn json(text: &str) -> Value {
    bedrock_addon_json::from_str_jsonc(text).unwrap()
}

#[test]
fn a_1_19_50_preset_is_written_with_its_22_members_and_nothing_else() {
    let document = loads(preset(&preset_json("1.19.50", EVERY_PRESET_MEMBER)));
    let written = json(&document.to_json().unwrap());
    assert_eq!(
        payload(&written).as_object().unwrap().len(),
        22,
        "the 22 members of the 1.19.50 struct"
    );
}

#[test]
fn the_history_value_is_written_at_the_version_it_was_read_at_and_reads_back_the_same() {
    let text = preset_with("1.21.60", r#""radius": 0.1, "listener": "player""#);
    let path = PackPath::from_static("cameras/presets/a.json");
    let cx = LoadContext::detached();
    let written = CameraPreset::parse_as_written(&path, text.as_bytes(), &cx).unwrap();
    let rewritten = written.to_json().unwrap();
    assert!(
        rewritten.contains(r#""format_version": "1.21.60""#),
        "{rewritten}"
    );
    let again = CameraPreset::parse_as_written(&path, rewritten.as_bytes(), &cx).unwrap();
    assert!(matches!(again.value(), PresetHistory::V1_19_50(_)));
    assert_eq!(again.value(), written.value());
    assert_eq!(again.version().written, Some(FormatVersion::new(1, 21, 60)));
    assert_eq!(again.to_json().unwrap(), rewritten);
}

#[test]
fn vanilla_presets_are_written_back_member_for_member() {
    for name in VANILLA_PRESETS {
        let text = fixture(&format!("vanilla/cameras/presets/{name}.json"));
        let document = loads(preset(&text));
        let written = rewritten("cameras/presets/test.json", document.value());
        // Nothing added, nothing lost: the payload is the file's, member for member.
        assert_eq!(payload(&json(&written)), payload(&json(&text)), "{name}");
    }
}

#[test]
fn an_upgraded_vanilla_preset_is_written_at_1_19_50() {
    for name in VANILLA_PRESETS {
        let text = fixture(&format!("vanilla/cameras/presets/{name}.json"));
        let document = loads(preset(&text));
        let written = json(&document.to_json().unwrap());
        assert_eq!(
            written
                .as_object()
                .unwrap()
                .get("format_version")
                .unwrap()
                .as_str()
                .unwrap(),
            "1.19.50",
            "{name}: an upgraded preset is written where the step's flag reads back"
        );
    }
}

#[test]
fn the_1_26_60_vanilla_presets_are_written_and_read_back_to_the_same_preset() {
    for name in VANILLA_PRESETS {
        let document = loads(preset(&fixture(&format!(
            "vanilla_current/cameras/presets/{name}.json"
        ))));
        rewritten("cameras/presets/test.json", document.value());
    }
}

#[test]
fn a_hand_built_preset_writes_what_it_holds_and_nothing_else() {
    let mut preset = CameraPreset::new(CameraPresetId::parse("ex:built"));
    preset.inherit_from = Some(CameraPresetId::parse("minecraft:free"));
    preset.radius = Some(0.1);
    preset.player_effects = Some(false);
    preset.starting_rot = Some([1.5, -2.0]);
    let written = rewritten("cameras/presets/test.json", &preset);
    assert_eq!(
        written,
        "{\n  \"format_version\": \"1.26.50\",\n  \"minecraft:camera_preset\": {\n    \"identifier\": \"ex:built\",\n    \"inherit_from\": \"minecraft:free\",\n    \"radius\": 0.1,\n    \"player_effects\": false,\n    \"starting_rot\": [\n      1.5,\n      -2.0\n    ]\n  }\n}\n"
    );
}

#[test]
fn a_hand_built_list_writes_what_it_holds_and_nothing_else() {
    let built = CameraList::new(
        CameraListId::parse("ex:l"),
        vec![CameraPresetId::parse("minecraft:free")],
    );
    let written = built.to_json().unwrap();
    assert_eq!(
        written,
        "{\n  \"format_version\": \"1.19.50\",\n  \"minecraft:camera_list\": {\n    \"identifier\": \"ex:l\",\n    \"cameras\": [\n      \"minecraft:free\"\n    ]\n  }\n}\n"
    );
    assert_eq!(loads(list(&written)).value(), &built);
}

#[test]
fn a_spline_file_is_written_member_for_member_without_inventing_one() {
    let text = splines_json(&spline_json(
        "ex:s",
        r#""progress_key_frames": [{"progress": 0.25, "time": 1.5, "easing": "out_expo"}]"#,
    ));
    let document = loads(spline(&text));
    let written = rewritten::<CameraSpline>("cameras/splines/test.json", document.value());
    assert!(
        written.contains(r#""format_version": "1.26.0""#),
        "{written}"
    );
    assert!(
        !written.contains("spline_type"),
        "an absent member is not invented: {written}"
    );
    assert_eq!(json(&written), json(&text));
}

#[test]
fn every_easing_name_is_written_back() {
    for name in Easing::NAMES {
        let document = loads(spline(&splines_json(&spline_json(
            "ex:s",
            &format!(
                r#""progress_key_frames": [{{"progress": 0, "time": 0, "easing": "{name}"}}]"#
            ),
        ))));
        let written = document.to_json().unwrap();
        assert!(
            written.contains(&format!(r#""easing": "{name}""#)),
            "{name}"
        );
    }
}

/// A 1.26.50 document cannot spell the flag the step sets, so an upgraded preset that keeps it
/// (no `starting_rot`) is written at 1.19.50, the struct's first version, which the game reads
/// with the legacy slice and upgrades the same way.
#[test]
fn an_upgraded_preset_is_written_where_its_flag_reads_back() {
    let document = loads(preset(&preset_with("1.21.60", r#""radius": 5"#)));
    assert!(document.version().upgraded);
    assert!(document.applies_inherited_starting_rotation());
    assert_eq!(
        document.version().written,
        Some(FormatVersion::new(1, 21, 60))
    );
    let written = document.to_json().unwrap();
    assert!(
        written.contains(r#""format_version": "1.19.50""#),
        "{written}"
    );
    let again = loads(preset(&written));
    assert!(again.version().upgraded);
    assert_eq!(again.value(), document.value());
    assert_eq!(again.to_json().unwrap(), written);
}

/// With a starting rotation the 1.26.50 form is written; the flag reads back `false`, which the
/// client treats the same when `starting_rot` is set.
#[test]
fn an_upgraded_preset_with_a_starting_rotation_is_written_at_1_26_50() {
    let document = loads(preset(&preset_with("1.21.60", r#""radius": 5"#)));
    let mut rotated = document.value().clone();
    rotated.starting_rot = Some([10.0, 20.0]);
    let written = rotated.to_json().unwrap();
    assert!(
        written.contains(r#""format_version": "1.26.50""#),
        "{written}"
    );
    let again = loads(preset(&written));
    assert!(!again.version().upgraded);
    assert!(!again.applies_inherited_starting_rotation());
    assert_eq!(again.starting_rot, rotated.starting_rot);
}

#[test]
fn a_preset_read_at_1_26_50_is_written_at_1_26_50() {
    let native = loads(preset(&preset_with("1.26.50", r#""radius": 5"#)));
    let written = native.to_json().unwrap();
    assert!(
        written.contains(r#""format_version": "1.26.50""#),
        "{written}"
    );
    assert_eq!(loads(preset(&written)).value(), native.value());
}

#[test]
fn a_coerced_preset_is_written_in_its_members_own_types_and_reads_back_the_same() {
    for version in ["1.19.50", "1.21.60", "1.26.49"] {
        let document = loads(preset(&preset_with(version, COERCING_MEMBERS)));
        let written = document.to_json().unwrap();
        assert!(written.contains(r#""snap_to_target": true"#), "{written}");
        let again = loads(preset(&written));
        assert_eq!(again.value(), document.value(), "{version}");
        assert!(again.diagnostics().is_empty(), "{:#?}", again.diagnostics());
        assert_eq!(again.to_json().unwrap(), written, "{version}");
    }
}

#[test]
fn the_vanilla_camera_entities_are_written_back_and_read_to_the_same_document() {
    for name in VANILLA_ENTITIES {
        let document = loads(entity(&vanilla_entity(name)));
        // Written back and re-read, the document is the same, and so is the second writing.
        let written = document.to_json().unwrap();
        let again = loads(entity(&written));
        assert_eq!(again.value(), document.value(), "{name}");
        assert_eq!(again.to_json().unwrap(), written, "{name}");
    }
}

#[test]
fn the_vanilla_camera_entities_keep_every_component_when_written() {
    for name in VANILLA_ENTITIES {
        let text = vanilla_entity(name);
        let written = loads(entity(&text)).to_json().unwrap();
        assert_eq!(component_keys(&text), component_keys(&written), "{name}");
    }
}

#[test]
fn a_written_camera_entity_carries_the_version_vanilla_ships() {
    let document = loads(entity(&entity_json("minecraft:free", "")));
    assert!(
        document
            .to_json()
            .unwrap()
            .contains(r#""format_version": "1.26.10""#)
    );
}
