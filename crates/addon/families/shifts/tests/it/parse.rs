//! Reading a shifts document on its own: its members and the input that is refused.

use super::common::*;

#[test]
fn the_games_minimum_version_document_reads() {
    let document = loads(SEASONS);
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        lines(document.diagnostics())
    );
    let [seasons] = document.collections.as_slice() else {
        panic!("one collection: {:#?}", document.value());
    };
    assert_eq!(seasons.collection, "test:seasons");
    assert_eq!(seasons.steps, ["summer", "fall", "winter", "spring"]);
}

#[test]
fn collections_read_in_file_order() {
    let text = file(&format!(
        "{}, {}",
        entry("mypack:seasons", &["summer", "fall", "winter", "spring"]),
        entry("mypack:school", &["freshman", "sophomore"]),
    ));
    let names: Vec<String> = loads(&text)
        .collections
        .iter()
        .map(|c| c.collection.clone())
        .collect();
    assert_eq!(names, ["mypack:seasons", "mypack:school"]);
}

/// The game's `EmptyCollectionsArray`: nothing registered and no failure.
#[test]
fn an_empty_collections_array_reads() {
    let document = loads(&file(""));
    assert!(document.collections.is_empty());
    assert!(document.diagnostics().is_empty());
}

/// The server has no minimum count of steps: the client's "at least two steps" check runs on
/// materials, which no pack file creates in this build.
#[test]
fn a_collection_without_steps_reads() {
    let document = loads(&file(&entry("a:b", &[])));
    assert!(document.collections[0].steps.is_empty());
}

/// The slice is read with the strict mask of the other cereal families, so an unknown member
/// fails the file. No game test feeds the loader one.
#[test]
fn an_unknown_member_is_refused() {
    let text = file(r#"{"collection": "a:b", "steps": [], "extra": 1}"#);
    one_error(&rejected(&text), "core/unrecognized_field");
}

/// The slice reads its scalars strictly: a number is no step and no collection name.
#[test]
fn a_member_of_another_json_type_is_refused() {
    for entry in [
        r#"{"collection": "a:b", "steps": [1]}"#,
        r#"{"collection": 7, "steps": []}"#,
        r#"{"collection": "a:b", "steps": [null]}"#,
    ] {
        one_error(&rejected(&file(entry)), "core/invalid_type");
    }
}
