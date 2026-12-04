//! The Molang of `sounds.json` out of a stack: the version a variant key is stamped with, and
//! whether the keys are compiled.

use bedrock_addon::diagnostic::{Kind, Severity};
use bedrock_addon::load::LoadOptions;

use super::common::{
    BINDINGS, Findable, copies, describe, expect_clean, expect_none, expect_one, found, json,
    versioned,
};

#[test]
fn the_variant_key_keeps_the_supplying_pack_s_molang_version() {
    let cat = r#"{"entity_sounds": {"entities": {"cat": {"events": {"ambient": "a"},
        "variants": {"key": "'x'", "map": {"x": {"events": {"ambient": "b"}}}}}}}}"#;
    let over = r#"{"entity_sounds": {"entities": {"cat": {"events": {"ambient": "c"}}}}}"#;
    let stack = versioned(
        &[(Some("[1, 16, 0]"), cat), (Some("[1, 21, 100]"), over)],
        LoadOptions::default(),
    );
    let sounds = stack.sound_bindings();
    let entry = &sounds.entity_sounds.entities["cat"];
    assert_eq!(entry.sounds.events["ambient"].sound, "c");
    assert_eq!(
        entry.molang_version,
        Some(0),
        "p0's version, not the top pack's 13"
    );
    let merged = sounds.json();
    let cat_json = merged
        .as_object()
        .unwrap()
        .get("entity_sounds")
        .unwrap()
        .as_object()
        .unwrap()
        .get("entities")
        .unwrap()
        .as_object()
        .unwrap()
        .get("cat")
        .unwrap()
        .as_object()
        .unwrap();
    assert_eq!(cat_json.get("__molang_version"), Some(&json("0")));
    expect_none(sounds, "core/sound_bindings_table_cleared");
}

#[test]
fn the_transform_overwrites_an_author_written_molang_version() {
    let text = r#"{"entity_sounds": {"entities": {"cat": {"__molang_version": 4, "events": {},
        "variants": {"key": "'x'", "map": {"x": {"events": {}}}}}}}}"#;
    let stack = versioned(&[(Some("[1, 21, 100]"), text)], LoadOptions::default());
    assert_eq!(
        stack.sound_bindings().entity_sounds.entities["cat"].molang_version,
        Some(13)
    );
}

#[test]
fn an_interactive_variant_key_gets_no_injected_version() {
    let text = r#"{"interactive_sounds": {"entity_sounds": {"entities": {
        "x": {"events": {}, "variants": {"key": "'a'", "map": {"a": {"events": {"step": {"default": "s"}}}}}},
        "y": {"__molang_version": 9, "variants": {"key": "'a'", "map": {"a": {}}}}}}}}"#;
    let stack = versioned(&[(Some("[1, 21, 100]"), text)], LoadOptions::default());
    let sounds = stack.sound_bindings();
    let entities = &sounds.interactive_sounds.entity_sounds.entities;
    assert_eq!(entities["x"].molang_version, None);
    assert_eq!(entities["y"].molang_version, Some(9));
    assert_eq!(
        entities["x"].variants.as_ref().unwrap().map["a"].events["step"]["default"].sound,
        "s"
    );
    // The information this crate adds, for the entry without a written version only.
    let infos: Vec<String> = found(sounds, "core/invalid_value")
        .iter()
        .filter(|d| d.severity == Severity::Info)
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(
        infos,
        ["interactive_sounds/entity_sounds/entities/x/variants"]
    );
    assert!(
        sounds
            .findings()
            .iter()
            .all(|d| d.code.kind() != Kind::MissingRequired),
        "no missing required field in {:#?}",
        describe(sounds)
    );
}

#[test]
fn without_the_compile_check_the_keys_are_counted_once() {
    let text = r#"{"entity_sounds": {"entities": {
        "a": {"events": {}, "variants": {"key": "1 +", "map": {"v": {"events": {}}}}},
        "b": {"events": {}, "variants": {"key": "'v'", "map": {"v": {"events": {}}}}},
        "c": {"events": {}}}}}"#;
    // `LoadOptions::default()` carries no compile check, with or without the feature.
    let stack = copies(BINDINGS, &[text]);
    let sounds = stack.sound_bindings();
    expect_one(sounds, "core/molang_not_checked", Severity::Info, "");
    assert_eq!(
        found(sounds, "core/molang_not_checked")[0]
            .code
            .args_of(&bedrock_addon::diagnostic::codes::MOLANG_NOT_CHECKED),
        Some(&["2".to_owned()][..])
    );
    expect_none(sounds, "core/invalid_molang");
}

