//! The metadata registry upgraded from its 1.21.50 struct to its 1.21.80 one.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::versioning::{Loaded, load};
use bedrock_addon_family_jigsaw::history::MetadataFamily;
use bedrock_addon_json::JsonSlice;

#[test]
fn use_legacy_rotation_is_dropped_with_an_information_on_upgrade() {
    let text = r#"{"format_version": "1.21.50", "minecraft:jigsaw_structure_metadata": {"metadata": {"42": {"size": [1, 2, 3], "use_legacy_rotation": true, "markers": [{"name": "a", "pool": "p", "target": "t", "block": "b", "final_block": "f", "joint_type": "rollable", "pos": [0, 1, 2], "selection_priority": 0, "placement_priority": 0}]}}}}"#;
    let outcome = load::<MetadataFamily>(JsonSlice::new(text), &LoadContext::detached());
    let Some(Loaded::Stable(registry)) = outcome.value else {
        panic!("{:#?}", outcome.diagnostics);
    };
    assert!(outcome.version.upgraded);
    let entry = &registry.metadata["42"];
    assert_eq!(entry.size, [1, 2, 3]);
    assert_eq!(entry.markers.len(), 1);
    let dropped: Vec<_> = outcome
        .diagnostics
        .iter()
        .filter(|d| d.code.id() == "core/dropped_field")
        .collect();
    assert_eq!(dropped.len(), 1);
    assert_eq!(dropped[0].severity, Severity::Info);
    assert_eq!(
        dropped[0].location.json_path.to_string(),
        "minecraft:jigsaw_structure_metadata/metadata/42/use_legacy_rotation"
    );
}
