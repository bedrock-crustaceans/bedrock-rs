//! Writing `sounds/music_definitions.json` back: the text pinned in `write.pins` for every
//! fixture of the file, for probes of each member and for edits of the typed value
//! (`bedrock_addon_test_support::written_pins`), and what a file writes back of what it read.

use bedrock_addon_core::document::{Content, Placed};
use bedrock_addon_core::id::MusicDefinitionId;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_music_definitions::{MusicDefinition, MusicDefinitions};
use bedrock_addon_json::{EncodeError, JsonPath, Value};

use bedrock_addon_test_support::json::strict as json;
use bedrock_addon_test_support::written_pins::{
    assert_as_pinned, edited, fixtures, render, written,
};

const PATH: &str = "sounds/music_definitions.json";

const GAME: &str = r#"{"game": {"event_name": "music.game", "min_delay": 60, "max_delay": 180}}"#;

/// Documents that reach every member of a definition and of the root.
const PROBES: &[&str] = &[
    GAME,
    r#"{"menu": {"event_name": "music.menu", "min_delay": 0.5, "max_delay": 1e2, "play_in_order": true, "override_interruptible": [{"name": "hostile"}, {"name": "ui", "note": 1}, 3, {}], "replace": false, "odd": null}}"#,
    r#"{"game": {"max_delay": 2, "odd": 1, "event_name": "e", "min_delay": 1}}"#,
    r#"{"game": {"event_name": 5, "min_delay": "3", "max_delay": [1], "play_in_order": 1, "override_interruptible": "x", "replace": "yes"}}"#,
    r#"{"game": {"event_name": null, "min_delay": null, "play_in_order": null, "override_interruptible": null, "replace": null}}"#,
    r#"{"game": {"event_name": "", "min_delay": 0, "max_delay": 0.0, "play_in_order": false, "override_interruptible": []}}"#,
    r#"{"format_version": "1.0.0", "": {"event_name": "x"}, "game": {}, "menu": 5, "end": [], "replace": true}"#,
    r#"{"game": {"min_delay": 0.1, "max_delay": 16, "event_name": "aé"}, "nether": {"min_delay": -0.0, "max_delay": 1.5e3}}"#,
    r#"{"game": {"min_delay": 3.4e38, "max_delay": 1.7976931348623157e308}}"#,
    r#"{"game": {"override_interruptible": {"b": {"name": "y"}, "a": {"name": "x"}}}}"#,
    r#"{"game": {"min_delay": 1, "min_delay": 2}} // a comment"#,
    "{}",
    "[]",
    "5",
    "{",
];

