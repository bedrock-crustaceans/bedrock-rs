//! The client sound definitions of a pack stack: merging the copies, the legacy overlays and the
//! copies that cannot be read.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::document::Content;
use bedrock_addon::families::sound_definitions_client::SoundDefinitions;
use bedrock_addon::id::SoundEventName;
use bedrock_addon::load::LoadContext;

use bedrock_addon::storage::PackPath;

use super::common::{
    DEFINITIONS, ZOMBIE, copies, definition, describe, expect_clean, expect_none, expect_one,
    found, json, pack_of,
};

const ZOMBIE_SOUNDS_OVERLAY: &str = r#"{"format_version": "1.20.20", "sound_definitions": { "mob.zombie.say": { "sounds": ["my/zombie"] } } }"#;

const LEGACY_ZOMBIE_OVERLAY: &str = r#"{ "mob.zombie.say": { "sounds": ["my/zombie"] } }"#;

const LEGACY_CATEGORY_OVERLAY: &str = r#"{ "mob.zombie.say": { "category": "hostile" } }"#;

const WITHOUT_SECTION: &str = r#"{"format_version": "1.16.0", "mine": {"sounds": ["a"]}}"#;

/// A `sounds` list nested far past the depth limit of the JSON reader.
fn too_deep() -> String {
    let deep = format!("{}{}", "[".repeat(200_000), "]".repeat(200_000));
    format!(
        r#"{{"format_version": "1.20.20", "sound_definitions": {{"x": {{"sounds": {deep}}}}}}}"#
    )
}

#[test]
fn the_merge_is_field_wise() {
    let stack = copies(DEFINITIONS, &[ZOMBIE, ZOMBIE_SOUNDS_OVERLAY]);
    let sounds = stack.sound_definitions_client();
    let zombie = definition(sounds, "mob.zombie.say");
    assert_eq!(zombie.category, "hostile");
    assert_eq!((zombie.min_distance, zombie.max_distance), (2.0, 16.0));
    assert_eq!(zombie.subtitle, "subtitles.entity.zombie.ambient");
    let names: Vec<&str> = zombie.sounds.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["my/zombie"]);
    expect_clean(sounds);
}

#[test]
fn a_definition_belongs_to_the_pack_that_wrote_it_last() {
    let stack = copies(DEFINITIONS, &[ZOMBIE, ZOMBIE_SOUNDS_OVERLAY]);
    let origin = stack
        .sound_definitions_client()
        .origin(&SoundEventName::parse("mob.zombie.say"))
        .unwrap();
    assert_eq!(origin.pack.index(), Some(0));
}

#[test]
fn both_copies_of_a_definition_are_layers() {
    let stack = copies(DEFINITIONS, &[ZOMBIE, ZOMBIE_SOUNDS_OVERLAY]);
    let sounds = stack.sound_definitions_client();
    assert_eq!(sounds.layers().len(), 2);
    assert_eq!(sounds.layers()[1].json, json(ZOMBIE));
}

#[test]
fn a_legacy_overlay_writes_its_definition_with_null_distances() {
    let stack = copies(DEFINITIONS, &[ZOMBIE, LEGACY_ZOMBIE_OVERLAY]);
    assert_eq!(
        *stack.sound_definitions_client().json(),
        json(
            r#"{"format_version": "1.26.50", "sound_definitions": {"mob.zombie.say": {
                "category": "hostile", "max_distance": null, "min_distance": null,
                "subtitle": "subtitles.entity.zombie.ambient", "sounds": ["my/zombie"],
                "__use_legacy_max_distance": "true"}}}"#
        )
    );
}

#[test]
fn a_legacy_overlay_resets_the_distances_of_the_definition_below() {
    let stack = copies(DEFINITIONS, &[ZOMBIE, LEGACY_ZOMBIE_OVERLAY]);
    let zombie = definition(stack.sound_definitions_client(), "mob.zombie.say");
    assert_eq!((zombie.min_distance, zombie.max_distance), (0.0, 0.0));
    assert!(zombie.use_legacy_max_distance);
}

#[test]
fn a_legacy_overlay_s_distance_reset_is_noted_at_its_pack() {
    let stack = copies(DEFINITIONS, &[ZOMBIE, LEGACY_ZOMBIE_OVERLAY]);
    let sounds = stack.sound_definitions_client();
    expect_one(
        sounds,
        "core/distance_reset_by_legacy_overlay",
        Severity::Info,
        "mob.zombie.say",
    );
    let reset = found(sounds, "core/distance_reset_by_legacy_overlay")[0];
    assert_eq!(pack_of(reset), Some(0), "the overlay's pack");
    assert_eq!(sounds.diagnostics().count(), 1, "{:#?}", describe(sounds));
}