#[test]
fn no_variant_key_is_no_note_that_molang_was_not_checked() {
    let stack = copies(
        BINDINGS,
        &[r#"{"entity_sounds": {"entities": {"c": {"events": {}}}}}"#],
    );
    expect_clean(stack.sound_bindings());
}

#[cfg(feature = "molang")]
mod checked {
    use std::sync::Arc;

    use bedrock_addon::diagnostic::Severity;
    use bedrock_addon::load::LoadOptions;
    use bedrock_addon::molang::MolangCheck;

    use super::super::common::{describe, expect_none, found, versioned};

    fn checked() -> LoadOptions {
        LoadOptions {
            molang: Some(Arc::new(MolangCheck::new())),
            ..LoadOptions::default()
        }
    }

    fn entity(name: &str, key: &str) -> String {
        format!(
            r#""{name}": {{"events": {{}}, "variants": {{"key": "{key}", "map": {{"v": {{"events": {{}}}}}}}}}}"#
        )
    }

    /// Three keys that compile against the client's catalogue and one that does not.
    fn keys_text() -> String {
        format!(
            r#"{{"entity_sounds": {{"entities": {{{}, {}, {}, {}}}}}}}"#,
            entity(
                "a",
                "query.is_baby ? 'baby' : query.property('minecraft:sound_variant')"
            ),
            entity("b", "query.is_on_screen ? 'near' : 'far'"),
            entity("c", "query.distance_from_camera > 8 ? 'far' : 'near'"),
            entity("d", "1 +"),
        )
    }

    #[test]
    fn a_variant_key_that_does_not_compile_is_reported_at_its_member() {
        let stack = versioned(&[(Some("[1, 21, 100]"), &keys_text())], checked());
        let sounds = stack.sound_bindings();
        let invalid = found(sounds, "core/invalid_molang");
        assert!(!invalid.is_empty(), "{:#?}", describe(sounds));
        for finding in &invalid {
            assert_eq!(
                finding.location.json_path.to_string(),
                "entity_sounds/entities/d/variants/key"
            );
        }
        assert_eq!(
            sounds.diagnostics().count(),
            invalid.len(),
            "{:#?}",
            describe(sounds)
        );
    }

    /// The parser's lines are content-log errors and the file loads: kept errors.
    #[test]
    fn a_variant_key_that_does_not_compile_is_a_kept_error() {
        let stack = versioned(&[(Some("[1, 21, 100]"), &keys_text())], checked());
        let sounds = stack.sound_bindings();
        let invalid = found(sounds, "core/invalid_molang");
        assert!(
            invalid
                .iter()
                .any(|d| d.severity == Severity::Error && d.kept),
            "{:#?}",
            describe(sounds)
        );
        assert!(invalid.iter().all(|d| !d.rejects()));
        expect_none(sounds, "core/molang_lint");
    }

    #[test]
    fn an_entity_whose_variant_key_does_not_compile_is_kept_with_its_key_and_map() {
        let stack = versioned(&[(Some("[1, 21, 100]"), &keys_text())], checked());
        let d = &stack.sound_bindings().entity_sounds.entities["d"];
        let variants = d.variants.as_ref().unwrap();
        assert_eq!(variants.key.as_ref().unwrap().as_str(), "1 +");
        assert_eq!(variants.map.len(), 1);
    }

    const INTERACTIVE_KEYS: &str = r#"{"interactive_sounds": {"entity_sounds": {"entities": {
            "old": {"variants": {"key": "query.is_baby ? 'a' : 'b'", "map": {"a": {}}}},
            "new": {"__molang_version": 13, "variants": {"key": "query.is_baby ? 'a' : 'b'", "map": {"a": {}}}}}}}}"#;

    /// The key of an entry without `__molang_version` is a version-0 source.
    #[test]
    fn an_interactive_key_without_a_version_compiles_at_version_zero() {
        let stack = versioned(&[(Some("[1, 21, 100]"), INTERACTIVE_KEYS)], checked());
        let keys = &stack
            .sound_bindings()
            .interactive_sounds
            .entity_sounds
            .entities;
        assert_eq!(
            keys["old"]
                .variants
                .as_ref()
                .unwrap()
                .key
                .as_ref()
                .unwrap()
                .raw_version()
                .map(|v| v.0),
            Some(0)
        );
    }

    /// The author's version is taken as written.
    #[test]
    fn an_interactive_key_compiles_at_the_author_s_version() {
        let stack = versioned(&[(Some("[1, 21, 100]"), INTERACTIVE_KEYS)], checked());
        let keys = &stack
            .sound_bindings()
            .interactive_sounds
            .entity_sounds
            .entities;
        assert_eq!(
            keys["new"]
                .variants
                .as_ref()
                .unwrap()
                .key
                .as_ref()
                .unwrap()
                .raw_version()
                .map(|v| v.0),
            Some(13)
        );
    }

    #[test]
    fn a_checked_load_notes_no_unchecked_molang() {
        let stack = versioned(&[(Some("[1, 21, 100]"), INTERACTIVE_KEYS)], checked());
        expect_none(stack.sound_bindings(), "core/molang_not_checked");
    }
}
