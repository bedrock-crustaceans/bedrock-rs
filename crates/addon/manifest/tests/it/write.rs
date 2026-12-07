//! Writing: `Manifest::new` / `with_ids`, write in the read format, parse → write → parse equal,
//! and what a legacy format cannot hold.

use bedrock_addon_core::pack_identity::{PackScope, PackType};
use bedrock_addon_core::version::{MinEngineVersion, SemVersion};
use bedrock_addon_json::Value;
use bedrock_addon_json::{EncodeError, WriteStyle};
use bedrock_addon_manifest::{
    Dependency, Manifest, ManifestFormat, MemoryTier, ModuleType, NativeModuleVersion, Setting,
};
use uuid::Uuid;

use crate::common::{
    fixtures, format_0, format_2, format_3, loads, multiselect_manifest, parse, parse_str,
    round_trip, selection_text_manifests,
};

const HEADER: Uuid = Uuid::from_u128(0x1111_1111_1111_1111_1111_1111_1111_1111);
const MODULE: Uuid = Uuid::from_u128(0x2222_2222_2222_2222_2222_2222_2222_2222);

#[test]
fn with_ids_writes_a_deterministic_format_2_manifest() {
    let manifest = Manifest::with_ids("Ruby lamps", PackType::Behavior, HEADER, MODULE);
    let expected = r#"{
  "format_version": 2,
  "header": {
    "name": "Ruby lamps",
    "uuid": "11111111-1111-1111-1111-111111111111",
    "version": [
      1,
      0,
      0
    ],
    "min_engine_version": [
      1,
      26,
      70
    ]
  },
  "modules": [
    {
      "type": "data",
      "uuid": "22222222-2222-2222-2222-222222222222",
      "version": [
        1,
        0,
        0
      ]
    }
  ]
}
"#;
    assert_eq!(manifest.to_json().unwrap(), expected);
    assert_eq!(
        Manifest::with_ids("Ruby lamps", PackType::Behavior, HEADER, MODULE),
        manifest
    );
    // It reads back to itself.
    assert_eq!(parse_str(expected).unwrap().into_value(), manifest);
}

// A `min_engine_version` is enforced for behaviour and resource packs alone; the reader warns of
// one on any other.
#[test]
fn a_new_manifest_of_a_pack_that_ignores_min_engine_version_has_none() {
    for pack_type in [PackType::Music, PackType::Skins, PackType::PersonaPiece] {
        let manifest = Manifest::with_ids("Ruby", pack_type, HEADER, MODULE);
        let read = parse_str(&manifest.to_json().unwrap()).unwrap();
        assert!(
            read.diagnostics().is_empty(),
            "{pack_type:?}: {:?}",
            read.diagnostics()
        );
        assert_eq!(read.into_value(), manifest, "{pack_type:?}");
    }
}

#[test]
fn new_gives_fresh_uuids_and_the_engine_version() {
    let first = Manifest::new("Ruby", PackType::Resource);
    let second = Manifest::new("Ruby", PackType::Resource);
    assert_ne!(first.header.uuid, second.header.uuid);
    assert_ne!(first.header.uuid, first.modules[0].uuid);
    assert_eq!(first.format, ManifestFormat::V2);
    assert_eq!(first.modules[0].module_type, ModuleType::Resources);
    assert_eq!(first.header.version, SemVersion::new(1, 0, 0));
    assert_eq!(
        first.header.min_engine_version,
        Some(MinEngineVersion::new(1, 26, 70))
    );
    assert!(parse_str(&first.to_json().unwrap()).is_ok());
}

#[test]
fn every_vanilla_manifest_round_trips_in_its_format() {
    let mut count = 0;
    for format in [
        "vanilla/behavior_packs",
        "vanilla/resource_packs",
        "vanilla/skin_packs",
        "vanilla/test",
    ] {
        let mut stack = vec![fixtures().join(format)];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.file_name().is_some_and(|n| n == "manifest.json") {
                    let text = String::from_utf8(std::fs::read(&path).unwrap()).unwrap();
                    let manifest = round_trip(&text);
                    let read = loads(&text);
                    assert_eq!(manifest.format, read.format, "{}", path.display());
                    count += 1;
                }
            }
        }
    }
    assert_eq!(count, 221);
}

