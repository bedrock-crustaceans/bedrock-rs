//! `read_saved_settings` and `read_saved_settings_document`: the saved pack-settings files read
//! from disk. The smoke test over the game's own files is `smoke::pack_settings`.

use std::fs;
use std::path::{Path, PathBuf};

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::pack::settings::{
    FileState, GLOBAL_FILE, SavedSettings, SettingValue, SettingsFile, WORLD_FILE,
};
use bedrock_addon_std::{ReadError, read_saved_settings, read_saved_settings_document};

/// A saved-settings fixture of the `bedrock_addon` crate, whose format it is.
fn fixture(name: &str) -> PathBuf {
    bedrock_addon_test_support::fixture::of("addon")
        .join("pack/pack_settings")
        .join(name)
}

const DOCUMENT: &str = r#"{
  "format_version": "1.21.100",
  "minecraft:pack_settings": {
    "settings": [
      {
        "pack_id": "d3349771-6782-4420-875a-fcd6179a8915",
        "values": { "banana:slider": 5, "banana:toggle": false, "banana:dropdown": "apple" }
      }
    ]
  }
}"#;

#[test]
fn a_world_file_is_read_and_parsed() {
    let world = tempfile::tempdir().unwrap();
    let path = world.path().join(WORLD_FILE);
    fs::write(&path, DOCUMENT).unwrap();
    let settings = read_saved_settings(&path).unwrap();
    assert_eq!(settings.settings.len(), 1);
    assert_eq!(
        settings.settings[0].values["banana:slider"],
        SettingValue::Float(5.0)
    );
    assert_eq!(
        settings,
        SavedSettings::parse(DOCUMENT.as_bytes())
            .unwrap()
            .into_value()
    );
}

#[test]
fn a_missing_settings_file_holds_no_values() {
    let world = tempfile::tempdir().unwrap();
    for file in [SettingsFile::World, SettingsFile::Global] {
        let settings = read_saved_settings(world.path().join(file.name())).unwrap();
        assert_eq!(settings, SavedSettings::default());
    }
}

#[test]
fn a_file_that_cannot_be_read_is_an_io_error() {
    let world = tempfile::tempdir().unwrap();
    let path = world.path().join(WORLD_FILE);
    fs::create_dir(&path).unwrap();
    match read_saved_settings(&path) {
        Err(ReadError::Io(error)) => assert_eq!(error.path, path),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_rejected_file_closes_with_a_load_failure_naming_its_path() {
    let path = fixture("unknown_member.json");
    let Err(ReadError::Rejected(rejected)) = read_saved_settings(&path) else {
        panic!("the file is rejected");
    };
    let last = rejected
        .diagnostics
        .iter()
        .rfind(|d| d.severity == Severity::Error)
        .unwrap();
    assert_eq!(
        last.code,
        bedrock_addon::pack::settings::codes::LOAD_FAILED.with([path.display().to_string()])
    );
    assert_eq!(rejected.origin.path.as_str(), "unknown_member.json");
}

#[test]
fn a_saved_document_written_to_disk_reads_back() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(GLOBAL_FILE);
    let first = read_saved_settings(fixture("v1_26_40_string_list.json")).unwrap();
    fs::write(&path, first.to_json().unwrap()).unwrap();
    assert_eq!(read_saved_settings(&path).unwrap(), first);
}

#[test]
fn the_state_of_a_file_for_a_save_follows_the_read() {
    let world = tempfile::tempdir().unwrap();
    let path = world.path().join(WORLD_FILE);
    // What a caller builds from the three outcomes of a read.
    let state = |path: &Path| match read_saved_settings(path) {
        Ok(settings) if path.exists() => FileState::Read(settings),
        Ok(_) => FileState::Missing,
        Err(ReadError::Rejected(_)) => FileState::Failed,
        Err(other) => panic!("{other:?}"),
    };
    assert_eq!(state(&path), FileState::Missing);
    fs::write(&path, DOCUMENT).unwrap();
    assert!(matches!(state(&path), FileState::Read(_)));
    fs::write(&path, "{").unwrap();
    assert_eq!(state(&path), FileState::Failed);
}

// ---- read_saved_settings_document: the reader that keeps the findings -------------------------

/// A file that loads with a finding: a slider value beyond `f32`, an information. A number
/// beyond `f32` is read as the largest finite float with an `InvalidValue` note and the file
/// still loads; refusing it would drop every pack's saved values for one number.
const WARNED: &str = r#"{
  "format_version": "1.21.100",
  "minecraft:pack_settings": {
    "settings": [
      {
        "pack_id": "d3349771-6782-4420-875a-fcd6179a8915",
        "values": { "banana:slider": 1e39 }
      }
    ]
  }
}"#;

