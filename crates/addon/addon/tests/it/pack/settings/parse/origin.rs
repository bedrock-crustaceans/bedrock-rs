//! The file a document is read as: its name, its side and the origin of its findings.

use bedrock_addon::pack::PackSide;
use bedrock_addon::pack::settings::{GLOBAL_FILE, SavedSettings, WORLD_FILE};

use crate::pack::settings::common::{EMPTY_ENTRY, closes, document, parse_text, refused_text};

#[test]
fn parse_reads_the_text_as_the_world_file() {
    let loaded = SavedSettings::parse(document("\"1.21.100\"", EMPTY_ENTRY).as_bytes()).unwrap();
    assert_eq!(loaded.origin().path.as_str(), WORLD_FILE);
    assert_eq!(loaded.origin().side, PackSide::Behavior);
    assert!(loaded.origin().pack.is_app_data());
    let rejected = SavedSettings::parse(b"{}").unwrap_err();
    closes(&rejected.diagnostics, WORLD_FILE);
    assert_eq!(rejected.origin.path.as_str(), WORLD_FILE);
}

#[test]
fn the_origin_is_the_last_segment_of_the_name_and_the_global_file_is_on_the_resource_side() {
    let text = document("\"1.21.100\"", EMPTY_ENTRY);
    for name in [
        GLOBAL_FILE.to_owned(),
        format!("/data/settings/{GLOBAL_FILE}"),
        format!("C:\\data\\settings\\{GLOBAL_FILE}"),
    ] {
        let loaded = parse_text(&name, &text).unwrap();
        assert_eq!(loaded.origin().path.as_str(), GLOBAL_FILE, "{name}");
        assert_eq!(loaded.origin().side, PackSide::Resource, "{name}");
    }
    let loaded = parse_text("worlds/a/my_settings.json", &text).unwrap();
    assert_eq!(loaded.origin().path.as_str(), "my_settings.json");
    assert_eq!(loaded.origin().side, PackSide::Behavior);
    // The closing finding names the file as the caller did.
    let name = "/data/worlds/a/world_behavior_pack_settings.json";
    let found = refused_text(name, "{}");
    closes(&found, name);
    for finding in &found {
        assert_eq!(finding.location.path.as_ref().unwrap().as_str(), WORLD_FILE);
        assert!(finding.location.pack.as_ref().unwrap().is_app_data());
    }
}