#[test]
fn a_format_1_manifest_is_written_as_format_1() {
    let text = format_2("", "").replacen("\"format_version\": 2", "\"format_version\": 1", 1);
    let written = round_trip(&text).to_json().unwrap();
    assert!(
        written.starts_with("{\n  \"format_version\": 1,"),
        "{written}"
    );
}

/// A format-1 behaviour pack manifest whose header `min_engine_version` member is `member`
/// (`""` for none).
fn format_1_with_min_engine(member: &str) -> String {
    format_2("", "")
        .replacen("\"format_version\": 2", "\"format_version\": 1", 1)
        .replacen(",\n    \"min_engine_version\": [1, 26, 20]", member, 1)
}

/// The pretty-printed `min_engine_version` member of a written legacy header.
fn written_min_engine(major: u16, minor: u16, patch: u16) -> String {
    format!("\"min_engine_version\": [\n      {major},\n      {minor},\n      {patch}\n    ]")
}

// The writer writes back what was read; loading uses the capped value.
#[test]
fn a_format_1_min_engine_version_above_the_cap_is_written_as_read() {
    let text = format_1_with_min_engine(",\n    \"min_engine_version\": [1, 16, 0]");
    let manifest = round_trip(&text);
    assert_eq!(
        manifest.header.min_engine_version,
        Some(MinEngineVersion::FORMAT_1_CAP),
        "loading uses the capped value"
    );
    let written = manifest.to_json().unwrap();
    assert!(
        written.contains(&written_min_engine(1, 16, 0)),
        "the value read is written back:\n{written}"
    );
    let again = round_trip(&written);
    assert_eq!(again, manifest);
    assert_eq!(again.to_json().unwrap(), written);
}

#[test]
fn a_format_1_min_engine_version_changed_after_reading_is_written_as_changed() {
    let text = format_1_with_min_engine(",\n    \"min_engine_version\": [1, 16, 0]");
    let mut manifest = loads(&text).into_value();
    manifest.header.min_engine_version = Some(MinEngineVersion::new(1, 10, 0));
    let written = manifest.to_json().unwrap();
    assert!(written.contains(&written_min_engine(1, 10, 0)), "{written}");
    assert_eq!(
        written.matches("min_engine_version").count(),
        1,
        "{written}"
    );
}

#[test]
fn a_format_1_min_engine_version_removed_after_reading_is_not_written() {
    let text = format_1_with_min_engine(",\n    \"min_engine_version\": [1, 16, 0]");
    let mut manifest = loads(&text).into_value();
    manifest.header.min_engine_version = None;
    let written = manifest.to_json().unwrap();
    assert!(!written.contains("min_engine_version"), "{written}");
}

#[test]
fn a_format_1_pack_without_min_engine_version_is_written_without_one() {
    let manifest = round_trip(&format_1_with_min_engine(""));
    assert_eq!(
        manifest.header.min_engine_version,
        Some(MinEngineVersion::FORMAT_1_DEFAULT),
        "loading uses the default"
    );
    let written = manifest.to_json().unwrap();
    assert!(!written.contains("min_engine_version"), "{written}");
}

#[test]
fn a_format_1_min_engine_version_of_1_2_5_is_written_as_read() {
    let manifest = round_trip(&format_1_with_min_engine(
        ",\n    \"min_engine_version\": [1, 2, 5]",
    ));
    let written = manifest.to_json().unwrap();
    assert!(written.contains(&written_min_engine(1, 2, 5)), "{written}");
}

