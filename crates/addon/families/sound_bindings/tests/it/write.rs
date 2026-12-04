//! Writing `sounds.json` back: the text pinned in `write.pins` for every fixture of the file,
//! for probes of each table and for edits of the typed value
//! (`bedrock_addon_test_support::written_pins`), and what a file writes back of what its
//! author wrote.

use bedrock_addon_core::document::{Content, Placed};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_sound_bindings::SoundBindings;
use bedrock_addon_json::Value;

use bedrock_addon_test_support::json::strict as json;
use bedrock_addon_test_support::written_pins::{
    assert_as_pinned, edited, fixtures, render, written,
};

const PATH: &str = "sounds.json";

const STONE: &str = r#"{"block_sounds": {"stone": {"volume": 1, "pitch": [0.8, 1.2], "events": {"break": "dig.stone", "Hit": {"sound": "hit.stone", "volume": "[0.5, 1]", "sounds": 1}}}, "slab": {"base": "stone"}}}"#;

/// Documents that reach every table and every range form.
const PROBES: &[&str] = &[
    STONE,
    r#"{"individual_event_sounds": {"events": {"ambient.cave": "a", "not_an_event": "b", "hurt": {"sound": "c", "pitch": {"min": 0.5, "max": 0.25}, "x": 1}}, "volume": 0.5}}"#,
    r#"{"individual_named_sounds": {"sounds": {"b": "y", "a": {"sound": "x", "volume": true}}, "pitch": [2, 1]}}"#,
    r#"{"entity_sounds": {"defaults": {"events": {"ambient": "mob.pig.say"}, "volume": 0.5}, "entities": {"cat": {"events": {"hurt": 5}, "variants": {"key": "query.is_baby ? 'b' : 'a'", "map": {"b": {"events": {"ambient": "c"}}}}}}}}"#,
    r#"{"entity_sounds": {"entities": {"cat": {"__molang_version": 4, "events": {}, "variants": {"key": "'a'", "map": {"a": {"events": {}}}}}}}}"#,
    r#"{"interactive_sounds": {"block_sounds": {"stone": {"events": {"fall": {"default": "x"}}}}, "entity_sounds": {"defaults": {"events": {"step": {"default": "s", "stone": {"sound": "t", "pitch": 1.5}}}}, "entities": {"pig": {"events": {}}}}}}"#,
    r#"{"block_sounds": {"a": {"base": "b"}, "b": {"base": "a"}, "c": {"base": "nope"}, "d": 5}, "stray": [1, 2]}"#,
    r#"{"block_sounds": {"stone": {"events": {"break": {"sound": "x", "volume": [], "pitch": null}}}}, "entity_sounds": 5, "interactive_sounds": []}"#,
    "{}",
    "[]",
    "{",
];

#[test]
fn sound_bindings_is_written_as_pinned() {
    let mut cases: Vec<(String, String)> = Vec::new();
    // `bedrock_addon`'s fixtures, then the family's own (its pack fragment of the determinism
    // stack).
    let addon = concat!(env!("CARGO_MANIFEST_DIR"), "/../../addon");
    let roots = [addon, env!("CARGO_MANIFEST_DIR")];
    for (name, text) in roots
        .into_iter()
        .flat_map(|root| fixtures(root, &format!("/{PATH}")))
    {
        cases.push((name, written::<SoundBindings>(PATH, &text)));
    }
    for probe in PROBES {
        cases.push(((*probe).to_owned(), written::<SoundBindings>(PATH, probe)));
    }
    cases.push((
        "STONE, the break sound renamed to \"dig.edited\" and stone's base set to \"slab\""
            .to_owned(),
        edited::<SoundBindings>(PATH, STONE, |sounds| {
            let stone = sounds.block_sounds.get_mut("stone").expect("stone");
            stone.base = "slab".to_owned();
            stone.sounds.events.get_mut("break").expect("break").sound = "dig.edited".to_owned();
        }),
    ));
    assert_as_pinned(env!("CARGO_MANIFEST_DIR"), "it/write.pins", &render(&cases));
}