/// `WARNED` written as the world's saved settings in a fresh folder.
fn world_with_a_warned_value() -> (tempfile::TempDir, PathBuf) {
    let world = tempfile::tempdir().unwrap();
    let path = world.path().join(WORLD_FILE);
    fs::write(&path, WARNED).unwrap();
    (world, path)
}

#[test]
fn the_document_reader_returns_the_findings_of_a_file_that_loads() {
    let (_world, path) = world_with_a_warned_value();
    let document = read_saved_settings_document(&path)
        .unwrap()
        .expect("the file exists");
    let warnings: Vec<_> = document
        .diagnostics()
        .iter()
        .filter(|d| d.severity == Severity::Info)
        .map(|d| (d.code.id(), d.location.json_path.to_string()))
        .collect();
    assert_eq!(
        warnings,
        [(
            "core/invalid_value",
            "minecraft:pack_settings/settings/0/values/banana:slider".to_owned()
        )]
    );
    assert_eq!(document.origin().path.as_str(), WORLD_FILE);
}

#[test]
fn the_document_reader_s_value_is_the_plain_reader_s() {
    let (_world, path) = world_with_a_warned_value();
    let document = read_saved_settings_document(&path)
        .unwrap()
        .expect("the file exists");
    assert_eq!(document.value(), &read_saved_settings(&path).unwrap());
    assert_eq!(
        document.value().settings[0].values["banana:slider"],
        SettingValue::Float(f32::MAX)
    );
}

#[test]
fn the_document_reader_gives_no_document_for_a_missing_file() {
    let world = tempfile::tempdir().unwrap();
    for file in [SettingsFile::World, SettingsFile::Global] {
        let path = world.path().join(file.name());
        assert!(read_saved_settings_document(&path).unwrap().is_none());
    }
}

#[test]
fn the_document_reader_reads_a_clean_file_without_a_finding() {
    let world = tempfile::tempdir().unwrap();
    let path = world.path().join(WORLD_FILE);
    fs::write(&path, DOCUMENT).unwrap();
    let document = read_saved_settings_document(&path).unwrap().unwrap();
    assert!(document.diagnostics().is_empty());
    assert_eq!(document.value().settings.len(), 1);
}

#[test]
fn the_document_reader_refuses_a_file_with_the_plain_reader_s_findings() {
    let world = tempfile::tempdir().unwrap();
    let path = world.path().join(WORLD_FILE);
    fs::write(&path, "{}").unwrap();
    let Err(ReadError::Rejected(rejected)) = read_saved_settings_document(&path) else {
        panic!("a rejected file");
    };
    let Err(ReadError::Rejected(plain)) = read_saved_settings(&path) else {
        panic!("a rejected file");
    };
    assert_eq!(rejected.diagnostics, plain.diagnostics);
}

#[test]
fn the_document_reader_s_io_error_names_the_path() {
    let world = tempfile::tempdir().unwrap();
    let path = world.path().join(WORLD_FILE);
    fs::create_dir(&path).unwrap();
    match read_saved_settings_document(&path) {
        Err(ReadError::Io(error)) => assert_eq!(error.path, path),
        other => panic!("{other:?}"),
    }
}