#[test]
fn a_format_3_manifest_round_trips_with_every_member() {
    let text = r#"{
  "format_version": 3,
  "header": {
    "name": "Ruby",
    "description": "rich",
    "uuid": "11111111-1111-1111-1111-111111111111",
    "version": "1.2.3-beta.1",
    "min_engine_version": "1.26.50",
    "pack_scope": "world",
    "platform_locked": false,
    "pack_optimization_version": "0.1.0"
  },
  "modules": [
    { "type": "data", "uuid": "22222222-2222-2222-2222-222222222222", "version": "1.0.0" },
    { "type": "script", "uuid": "33333333-3333-3333-3333-333333333333", "version": "1.0.0",
      "language": "javascript", "entry": "scripts/main.js", "description": "s" }
  ],
  "dependencies": [
    { "uuid": "44444444-4444-4444-4444-444444444444", "version": "1.0.0" },
    { "module_name": "@minecraft/server", "version": "2.1.0", "optional": false },
    { "module_name": "@minecraft/server-ui", "version": "internal" }
  ],
  "capabilities": ["script_eval"],
  "settings": [
    { "type": "label", "text": "L" },
    { "type": "slider", "name": "a:s", "text": "S", "min": 0.1, "max": 2.5, "step": 0.1, "default": 1 },
    { "type": "toggle", "name": "a:t", "text": "T", "default": false },
    { "type": "dropdown", "name": "a:d", "text": "D", "default": "x",
      "options": [ { "name": "x", "text": "X" }, { "name": "y", "text": "Y" } ] },
    { "type": "multiselect", "name": "a:m", "text": "M", "defaults": ["y"],
      "options": [ { "name": "x", "text": "X" }, { "name": "y", "text": "Y" } ] }
  ],
  "subpacks": [ { "folder_name": "high", "name": "High", "memory_performance_tier": 3 } ],
  "metadata": { "authors": ["me"], "license": "MIT", "url": "https://example.com",
                "product_type": "addon", "generated_with": { "tool": ["1.0.0", "2.0"] } },
  "has_education_metadata": true
}"#;
    let manifest = round_trip(text);
    assert_eq!(manifest.format, ManifestFormat::V3);
    assert_eq!(manifest.settings.len(), 5);
    assert_eq!(manifest.subpacks[0].memory_tier, MemoryTier::Tier3);
    assert_eq!(manifest.has_education_metadata, Some(true));
    assert!(matches!(
        manifest.dependencies[2],
        Dependency::NativeModule {
            version: NativeModuleVersion::LatestInternal,
            ..
        }
    ));
    // Written as the integer 3: the comprehensive document's `format_version` is a `u8`
    // and the engine's own format-3 manifests spell it so.
    let written = manifest.to_json().unwrap();
    assert!(written.contains("\"format_version\": 3,"), "{written}");
    assert!(written.contains("\"min\": 0.1,"), "{written}");
    assert_eq!(
        crate::common::parse_str(&written).unwrap().into_value(),
        manifest
    );
}

#[test]
fn the_unknown_members_of_a_legacy_manifest_are_written_after_the_known_ones() {
    let text = format_2(",\n    \"author\": \"me\"", ",\n  \"comment\": [1, 2]");
    let manifest = round_trip(&text);
    assert_eq!(
        manifest.header.extra.get("author").and_then(Value::as_str),
        Some("me")
    );
    let written = manifest.to_json().unwrap();
    assert!(written.find("\"modules\"").unwrap() < written.find("\"comment\"").unwrap());
}

#[test]
fn legacy_subpacks_write_the_smallest_memory_tier_of_their_tier() {
    let subpacks = r#",
  "subpacks": [
    { "folder_name": "a", "name": "A", "memory_tier": 40 },
    { "folder_name": "b", "name": "B", "memory_tier": 11 },
    { "folder_name": "c", "name": "C", "memory_performance_tier": 4 }
  ]"#;
    let manifest = round_trip(&format_2("", subpacks));
    let tiers: Vec<MemoryTier> = manifest.subpacks.iter().map(|s| s.memory_tier).collect();
    assert_eq!(
        tiers,
        [MemoryTier::Tier5, MemoryTier::Tier1, MemoryTier::Tier4]
    );
    let written: String = manifest.to_json().unwrap().split_whitespace().collect();
    for member in [
        r#""folder_name":"a","name":"A","memory_tier":32"#,
        r#""folder_name":"b","name":"B","memory_tier":11"#,
        r#""folder_name":"c","name":"C","memory_tier":24"#,
    ] {
        assert!(written.contains(member), "{member}: {written}");
    }
}

