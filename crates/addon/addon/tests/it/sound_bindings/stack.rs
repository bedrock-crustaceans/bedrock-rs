//! The `sounds.json` of a pack stack: a copy over another, the `base` chains across copies and
//! the copies that cannot be read.

use bedrock_addon::diagnostic::{Kind, Severity};

use super::common::{
    BINDINGS, Findable, copies, describe, expect_clean, expect_none, expect_one, found, json,
    pack_of,
};

const ENTITY_TABLES: &str = r#"{"entity_sounds": {"defaults": {"events": {"ambient": "d"}},
        "entities": {"pig": {"events": {"ambient": "p"}}}},
    "interactive_sounds": {"entity_sounds": {"entities": {"cow": {"events": {"step": {"default": "s"}}}}}}}"#;

const CAT_WITH_KEY: &str = r#"{"entity_sounds": {"entities": {"cat": {"events": {"ambient": "a"},
    "variants": {"key": "'x'", "map": {"x": {"events": {"ambient": "b"}}}}}}}}"#;

const MAP_ONLY_OVERLAY: &str = r#"{"entity_sounds": {"entities": {"cat": {"variants": {"map": {"y": {"events": {"ambient": "c"}}}}}}}}"#;

/// A copy whose `copper_chest` names a base `copper` it does not define.
const COPY: &str = r#"{"block_sounds": {"copper_chest": {"base": "copper"}, "loop": {"base": "loop"},
    "known": {"base": "stone"}, "stone": {"events": {"hit": "hit.stone"}}}}"#;

#[test]
fn a_stack_reports_a_base_no_copy_defines() {
    let stack = copies(BINDINGS, &[COPY]);
    assert_eq!(
        found(stack.sound_bindings(), "sound_bindings/unknown_base").len(),
        1
    );
}

#[test]
fn a_lower_pack_defines_the_base_a_copy_names() {
    let lower = r#"{"block_sounds": {"copper": {"events": {"hit": "hit.copper"}}}}"#;
    let stack = copies(BINDINGS, &[lower, COPY]);
    assert!(
        stack
            .sound_bindings()
            .findings()
            .iter()
            .all(|d| d.code.kind() != Kind::UnresolvedReference)
    );
    assert_eq!(
        stack
            .sound_bindings()
            .block_sound("copper_chest", "hit")
            .unwrap()
            .sound,
        "hit.copper"
    );
}

#[test]
fn an_overlay_without_entity_sounds_leaves_the_entity_table() {
    // Inferred from vanilla's data: twelve retail vanilla slices ship a
    // `sounds.json` without `entity_sounds`, one of them `{}`, and the game keeps its entity
    // sounds. A copy without the member inserts nothing.
    for overlay in [
        r#"{ "block_sounds": { "x": { "events": { "break": "dig.stone" } } } }"#,
        "{}",
    ] {
        let stack = copies(BINDINGS, &[ENTITY_TABLES, overlay]);
        let sounds = stack.sound_bindings();
        let bindings = sounds;
        assert_eq!(
            bindings.entity_sounds.entities["pig"].sounds.events["ambient"].sound,
            "p"
        );
        assert_eq!(bindings.entity_sounds.defaults.events["ambient"].sound, "d");
        assert_eq!(bindings.interactive_sounds.entity_sounds.entities.len(), 1);
        expect_none(sounds, "core/sound_bindings_table_cleared");
        assert_eq!(sounds.diagnostics().count(), 0, "{:#?}", describe(sounds));
        // Nothing the copy did not write reaches the merged document.
        let merged = bindings.json().as_object().unwrap();
        let entities = merged
            .get("entity_sounds")
            .unwrap()
            .as_object()
            .unwrap()
            .get("entities")
            .unwrap();
        assert!(entities.is_object());
    }
}

/// The shape the section describes: it is there, its `entities` is not.
#[test]
fn an_overlay_with_entity_sounds_but_no_entities_clears_the_table() {
    let stack = copies(
        BINDINGS,
        &[
            ENTITY_TABLES,
            r#"{ "entity_sounds": { "defaults": { "events": { "ambient": "d2" } } } }"#,
        ],
    );
    let sounds = stack.sound_bindings();
    assert!(sounds.entity_sounds.entities.is_empty());
    assert_eq!(sounds.entity_sounds.defaults.events["ambient"].sound, "d2");
    // The interactive table the loader reads is untouched.
    assert_eq!(sounds.interactive_sounds.entity_sounds.entities.len(), 1);
    let merged = sounds.json().as_object().unwrap();
    assert!(
        merged
            .get("entity_sounds")
            .unwrap()
            .as_object()
            .unwrap()
            .get("entities")
            .unwrap()
            .is_null()
    );
}

