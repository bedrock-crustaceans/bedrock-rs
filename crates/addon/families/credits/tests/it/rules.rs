//! The findings of the game's own checks of the credits file, and of the starter seeds.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_credits::check_starter_seeds;

use super::common::{parse, texts};

/// The game's nine checks are `handleAssert`s of a developer build (`CreditsRenderer`'s file,
/// section, discipline and title-group parsers), no content-log line: they are informations of
/// ours with the game's texts.
#[test]
fn a_root_that_is_no_array_is_an_information() {
    assert_eq!(
        texts(&parse("{}")),
        [(
            "credits/root_not_array",
            Severity::Info,
            "The root must be an array".to_owned()
        )]
    );
}

#[test]
fn the_shape_checks_carry_the_game_s_texts() {
    let doc = parse(
        r#"[ {}, 3,
             { "section": "s", "disciplines": 5 },
             { "section": true, "disciplines": [ {}, { "discipline": "d", "titles": {} },
               { "titles": [ null, { "title": "t", "names": "n" }, { "title": 1, "names": ["a", 2, false] } ] } ] } ]"#,
    );
    let found: Vec<(String, String)> = doc
        .diagnostics()
        .iter()
        .map(|d| (d.location.json_path.to_string(), d.code.to_string()))
        .collect();
    let want = [
        ("0", "The section data should not be empty"),
        ("1", "The section data should not be empty"),
        ("2/disciplines", "\"disciplines\" must be an array"),
        ("3/disciplines/0", "The discipline data should not be empty"),
        ("3/disciplines/1/titles", "\"titles\" must be an array"),
        (
            "3/disciplines/2/titles/0",
            "The title object should not be empty",
        ),
        (
            "3/disciplines/2/titles/1/names",
            "\"names\" must be an array",
        ),
    ];
    assert_eq!(
        found,
        want.map(|(at, text)| (at.to_owned(), text.to_owned()))
    );
}

#[test]
fn every_shape_check_is_an_information() {
    let doc = parse(
        r#"[ {}, 3,
             { "section": "s", "disciplines": 5 },
             { "section": true, "disciplines": [ {}, { "discipline": "d", "titles": {} },
               { "titles": [ null, { "title": "t", "names": "n" }, { "title": 1, "names": ["a", 2, false] } ] } ] } ]"#,
    );
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.severity == Severity::Info)
    );
}

/// A blank line a client picks fails `LevelSettings::parseSeedString` and logs no line; it meets
/// only the developer assert "Failed to parse the starter seed from file": ours is an
/// information.
#[test]
fn a_blank_starter_seed_is_an_information_at_its_line() {
    let found = check_starter_seeds(b"123\r\nabc\r\n\r\n-5");
    let found: Vec<_> = found
        .iter()
        .map(|d| (d.code.id(), d.severity, d.location.json_path.to_string()))
        .collect();
    assert_eq!(
        found,
        [("core/invalid_value", Severity::Info, "2".to_owned())]
    );
}

#[test]
fn a_final_line_break_adds_no_starter_seed() {
    assert_eq!(check_starter_seeds(b"1\n2\n").len(), 0);
}

#[test]
fn a_line_of_whitespace_is_a_blank_starter_seed() {
    assert_eq!(check_starter_seeds(b"1\n \t\n2\n\n").len(), 2);
}

#[test]
fn an_empty_starter_seeds_file_is_one_blank_seed() {
    assert_eq!(check_starter_seeds(b"").len(), 1);
}