#[test]
fn a_legacy_manifest_cannot_hold_a_toggle() {
    let mut manifest = Manifest::with_ids("Ruby", PackType::Resource, HEADER, MODULE);
    manifest.settings.push(Setting::Toggle {
        name: "a:t".to_owned(),
        text: "T".to_owned(),
        default: true,
    });
    let mut out = Vec::new();
    let error = manifest
        .write_json(&mut out, WriteStyle::default())
        .unwrap_err();
    assert!(matches!(error, EncodeError::NotRepresentable { .. }));
    assert!(out.is_empty());
}

#[test]
fn a_format_3_manifest_holds_a_toggle() {
    let mut manifest = Manifest::with_ids("Ruby", PackType::Resource, HEADER, MODULE);
    manifest.settings.push(Setting::Toggle {
        name: "a:t".to_owned(),
        text: "T".to_owned(),
        default: true,
    });
    manifest.format = ManifestFormat::V3;
    let reread = parse_str(&manifest.to_json().unwrap())
        .unwrap()
        .into_value();
    assert_eq!(reread.settings, manifest.settings);
}

#[test]
fn a_non_finite_slider_number_is_not_representable() {
    let mut manifest = Manifest::with_ids("Ruby", PackType::Resource, HEADER, MODULE);
    manifest.format = ManifestFormat::V3;
    manifest.settings.push(Setting::Slider {
        name: "a:s".to_owned(),
        text: "S".to_owned(),
        min: 0.0,
        max: f32::INFINITY,
        step: 1.0,
        default: 0.0,
    });
    assert!(matches!(
        manifest.to_json(),
        Err(EncodeError::NotRepresentable { .. })
    ));
}

#[test]
fn pack_scope_reads_as_its_flags_and_writes_its_spelling() {
    for text in [
        format_2(",\n    \"pack_scope\": \"world\"", ""),
        format_3(",\n    \"pack_scope\": \"world\"", ""),
    ] {
        let manifest = round_trip(&text);
        assert_eq!(manifest.header.pack_scope, Some(PackScope::World));
        let written = manifest.to_json().unwrap();
        assert!(written.contains("\"pack_scope\": \"world\""), "{written}");
    }
}

/// The game's scope table maps `"global"` 1,
/// `"system"` 8, `"world"` 6 and `"any"` 7 with
/// no other spelling.
#[test]
fn the_system_pack_scope_writes_its_spelling() {
    for text in [
        format_2(",\n    \"pack_scope\": \"system\"", ""),
        format_3(",\n    \"pack_scope\": \"system\"", ""),
    ] {
        let manifest = round_trip(&text);
        assert_eq!(manifest.header.pack_scope, Some(PackScope::System));
        let written = manifest.to_json().unwrap();
        assert!(written.contains("\"pack_scope\": \"system\""), "{written}");
    }
}

#[test]
fn an_unknown_pack_scope_is_written_back() {
    for text in [
        format_2(",\n    \"pack_scope\": \"level\"", ""),
        format_3(",\n    \"pack_scope\": \"level\"", ""),
    ] {
        let manifest = round_trip(&text);
        assert_eq!(manifest.header.pack_scope, None);
        let written = manifest.to_json().unwrap();
        assert!(written.contains("\"pack_scope\": \"level\""), "{written}");
    }
}

#[test]
fn a_scope_without_a_spelling_is_not_representable() {
    let mut manifest = Manifest::with_ids("Ruby", PackType::Resource, HEADER, MODULE);
    manifest.header.pack_scope = Some(PackScope::Level);
    assert!(matches!(
        manifest.to_json(),
        Err(EncodeError::NotRepresentable { .. })
    ));
}