#[test]
fn music_is_written_as_pinned() {
    let mut cases: Vec<(String, String)> = Vec::new();
    // `bedrock_addon`'s fixtures, then the family's own (its pack fragment of the determinism
    // stack).
    let addon = concat!(env!("CARGO_MANIFEST_DIR"), "/../../addon");
    let roots = [addon, env!("CARGO_MANIFEST_DIR")];
    for (name, text) in roots.into_iter().flat_map(|root| fixtures(root, PATH)) {
        cases.push((name, written::<MusicDefinitions>(PATH, &text)));
    }
    for probe in PROBES {
        cases.push((
            (*probe).to_owned(),
            written::<MusicDefinitions>(PATH, probe),
        ));
    }
    let game = MusicDefinitionId::parse("game");
    cases.push((
        "GAME, min_delay set to 5 and event_name to \"music.edited\"".to_owned(),
        edited::<MusicDefinitions>(PATH, GAME, |music| {
            let definition = music.definitions.get_mut(&game).expect("game");
            definition.min_delay = 5.0;
            definition.event_name = "music.edited".to_owned();
        }),
    ));
    cases.push((
        "GAME, a definition menu added and game removed".to_owned(),
        edited::<MusicDefinitions>(PATH, GAME, |music| {
            let mut menu = MusicDefinition::default();
            menu.event_name = "music.menu".to_owned();
            menu.play_in_order = true;
            music
                .definitions
                .insert(MusicDefinitionId::parse("menu"), menu);
            music.definitions.shift_remove(&game);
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

const FILE: &str = r#"{"game": {"event_name": "music.game", "min_delay": 60, "max_delay": 180.5, "replace": false, "odd": null}, "format_version": "1.0.0"}"#;

#[test]
fn music_writes_back_what_it_reads() {
    let music: MusicDefinitions = round_trips("sounds/music_definitions.json", FILE);
    assert_eq!(*music.json(), json(FILE));
}

#[test]
fn the_default_path_of_the_music_definitions_is_their_file() {
    let music = MusicDefinitions::from_json(json(FILE));
    assert_eq!(
        music.default_path().as_str(),
        "sounds/music_definitions.json"
    );
}

#[test]
fn from_json_reads_the_music_definitions_as_the_parse_does() {
    let music: MusicDefinitions = round_trips("sounds/music_definitions.json", FILE);
    assert_eq!(MusicDefinitions::from_json(json(FILE)), music);
}

#[test]
fn a_single_music_file_keeps_the_json_it_read() {
    let cx = LoadContext::detached();
    let music = r#"{"game": {"min_delay": 1}, "replace": true, "": {}}"#;
    let document = MusicDefinitions::parse(
        &path("sounds/music_definitions.json"),
        music.as_bytes(),
        &cx,
    )
    .unwrap();
    assert_eq!(*document.json(), json(music));
}

/// Both read as infinity through the f32 the client reads; the write gives the largest
/// double, which the client's float cast makes infinity again.
const OVERFLOWING: &str =
    r#"{"game": {"min_delay": 1e39, "max_delay": 1e999}, "nether": {"min_delay": -1e39}}"#;

#[test]
fn a_delay_beyond_f32_is_read_as_infinity() {
    let music: MusicDefinitions = round_trips("sounds/music_definitions.json", OVERFLOWING);
    let game = music.get("game").unwrap();
    assert_eq!(game.min_delay, f32::INFINITY);
    assert_eq!(game.max_delay, f32::INFINITY);
}

#[test]
fn a_delay_beyond_f32_is_written_as_the_largest_double() {
    let music: MusicDefinitions = round_trips("sounds/music_definitions.json", OVERFLOWING);
    let written = music.to_json().unwrap();
    assert!(
        written.contains("\"min_delay\": 1.7976931348623157e308"),
        "{written}"
    );
    assert!(
        written.contains("\"min_delay\": -1.7976931348623157e308"),
        "{written}"
    );
}

#[test]
fn a_delay_no_json_holds_is_refused_at_its_member() {
    let mut music = MusicDefinitions::from_json(json(r#"{"game": {"min_delay": 1}}"#));
    music.definitions[0].max_delay = f32::NAN;
    let error = music.to_json().unwrap_err();
    assert!(
        matches!(&error, EncodeError::NotRepresentable { at, .. } if *at == JsonPath::of_keys(["game", "max_delay"])),
        "{error:?}"
    );
}

/// The value read from `text`, written: the text it writes, read back as JSON.
fn written_json(text: &str) -> Value {
    let cx = LoadContext::detached();
    let document =
        MusicDefinitions::parse(&path("sounds/music_definitions.json"), text.as_bytes(), &cx)
            .expect("the file loads");
    json(&document.to_json().expect("written"))
}

/// The merge recurses into an object and replaces an array whole: an object written as an
/// array would replace a lower pack's entries it merged into before.
const OBJECT_FORM: &str =
    r#"{"game": {"override_interruptible": {"b": {"name": "y"}, "a": {"name": "x"}}}}"#;

#[test]
fn an_override_interruptible_given_as_an_object_is_read_in_member_order() {
    let music: MusicDefinitions = round_trips("sounds/music_definitions.json", OBJECT_FORM);
    assert_eq!(
        music.get("game").unwrap().override_interruptible,
        ["x", "y"]
    );
}

#[test]
fn an_override_interruptible_given_as_an_object_is_written_as_an_object() {
    assert_eq!(written_json(OBJECT_FORM), json(OBJECT_FORM));
}

#[test]
fn a_root_that_is_no_object_is_written_as_written() {
    for text in ["[]", "[{\"game\": {}}]", "5", "\"music\"", "true"] {
        assert_eq!(written_json(text), json(text), "{text}");
    }
}