fn path(text: &str) -> PackPath {
    PackPath::new(text).unwrap()
}

/// Parse, write, parse: equal values, and the second write is the first byte for byte.
#[track_caller]
fn round_trips<T: Content + PartialEq + std::fmt::Debug>(at: &str, text: &str) -> T {
    let cx = LoadContext::detached();
    let first = T::parse(&path(at), text.as_bytes(), &cx).expect("the file loads");
    let written = first.to_json().unwrap();
    let second = T::parse(&path(at), written.as_bytes(), &cx).expect("the rewrite loads");
    assert_eq!(first.value(), second.value());
    assert_eq!(second.to_json().unwrap(), written);
    first.into_value()
}

/// A file the per-pack transform touches in three places: `entity_sounds` without `entities`,
/// an interactive section without `entities`, and nothing else.
const TRANSFORMED: &str = r#"{"block_sounds": {"stone": {"events": {"break": {"sound": "dig.stone", "volume": [0.5, 1], "extra": 1}}, "pitch": 1}},
    "entity_sounds": {"defaults": {"events": {"ambient": "mob.pig.say"}}},
    "interactive_sounds": {"block_sounds": {}}, "unknown": [1, 2]}"#;

#[test]
fn bindings_write_back_what_they_read() {
    let bindings: SoundBindings = round_trips("sounds.json", TRANSFORMED);
    assert_eq!(*bindings.json(), json(TRANSFORMED));
}

#[test]
fn from_json_reads_the_bindings_as_the_parse_does() {
    let bindings: SoundBindings = round_trips("sounds.json", TRANSFORMED);
    assert_eq!(SoundBindings::from_json(json(TRANSFORMED)), bindings);
}

#[test]
fn the_default_path_of_the_bindings_is_sounds_json() {
    let bindings = SoundBindings::from_json(json(TRANSFORMED));
    assert_eq!(bindings.default_path().as_str(), "sounds.json");
}

/// The per-pack transform is the merge's input and the typed read's; none of what it inserts
/// is the author's text.
const AUTHORED: &[&str] = &[
    r#"{"entity_sounds": {"defaults": {"events": {}}}}"#,
    r#"{"entity_sounds": {"entities": {"cat": {"events": {}, "variants": {"key": "'a'", "map": {"a": {"events": {}}}}}}}}"#,
    r#"{"entity_sounds": {"entities": {"cat": {"events": {}, "variants": {"map": {}}}}}}"#,
    r#"{"interactive_sounds": {"block_sounds": {}}}"#,
    r#"{"entity_sounds": {"entities": {"cat": {"__molang_version": 4, "events": {}, "variants": {"key": "'a'", "map": {"a": {"events": {}}}}}}}}"#,
];

#[test]
fn a_single_sound_bindings_keeps_the_json_its_author_wrote() {
    let cx = LoadContext::detached();
    for text in AUTHORED {
        let document = SoundBindings::parse(&path("sounds.json"), text.as_bytes(), &cx)
            .expect("the file loads");
        assert_eq!(*document.json(), json(text), "{text}");
    }
}

#[test]
fn a_single_sound_bindings_is_written_as_its_author_wrote_it() {
    let cx = LoadContext::detached();
    for text in AUTHORED {
        let document = SoundBindings::parse(&path("sounds.json"), text.as_bytes(), &cx)
            .expect("the file loads");
        let written: Value =
            bedrock_addon_json::from_str_jsonc(&document.to_json().unwrap()).unwrap();
        assert_eq!(written, json(text), "{text}");
    }
}

/// The typed read is the transformed copy's: the pack's version on a keyed entity, over the
/// author's.
#[test]
fn the_typed_read_stamps_the_pack_s_molang_version_over_the_author_s() {
    let cx = LoadContext::detached();
    let keyed = AUTHORED[4];
    let document = SoundBindings::parse(&path("sounds.json"), keyed.as_bytes(), &cx).unwrap();
    assert_eq!(
        document.entity_sounds.entities["cat"].molang_version,
        Some(i32::from(cx.molang_version.0))
    );
    assert_ne!(cx.molang_version.0, 4);
}
