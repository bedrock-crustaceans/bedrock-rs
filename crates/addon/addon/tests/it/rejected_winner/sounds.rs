//! The sound definitions of both sides: the resource pack's `sounds/sound_definitions.json`,
//! whose copies are merged, and the behaviour pack's, where the lowest pack wins.

use bedrock_addon::diagnostic::{Diagnostic, Severity};
use bedrock_addon::families::sound_definitions_server::SoundDuration;
use bedrock_addon::id::SoundEventName;

use super::common::{beta_behavior_copies, reported, resource_copies};

// ---- sounds: sounds/sound_definitions.json ----
//
// The copies are deep-merged, so a definition is refused only in the merged document. Two
// kinds, which behave differently.
//
// A definition that is no object: ours reports a definition that is still not an object in
// the merged document, at every version, and skips the definition. The top pack's value
// replaces the lower object in the merge, so the name is taken: no definition.
//
// A copy that is no JSON is skipped with a syntax information naming the pack (ours; vanilla:
// silent). Present behaviour: fallback (the merge of the lower copies stands). Neither kind is
// reported at error level.

const DEFINITIONS: &str = "sounds/sound_definitions.json";

/// A 1.20.20 file whose definition `x` is the JSON `definition`.
fn sounds(definition: &str) -> String {
    format!(r#"{{"format_version": "1.20.20", "sound_definitions": {{"x": {definition}}}}}"#)
}

/// A 1.20.20 file whose definition `x` plays the one sound `name`.
fn plays(name: &str) -> String {
    sounds(&format!(r#"{{"sounds": ["sounds/{name}"]}}"#))
}

#[test]
fn sounds_two_packs_a_top_definition_that_is_no_object_takes_the_name() {
    let stack = resource_copies(DEFINITIONS, &[&sounds(r#""no object""#), &plays("l")]);
    let sounds = stack.sound_definitions_client();
    assert!(sounds.get("x").is_none());
    assert!(sounds.sound_definitions.is_empty());
    let malformed: Vec<&Diagnostic> = sounds
        .diagnostics()
        .filter(|f| f.code.id() == "sound_definitions_client/malformed_sound")
        .collect();
    assert_eq!(malformed.len(), 1, "{malformed:#?}");
    // at information in the merged read
    assert_eq!(malformed[0].severity, Severity::Info);
    // In the pack whose value is no object, at its file.
    reported(
        sounds.diagnostics(),
        "sound_definitions_client/malformed_sound",
        Severity::Info,
        0,
        DEFINITIONS,
    );
    assert!(sounds.diagnostics().all(|f| f.severity < Severity::Error));
}

#[test]
fn sounds_three_packs_a_top_definition_that_is_no_object_takes_the_name() {
    let stack = resource_copies(
        DEFINITIONS,
        &[&sounds(r#""no object""#), &plays("m"), &plays("l")],
    );
    let sounds = stack.sound_definitions_client();
    assert!(sounds.get("x").is_none());
    assert!(sounds.sound_definitions.is_empty());
    let malformed: Vec<&Diagnostic> = sounds
        .diagnostics()
        .filter(|f| f.code.id() == "sound_definitions_client/malformed_sound")
        .collect();
    assert_eq!(malformed.len(), 1, "{malformed:#?}");
    // at information in the merged read
    assert_eq!(malformed[0].severity, Severity::Info);
    // In the pack whose value is no object, at its file.
    reported(
        sounds.diagnostics(),
        "sound_definitions_client/malformed_sound",
        Severity::Info,
        0,
        DEFINITIONS,
    );
    assert!(sounds.diagnostics().all(|f| f.severity < Severity::Error));
}

#[test]
fn sounds_two_packs_a_top_copy_that_is_no_json_leaves_the_lower_definition_effective() {
    let stack = resource_copies(DEFINITIONS, &["{ not json", &plays("l")]);
    let sounds = stack.sound_definitions_client();
    let x = sounds.get("x").unwrap();
    assert_eq!(x.sounds.len(), 1);
    assert_eq!(x.sounds[0].name, "sounds/l");
    reported(
        sounds.diagnostics(),
        "core/syntax",
        Severity::Info, // a copy that is no JSON, ours
        0,
        DEFINITIONS,
    );
    assert!(sounds.diagnostics().all(|f| f.severity < Severity::Error));
}

#[test]
fn sounds_three_packs_a_top_copy_that_is_no_json_leaves_the_middle_definition_effective() {
    let stack = resource_copies(DEFINITIONS, &["{ not json", &plays("m"), &plays("l")]);
    let sounds = stack.sound_definitions_client();
    let x = sounds.get("x").unwrap();
    // Arrays replace in the merge: the middle pack's list, whole.
    assert_eq!(x.sounds.len(), 1);
    assert_eq!(x.sounds[0].name, "sounds/m");
    reported(
        sounds.diagnostics(),
        "core/syntax",
        Severity::Info, // a copy that is no JSON, ours
        0,
        DEFINITIONS,
    );
    assert!(sounds.diagnostics().all(|f| f.severity < Severity::Error));
}

// ---- sound metadata: the behaviour pack's sounds/sound_definitions.json ----
//
// The LOWEST pack wins here: the definition from the lowest-priority pack that defines a name
// is kept, and every higher-priority pack's definition of the same name is dropped. So the
// refused winner is the bottom pack's. What a refused bottom file does to the packs above it
// is not defined by the game; ours rejects the whole file for an unknown member, a type error
// or a constraint failure. Present behaviour: fallback, upwards: the next pack above
// the refused one wins.

const METADATA: &str = "sounds/sound_definitions.json";

/// A beta file whose `demo:click` lasts `seconds` of game time.
fn click(seconds: u32) -> String {
    format!(
        r#"{{"format_version": "1.26.60", "minecraft:server_sound_definitions": [{{"sound_event_name": "demo:click", "duration_info": {{"mode": "game_time", "seconds": {seconds}}}}}]}}"#
    )
}

/// A beta file whose `demo:click` has a member the schema does not know: the file is refused.
const REFUSED_CLICK: &str = r#"{"format_version": "1.26.60", "minecraft:server_sound_definitions": [{"sound_event_name": "demo:click", "volume": 1.0}]}"#;

#[test]
fn sound_definitions_server_two_packs_a_refused_bottom_file_leaves_the_upper_definition_effective()
{
    let stack = beta_behavior_copies(METADATA, &[&click(1), REFUSED_CLICK]);
    let registry = stack.sound_definitions_server();
    let click = registry.get(&SoundEventName::parse("demo:click")).unwrap();
    assert_eq!(click.origin().pack.index(), Some(0));
    assert_eq!(click.duration(), Some(SoundDuration::Ticks(20)));
    assert_eq!(registry.rejected().len(), 1);
    reported(
        registry.diagnostics(),
        "core/unrecognized_field",
        Severity::Error,
        1,
        METADATA,
    );
}

#[test]
fn sound_definitions_server_three_packs_a_refused_bottom_file_leaves_the_middle_definition_effective()
 {
    let stack = beta_behavior_copies(METADATA, &[&click(1), &click(2), REFUSED_CLICK]);
    let registry = stack.sound_definitions_server();
    let click = registry.get(&SoundEventName::parse("demo:click")).unwrap();
    assert_eq!(click.origin().pack.index(), Some(1));
    assert_eq!(click.duration(), Some(SoundDuration::Ticks(40)));
    assert_eq!(registry.rejected().len(), 1);
    reported(
        registry.diagnostics(),
        "core/unrecognized_field",
        Severity::Error,
        2,
        METADATA,
    );
}