#[test]
fn generated_with_versions_are_written_as_spelled() {
    let metadata = r#",
  "metadata": { "generated_with": { "tool": ["1.0.0", "2.0", "3", [1, 2, 3]] } }"#;
    let written = round_trip(&format_2("", metadata)).to_json().unwrap();
    let compact: String = written.split_whitespace().collect();
    assert!(
        compact.contains(r#""tool":["1.0.0","2.0","3",[1,2,3]]"#),
        "{written}"
    );
    let metadata = r#",
  "metadata": { "generated_with": { "tool": ["2.0"] } }"#;
    let manifest = round_trip(&format_3("", metadata));
    let tool = &manifest
        .metadata
        .as_ref()
        .unwrap()
        .generated_with
        .as_ref()
        .unwrap()["tool"];
    assert_eq!(tool[0].version, SemVersion::new(2, 0, 0));
    let written = manifest.to_json().unwrap();
    let compact: String = written.split_whitespace().collect();
    assert!(compact.contains(r#""tool":["2.0"]"#), "{written}");
}

#[test]
fn pack_optimization_version_is_written_as_spelled() {
    for (text, expected) in [
        (
            format_2(",\n    \"pack_optimization_version\": [0, 1, 0]", ""),
            r#""pack_optimization_version":[0,1,0]"#,
        ),
        (
            format_2(",\n    \"pack_optimization_version\": \"0.1\"", ""),
            r#""pack_optimization_version":"0.1""#,
        ),
        (
            format_3(",\n    \"pack_optimization_version\": \"0.1\"", ""),
            r#""pack_optimization_version":"0.1""#,
        ),
    ] {
        let written = round_trip(&text).to_json().unwrap();
        let compact: String = written.split_whitespace().collect();
        assert!(compact.contains(expected), "{written}");
    }
}

#[test]
fn an_empty_name_is_written_back_empty() {
    for text in [format_2("", ""), format_3("", "")] {
        let text = text.replacen("\"name\": \"Ruby\"", "\"name\": \"\"", 1);
        let manifest = round_trip(&text);
        assert_eq!(manifest.header.name, "");
        let written = manifest.to_json().unwrap();
        assert!(written.contains("\"name\": \"\","), "{written}");
    }
}

/// A legacy manifest's `metadata` has no place for an unknown member: it is not written back.
#[test]
fn an_unknown_member_of_a_legacy_metadata_is_not_written() {
    let text = format_2(
        "",
        r#", "metadata": {"authors": ["a"], "x_meta": 1, "license": "MIT"}"#,
    );
    let written = loads(&text).to_json().unwrap();
    assert!(!written.contains("x_meta"), "{written}");
    assert!(written.contains(r#""license": "MIT""#), "{written}");
}

/// A format-0 manifest is held and written as format 1, the format the game upgrades it to:
/// the members move, so the written text is another text.
#[test]
fn a_format_0_manifest_is_written_as_format_1() {
    let written = loads(&format_0("")).to_json().unwrap();
    assert!(written.contains(r#""format_version": 1"#), "{written}");
    assert!(
        written.contains(r#""uuid": "11111111-1111-1111-1111-111111111111""#)
            && !written.contains("pack_id"),
        "{written}"
    );
}

/// The written manifest is one of format 1: nothing more to tell, and the same value but for
/// the format it says it was read in.
#[test]
fn a_written_format_0_manifest_reads_back_as_the_same_value() {
    let document = loads(&format_0(""));
    let written = document.to_json().unwrap();
    let again = loads(&written);
    assert!(again.diagnostics().is_empty(), "{:?}", again.diagnostics());
    assert_eq!(again.original_format, ManifestFormat::V1);
    let mut expected = document.into_value();
    expected.original_format = ManifestFormat::V1;
    assert_eq!(again.value(), &expected);
    assert_eq!(again.to_json().unwrap(), written);
}

/// Written and read back to the same manifest, written the same.
#[test]
fn a_multiselect_s_selection_text_is_written_back() {
    for text in selection_text_manifests() {
        let document =
            parse(text.as_bytes()).unwrap_or_else(|rejected| panic!("{:#?}", rejected.diagnostics));
        let written = document.to_json().unwrap();
        assert!(
            written.contains("\"selection_text\": \"select something\""),
            "{written}"
        );
        let again = parse(written.as_bytes()).unwrap();
        assert_eq!(again.value(), document.value());
        assert_eq!(again.to_json().unwrap(), written);
    }
}

#[test]
fn a_multiselect_without_a_selection_text_writes_none() {
    let document = parse(multiselect_manifest().as_bytes()).unwrap();
    assert!(!document.to_json().unwrap().contains("selection_text"));
}
