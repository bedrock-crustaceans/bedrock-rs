//! Vanilla's own `blocks.json` files read as a base-game pack's: the 1.26.50 resource pack's,
//! flattened at 1.21.40, and the retail game's legacy one at 1.1.0.

use std::collections::BTreeMap;

use bedrock_addon_core::diagnostic::{Kind, Severity};

use crate::common::{E, Found, I, Loaded, fixture, load_base, ours, six};

/// How many findings of each `(code, severity)`.
fn tally(found: &[Found]) -> BTreeMap<(&'static str, String), usize> {
    let mut counts = BTreeMap::new();
    for f in found {
        *counts.entry((f.code, f.severity.to_string())).or_insert(0) += 1;
    }
    counts
}

/// The 1.26.50 vanilla resource pack's `blocks.json`, copied, read as the base game's.
fn vanilla_1_26_50() -> Loaded {
    load_base(&fixture("vanilla_1_26_50/blocks.json"))
}

/// The retail game's `resource_packs/vanilla/blocks.json`, `"format_version": [1, 1, 0]`,
/// read as the base game's.
fn vanilla_legacy() -> Loaded {
    load_base(&fixture("vanilla_legacy/blocks.json"))
}

#[test]
fn vanilla_s_1_26_50_file_is_read_at_1_21_40() {
    let loaded = vanilla_1_26_50();
    assert_eq!(
        loaded.block("stone").version().effective.to_string(),
        "1.21.40"
    );
}

#[test]
fn vanilla_s_1_26_50_file_has_only_the_findings_of_its_own_quirks() {
    let loaded = vanilla_1_26_50();
    let found = loaded.found();
    // The texture-list warning for the two seven-key texture lists.
    let seven_faces: Vec<&str> = found
        .iter()
        .filter(|f| f.code == "block_client/bad_textures" && !f.text.is_empty())
        .map(|f| f.text.as_str())
        .collect();
    assert_eq!(
        seven_faces,
        [
            "'minecraft:azalea' | Invalid or incomplete texture list.",
            "'minecraft:flowering_azalea' | Invalid or incomplete texture list."
        ]
    );
    // The unread-member warning for the typo `sounds` of `coral_block`, the only unread member
    // of the file.
    let unread: Vec<&Found> = found
        .iter()
        .filter(|f| f.code == "core/ignored_member" && f.at.contains('/'))
        .collect();
    assert_eq!(unread.len(), 1, "{unread:#?}");
    assert_eq!(
        (unread[0].at.as_str(), unread[0].severity),
        ("coral_block/sounds", I)
    );
    // The legacy-name warning for the 31 legacy keys that are not their own block, kept at
    // debug level in a base-game pack; `lava_cauldron` dropped; nothing at error level.
    let suppressed: Vec<&Found> = found
        .iter()
        .filter(|f| f.code == "block_client/old_name")
        .collect();
    assert_eq!(suppressed.len(), 31);
    assert!(
        suppressed
            .iter()
            .all(|f| f.severity == Severity::Debug && !f.text.is_empty())
    );
    assert!(found.contains(&ours("core/ignored_member", I, "lava_cauldron")));
    assert!(found.iter().all(|f| f.severity < E), "{:#?}", tally(&found));
    assert_eq!(found.len(), 31 + 2 + 1 + 1 + 2, "{:#?}", tally(&found));
}