#[test]
fn a_distance_reset_needs_a_number_below() {
    let base = r#"{"format_version": "1.20.20", "sound_definitions": {"x": {"sounds": ["a"]}}}"#;
    let stack = copies(DEFINITIONS, &[base, r#"{ "x": { "sounds": ["b"] } }"#]);
    expect_none(
        stack.sound_definitions_client(),
        "core/distance_reset_by_legacy_overlay",
    );
}

#[test]
fn a_1_20_20_overlay_resets_no_distance() {
    let stack = copies(
        DEFINITIONS,
        &[
            ZOMBIE,
            r#"{"format_version": "1.20.20", "sound_definitions": {"mob.zombie.say": {"sounds": ["b"]}}}"#,
        ],
    );
    expect_none(
        stack.sound_definitions_client(),
        "core/distance_reset_by_legacy_overlay",
    );
}

#[test]
fn a_minimum_distance_alone_below_is_enough_for_a_reset() {
    let stack = copies(
        DEFINITIONS,
        &[
            r#"{"format_version": "1.20.20", "sound_definitions": {"x": {"min_distance": 1.0}}}"#,
            r#"{"format_version": "1.14.0", "sound_definitions": {"x": {}}}"#,
        ],
    );
    expect_one(
        stack.sound_definitions_client(),
        "core/distance_reset_by_legacy_overlay",
        Severity::Info,
        "x",
    );
}

#[test]
fn an_overlay_that_writes_its_own_float_distances_resets_nothing() {
    let stack = copies(
        DEFINITIONS,
        &[
            r#"{"format_version": "1.20.20", "sound_definitions": {"x": {"min_distance": 1.0}}}"#,
            r#"{"format_version": "1.14.0", "sound_definitions": {"x": {"min_distance": 3.0, "max_distance": 4.0}}}"#,
        ],
    );
    expect_none(
        stack.sound_definitions_client(),
        "core/distance_reset_by_legacy_overlay",
    );
}

#[test]
fn a_null_member_overwrites_the_member_below() {
    let stack = copies(
        DEFINITIONS,
        &[
            ZOMBIE,
            r#"{"format_version": "1.20.20", "sound_definitions": { "mob.zombie.say": { "subtitle": null } } }"#,
        ],
    );
    let sounds = stack.sound_definitions_client();
    assert_eq!(definition(sounds, "mob.zombie.say").subtitle, "");
    assert_eq!(definition(sounds, "mob.zombie.say").sounds.len(), 3);
    expect_clean(sounds);
}

#[test]
fn an_unparsable_top_copy_loads_nothing_and_says_so() {
    // The game goes on with the partial result of its reader; this crate loads nothing.
    let stack = copies(DEFINITIONS, &["{ not json", ZOMBIE]);
    let sounds = stack.sound_definitions_client();
    assert!(sounds.sound_definitions.is_empty());
    assert!(sounds.layers().is_empty());
    expect_one(
        sounds,
        "core/stack_top_unparsable",
        Severity::Error,
        "Could not parse file at the top of the stack: sounds/sound_definitions.json.",
    );
    assert_eq!(
        pack_of(found(sounds, "core/stack_top_unparsable")[0]),
        Some(1)
    );
    assert_eq!(sounds.diagnostics().count(), 1);
}

/// The merge and the readers recurse with the document: the depth check bounds them.
#[test]
fn a_file_nested_past_the_depth_limit_is_no_json_at_the_top_of_the_stack() {
    let stack = copies(DEFINITIONS, &[&too_deep()]);
    let sounds = stack.sound_definitions_client();
    assert!(sounds.sound_definitions.is_empty());
    expect_one(
        sounds,
        "core/stack_top_unparsable",
        Severity::Error,
        "Could not parse file at the top of the stack",
    );
}

#[test]
fn a_file_nested_past_the_depth_limit_is_skipped_as_an_overlay() {
    let stack = copies(DEFINITIONS, &[ZOMBIE, &too_deep()]);
    assert_eq!(stack.sound_definitions_client().sound_definitions.len(), 1);
    expect_one(
        stack.sound_definitions_client(),
        "core/syntax",
        Severity::Info,
        "",
    );
}

#[test]
fn an_unparsable_overlay_is_skipped_and_named() {
    // The game skips it silently; this crate notes it, naming the pack.
    let stack = copies(DEFINITIONS, &[ZOMBIE, "{ not json"]);
    let sounds = stack.sound_definitions_client();
    assert_eq!(definition(sounds, "mob.zombie.say").sounds.len(), 3);
    assert_eq!(sounds.layers().len(), 1);
    let skipped = found(sounds, "core/syntax");
    assert_eq!(skipped.len(), 1);
    assert_eq!(skipped[0].severity, Severity::Info);
    assert_eq!(pack_of(skipped[0]), Some(0));
    assert!(!skipped[0].to_string().contains("top of the stack"));
}

#[test]
fn a_versioned_copy_without_the_section_clears_every_definition_below() {
    let stack = copies(DEFINITIONS, &[ZOMBIE, WITHOUT_SECTION]);
    let sounds = stack.sound_definitions_client();
    assert_eq!(
        *sounds.json(),
        json(
            r#"{"format_version": "1.26.50", "sound_definitions": null, "mine": {"sounds": ["a"]}}"#
        )
    );
    assert!(sounds.sound_definitions.is_empty());
}

/// Vanilla's two error lines; the document loads, so they are warnings.
#[test]
fn a_versioned_copy_without_the_section_reports_the_two_errors_of_the_game() {
    let stack = copies(DEFINITIONS, &[ZOMBIE, WITHOUT_SECTION]);
    let sounds = stack.sound_definitions_client();
    expect_one(
        sounds,
        "sound_definitions_client/not_a_list",
        Severity::Error,
        "sound definition field isn't a list of sound definitions!",
    );
    expect_one(
        sounds,
        "sound_definitions_client/section_malformed",
        Severity::Error,
        "sound_definitions section is malformed",
    );
}

#[test]
fn a_versioned_copy_without_the_section_notes_the_clearing_at_its_pack() {
    let stack = copies(DEFINITIONS, &[ZOMBIE, WITHOUT_SECTION]);
    let sounds = stack.sound_definitions_client();
    expect_one(sounds, "core/sound_definitions_cleared", Severity::Info, "");
    assert_eq!(
        pack_of(found(sounds, "core/sound_definitions_cleared")[0]),
        Some(0)
    );
}

#[test]
fn the_definitions_a_versioned_copy_without_the_section_has_at_the_root_are_unread_members() {
    let stack = copies(DEFINITIONS, &[ZOMBIE, WITHOUT_SECTION]);
    expect_one(
        stack.sound_definitions_client(),
        "core/unrecognized_field",
        Severity::Info,
        "mine",
    );
}

#[test]
fn a_1_16_0_copy_without_definitions_clears_nothing_when_nothing_is_below() {
    let stack = copies(DEFINITIONS, &[r#"{"format_version": "1.16.0"}"#]);
    let sounds = stack.sound_definitions_client();
    expect_none(sounds, "core/sound_definitions_cleared");
    expect_one(
        sounds,
        "sound_definitions_client/not_a_list",
        Severity::Error,
        "isn't a list of sound definitions!",
    );
}

#[test]
fn a_lower_copy_without_definitions_has_nothing_to_clear() {
    let empty = r#"{"format_version": "1.20.20", "sound_definitions": {}}"#;
    let stack = copies(DEFINITIONS, &[empty, r#"{"format_version": "1.16.0"}"#]);
    expect_none(
        stack.sound_definitions_client(),
        "core/sound_definitions_cleared",
    );
}

/// At 1.20.20 only the 1.26.50 step runs. It reads the section with the non-const `operator[]`,
/// which inserts it as `null`; that `null` merges over the lower copy as the clearing of a
/// versioned copy does. The step logs nothing; the merged root's read says the section is
/// malformed, and the crate tells the clearing.
#[test]
fn a_1_20_20_copy_without_definitions_clears_what_is_below() {
    let stack = copies(DEFINITIONS, &[ZOMBIE, r#"{"format_version": "1.20.20"}"#]);
    let sounds = stack.sound_definitions_client();
    assert_eq!(
        *sounds.json(),
        json(r#"{"format_version": "1.26.50", "sound_definitions": null}"#)
    );
    assert!(sounds.sound_definitions.is_empty());
    expect_one(sounds, "core/sound_definitions_cleared", Severity::Info, "");
    expect_one(
        sounds,
        "sound_definitions_client/section_malformed",
        Severity::Error,
        "sound_definitions section is malformed",
    );
    assert_eq!(sounds.diagnostics().count(), 2, "{:#?}", describe(sounds));
}

#[test]
fn a_1_20_20_copy_without_definitions_over_nothing_clears_nothing() {
    let stack = copies(DEFINITIONS, &[r#"{"format_version": "1.20.20"}"#]);
    let sounds = stack.sound_definitions_client();
    expect_none(sounds, "core/sound_definitions_cleared");
    expect_one(
        sounds,
        "sound_definitions_client/section_malformed",
        Severity::Error,
        "sound_definitions section is malformed",
    );
}

#[test]
fn a_legacy_overlay_writes_null_sounds_over_the_definition_below() {
    let stack = copies(DEFINITIONS, &[ZOMBIE, LEGACY_CATEGORY_OVERLAY]);
    let sounds = stack.sound_definitions_client();
    let merged = &sounds.json();
    let zombie_json = merged
        .as_object()
        .unwrap()
        .get("sound_definitions")
        .unwrap()
        .as_object()
        .unwrap()
        .get("mob.zombie.say")
        .unwrap()
        .as_object()
        .unwrap();
    assert!(zombie_json.get("sounds").unwrap().is_null());
    assert!(zombie_json.get("min_distance").unwrap().is_null());
    assert!(zombie_json.get("max_distance").unwrap().is_null());
    assert_eq!(
        zombie_json.get("__use_legacy_max_distance"),
        Some(&json("\"true\""))
    );
    assert!(definition(sounds, "mob.zombie.say").sounds.is_empty());
}

#[test]
fn a_legacy_overlay_s_clearing_of_the_sounds_is_noted_at_its_pack() {
    let stack = copies(DEFINITIONS, &[ZOMBIE, LEGACY_CATEGORY_OVERLAY]);
    let sounds = stack.sound_definitions_client();
    expect_one(
        sounds,
        "core/sounds_cleared_by_legacy_overlay",
        Severity::Info,
        "mob.zombie.say",
    );
    assert_eq!(
        pack_of(found(sounds, "core/sounds_cleared_by_legacy_overlay")[0]),
        Some(0)
    );
}

#[test]
fn a_legacy_overlay_that_writes_sounds_clears_none() {
    let stack = copies(
        DEFINITIONS,
        &[ZOMBIE, r#"{ "mob.zombie.say": { "sounds": ["a"] } }"#],
    );
    expect_none(
        stack.sound_definitions_client(),
        "core/sounds_cleared_by_legacy_overlay",
    );
}

#[test]
fn a_legacy_overlay_clears_no_sounds_of_a_definition_that_was_not_below() {
    let stack = copies(
        DEFINITIONS,
        &[ZOMBIE, r#"{ "other": { "category": "hostile" } }"#],
    );
    expect_none(
        stack.sound_definitions_client(),
        "core/sounds_cleared_by_legacy_overlay",
    );
}

#[test]
fn a_1_14_0_overlay_inserts_no_sounds_and_clears_none() {
    let stack = copies(
        DEFINITIONS,
        &[
            ZOMBIE,
            r#"{"format_version": "1.14.0", "sound_definitions": {"mob.zombie.say": {"category": "hostile"}}}"#,
        ],
    );
    expect_none(
        stack.sound_definitions_client(),
        "core/sounds_cleared_by_legacy_overlay",
    );
    assert_eq!(
        definition(stack.sound_definitions_client(), "mob.zombie.say")
            .sounds
            .len(),
        3
    );
}

#[test]
fn no_file_in_the_stack_is_an_empty_document_without_findings() {
    let stack = copies("textures/readme.txt", &["x"]);
    let sounds = stack.sound_definitions_client();
    expect_clean(sounds);
    assert!(sounds.sound_definitions.is_empty());
}

fn path(text: &str) -> PackPath {
    PackPath::new(text).unwrap()
}

/// What a copy writes merges over a lower pack's copy as the copy it was read from: the client
/// merges the copies as JSON, so a member written that was absent, or an object written as an
/// array, would change the stack.
#[test]
fn a_written_copy_merges_over_a_lower_pack_as_the_copy_it_was_read_from() {
    const LOWER: &str = r#"{"format_version": "1.26.50", "sound_definitions": {"x": {"category": "neutral", "min_distance": 2.0, "max_distance": 16.0, "sounds": {"a": {"name": "a", "volume": 0.5}}}, "y": {"category": "ui", "sounds": ["b"]}}}"#;
    for upper in [
        r#"{"format_version": "1.26.50", "sound_definitions": {"x": {"max_distance": 8.0}}}"#,
        r#"{"format_version": "1.26.50", "sound_definitions": {"x": {"sounds": {"b": "c"}}}}"#,
        r#"{"format_version": "1.26.50", "sound_definitions": {"x": {"sounds": ["c", {"name": "d", "stream": true}]}}}"#,
        r#"{"format_version": "1.26.50", "sound_definitions": {"y": {"min_distance": 0, "subtitle": "", "sounds": []}}}"#,
        r#"{"format_version": "1.26.50", "sound_definitions": {"x": {"odd": 1, "min_distance": 1e39}, "z": 5}, "top": true}"#,
        r#"{"sound_definitions": {"x": {"sounds": [{"name": "e", "pitch": 2}]}}}"#,
        "[]",
        "{}",
    ] {
        let cx = LoadContext::detached();
        let written = SoundDefinitions::parse(&path(DEFINITIONS), upper.as_bytes(), &cx)
            .expect("the copy loads")
            .to_json()
            .expect("written");
        let read = copies(DEFINITIONS, &[LOWER, upper]);
        let rewritten = copies(DEFINITIONS, &[LOWER, &written]);
        assert_eq!(
            read.sound_definitions_client().value(),
            rewritten.sound_definitions_client().value(),
            "{upper} written as {written}"
        );
    }
}