#[test]
fn the_clearing_of_the_entity_table_is_noted_at_the_overlay_s_pack() {
    let stack = copies(
        BINDINGS,
        &[
            ENTITY_TABLES,
            r#"{ "entity_sounds": { "defaults": { "events": { "ambient": "d2" } } } }"#,
        ],
    );
    let sounds = stack.sound_bindings();
    expect_one(
        sounds,
        "core/sound_bindings_table_cleared",
        Severity::Info,
        "entity_sounds/entities",
    );
    assert_eq!(
        pack_of(found(sounds, "core/sound_bindings_table_cleared")[0]),
        Some(0)
    );
    assert_eq!(sounds.diagnostics().count(), 1, "{:#?}", describe(sounds));
}

#[test]
fn an_entity_sounds_section_that_is_no_object_clears_the_table_too() {
    let stack = copies(BINDINGS, &[ENTITY_TABLES, r#"{ "entity_sounds": 5 }"#]);
    assert!(stack.sound_bindings().entity_sounds.entities.is_empty());
    expect_one(
        stack.sound_bindings(),
        "core/sound_bindings_table_cleared",
        Severity::Info,
        "entity_sounds/entities",
    );
}

#[test]
fn the_interactive_section_is_made_only_where_the_copy_has_it() {
    // The transform's second, inert insertion follows the same rule.
    let stack = copies(
        BINDINGS,
        &[r#"{"interactive_sounds": {"block_sounds": {}}, "block_sounds": {}}"#],
    );
    let merged = stack.sound_bindings().json().clone();
    assert_eq!(
        merged,
        json(
            r#"{"interactive_sounds": {"block_sounds": {}, "entities": null}, "block_sounds": {}}"#
        )
    );
}

#[test]
fn an_overlay_with_its_own_entities_clears_nothing() {
    let base = r#"{"entity_sounds": {"entities": {"pig": {"events": {"ambient": "p"}}}}}"#;
    let stack = copies(
        BINDINGS,
        &[
            base,
            r#"{"entity_sounds": {"entities": {"cow": {"events": {}}}}}"#,
        ],
    );
    expect_none(stack.sound_bindings(), "core/sound_bindings_table_cleared");
    assert_eq!(stack.sound_bindings().entity_sounds.entities.len(), 2);
}

#[test]
fn an_overlay_over_a_table_of_its_own_kind_clears_nothing() {
    let stack = copies(
        BINDINGS,
        &[r#"{"block_sounds": {}}"#, r#"{"block_sounds": {}}"#],
    );
    expect_none(stack.sound_bindings(), "core/sound_bindings_table_cleared");
}

#[test]
fn the_lowest_copy_has_nothing_below_it_to_clear() {
    expect_none(
        copies(BINDINGS, &[r#"{"block_sounds": {}}"#]).sound_bindings(),
        "core/sound_bindings_table_cleared",
    );
}

#[test]
fn an_overlay_with_a_map_only_clears_the_key() {
    let stack = copies(BINDINGS, &[CAT_WITH_KEY, MAP_ONLY_OVERLAY]);
    let sounds = stack.sound_bindings();
    let variants = sounds.entity_sounds.entities["cat"]
        .variants
        .as_ref()
        .unwrap();
    assert!(variants.key.is_none());
    assert_eq!(variants.map.len(), 2);
    expect_one(
        sounds,
        "sound_bindings/expected_key",
        Severity::Error,
        "Expected \"key\" expression for entity with sound variants",
    );
    expect_one(
        sounds,
        "core/sound_bindings_table_cleared",
        Severity::Info,
        "entity_sounds/entities/cat/variants/key",
    );
}

#[test]
fn an_overlay_with_its_own_key_clears_no_key() {
    let keyed = r#"{"entity_sounds": {"entities": {"cat": {"variants": {"key": "'y'", "map": {"y": {"events": {}}}}}}}}"#;
    expect_none(
        copies(BINDINGS, &[CAT_WITH_KEY, keyed]).sound_bindings(),
        "core/sound_bindings_table_cleared",
    );
}

#[test]
fn an_overlay_with_a_map_over_an_entity_without_a_key_clears_no_key() {
    let plain = r#"{"entity_sounds": {"entities": {"cat": {"events": {}}}}}"#;
    expect_none(
        copies(BINDINGS, &[plain, MAP_ONLY_OVERLAY]).sound_bindings(),
        "core/sound_bindings_table_cleared",
    );
}

#[test]
fn an_unparsable_bindings_base_names_its_path() {
    let stack = copies(BINDINGS, &["nope", "{}"]);
    expect_one(
        stack.sound_bindings(),
        "core/stack_top_unparsable",
        Severity::Error,
        "Could not parse file at the top of the stack: sounds.json.",
    );
}

#[test]
fn no_file_in_the_stack_is_an_empty_document_without_findings() {
    let stack = copies("textures/readme.txt", &["x"]);
    let sounds = stack.sound_bindings();
    expect_clean(sounds);
    assert!(sounds.block_sounds.is_empty());
}