#[test]
fn vanilla_s_1_26_50_file_registers_every_entry_but_the_old_names() {
    let loaded = vanilla_1_26_50();
    // The 13 legacy keys that are still blocks resolve directly.
    for name in [
        "stone",
        "prismarine",
        "anvil",
        "dirt",
        "quartz_block",
        "red_sandstone",
        "sand",
        "sandstone",
        "cobblestone_wall",
        "purpur_block",
        "sponge",
        "structure_void",
        "tnt",
    ] {
        assert!(loaded.get(name).is_some(), "{name}");
    }
    assert!(
        loaded.get("granite").is_some(),
        "the flattened names are in the file"
    );
    assert!(loaded.get("wool").is_none());
    // `brown_mushroom_block` < `mushroom_stem` < `red_mushroom_block`: the stem ends with the
    // red block's textures.
    assert_eq!(
        loaded.block("mushroom_stem").textures,
        loaded.block("red_mushroom_block").textures
    );
    assert_ne!(
        loaded.block("mushroom_stem").textures,
        loaded.block("brown_mushroom_block").textures
    );
    // 1,352 entries: the 31 old names and `lava_cauldron` apply to nothing; every other entry
    // is one block (the stem is fed by its own entry and by both mushroom blocks).
    assert_eq!(loaded.registry().len(), 1352 - 31 - 1);
}

#[test]
fn vanilla_s_legacy_file_is_read_at_1_1_0_without_a_version_finding() {
    const VERSION_FINDINGS: &[&str] = &[
        "animation_controller/ill_formatted_missing_format_version",
        "block_culling/missing_object_malformed_format_version",
        "block_culling/missing_object_missing_format_version",
        "block_client/version_invalid",
        "block_client/version_not_given",
        "biome_client/no_valid_version",
        "core/format_version_required",
        "core/malformed_format_version",
        "core/malformed_format_version_worded",
        "core/missing_format_version",
        "core/missing_format_version_worded",
        "core/no_format_version_field",
        "core/no_valid_version",
        "core/version_not_given_legacy_fields",
        "core/version_not_processable",
        "core/version_not_readable",
        "ddui/malformed_version",
        "deferred_settings/malformed_version",
        "deferred_settings/member_count_without_version",
        "dialogue/no_format_version_malformed_format_version",
        "dialogue/no_format_version_missing_format_version",
        "fog/invalid_version",
        "geometry/version_not_valid",
        "item/version_not_readable",
        "jigsaw/bad_format_version_string",
        "recipe/missing_version_tag",
        "render_controller/required_child",
        "texture_set/set_bad_version",
    ];
    let loaded = vanilla_legacy();
    let found = loaded.found();
    assert_eq!(
        loaded.block("stone").version().effective.to_string(),
        "1.1.0"
    );
    assert_eq!(
        loaded
            .block("stone")
            .version()
            .written
            .map(|v| v.to_string())
            .as_deref(),
        Some("1.1.0")
    );
    // The version is given, as an array: no version warnings, hence no legacy-name finding,
    // and no legacy-name warning below the gates.
    assert!(
        found.iter().all(|f| !VERSION_FINDINGS.contains(&f.code)),
        "{:#?}",
        tally(&found)
    );
    for kind in [Kind::UnsupportedVersion, Kind::Deprecated] {
        assert!(
            loaded.registry().diagnostics().all(|f| f.kind() != kind),
            "{kind:?}"
        );
    }
}

#[test]
fn vanilla_s_legacy_file_splits_its_legacy_names() {
    let loaded = vanilla_legacy();
    // `wool` → `white_wool: "wool:0"` … `black_wool: "wool:15"`.
    assert_eq!(loaded.textures("white_wool"), six("wool:0"));
    assert_eq!(loaded.textures("black_wool"), six("wool:15"));
    assert!(loaded.get("wool").is_none());
    assert_eq!(loaded.registry().len(), 607);
}

#[test]
fn vanilla_s_legacy_file_has_only_the_findings_of_its_own_quirks() {
    let found = vanilla_legacy().found();
    assert!(found.iter().all(|f| f.severity < E), "{:#?}", tally(&found));
    // The typo `sounds` of `coral_block`, `lava_cauldron` dropped, and the two mushroom blocks
    // feeding the stem.
    assert_eq!(
        tally(&found),
        [
            (("core/ignored_member", "info".to_owned()), 2),
            (("core/shadowed_definition", "info".to_owned()), 2),
        ]
        .into_iter()
        .collect()
    );
}
