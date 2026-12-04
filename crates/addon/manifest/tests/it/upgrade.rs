//! A format-0 manifest (no `format_version`, `pack_id` and `packs_version` in its header) is
//! held as format 1, the format the game upgrades it to.

use bedrock_addon_manifest::ManifestFormat;

use crate::common::{format_0, loads};

#[test]
fn a_format_0_manifest_is_held_as_format_1() {
    let document = loads(&format_0(""));
    assert_eq!(document.original_format, ManifestFormat::V0);
    assert_eq!(document.format, ManifestFormat::V1);
}

/// The load says so at the root (ours: the game upgrades in silence), after the level-2
/// deprecation line of the legacy parser.
#[test]
fn the_load_of_a_format_0_manifest_says_it_was_upgraded() {
    let document = loads(&format_0(""));
    let told: Vec<String> = document
        .diagnostics()
        .iter()
        .map(|f| {
            format!(
                "{} {:?} at `{}`",
                f.code.id(),
                f.severity,
                f.location.json_path
            )
        })
        .collect();
    assert_eq!(
        told,
        [
            "core/deprecated_member_worded Warning at `format_version`",
            "core/unusual_format_version Info at ``"
        ]
    );
}
