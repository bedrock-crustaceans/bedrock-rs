//! Reading one `splashes.json`: its members, the conditional entries and what a client's
//! requirements select.

use bedrock_addon_core::document::Placed;
use bedrock_addon_family_splashes::{SplashClient, Splashes};
use bedrock_addon_test_support::json;

use super::common::{client_with, parse, pool_of};

#[test]
fn a_can_merge_that_is_no_boolean_does_not_merge() {
    for written in ["1", "null", "[true]", "{}", "1.0", "\"true\""] {
        let doc = parse(&format!(r#"{{ "canMerge": {written}, "splashes": [] }}"#));
        assert!(!doc.merges(), "{written}");
    }
}

#[test]
fn a_boolean_can_merge_says_whether_the_copy_merges() {
    assert!(!parse(r#"{ "canMerge": false }"#).merges());
    assert!(parse(r#"{ "canMerge": true }"#).merges());
}

#[test]
fn a_conditional_entry_without_requires_is_never_used() {
    let doc = parse(
        r#"{ "conditional": [{ "splashes": ["x"] }, 4, { "requires": [] , "splashes": ["y"] }] }"#,
    );
    assert_eq!(pool_of(&doc, &SplashClient::default()), [] as [&str; 0]);
}

#[test]
fn a_conditional_that_is_no_array_is_ignored() {
    let doc =
        parse(r#"{ "splashes": ["a"], "conditional": { "requires": {}, "splashes": ["x"] } }"#);
    assert_eq!(pool_of(&doc, &SplashClient::default()), ["a"]);
}

/// A requirement object whose categories are empty or of the wrong kind holds.
fn treatment_entry() -> bedrock_addon_core::document::Document<Splashes> {
    parse(
        r#"{ "conditional": [{ "requires": { "platforms": [], "stores": 5, "treatments": [1, "t"] },
                               "splashes": ["x"] }] }"#,
    )
}

#[test]
fn a_treatment_requirement_fails_for_a_client_without_that_treatment() {
    let doc = treatment_entry();
    let requires = doc.conditional_entries()[0]
        .requirements()
        .expect("an object");
    assert!(
        !requires.passes(&SplashClient::default()),
        "the linter has no treatment"
    );
}

#[test]
fn a_treatment_requirement_passes_for_a_client_with_that_treatment() {
    let doc = treatment_entry();
    let requires = doc.conditional_entries()[0]
        .requirements()
        .expect("an object");
    let tagged = SplashClient {
        treatments: vec!["t".to_owned()],
        ..SplashClient::default()
    };
    assert!(requires.passes(&tagged));
}

#[test]
fn each_requirement_category_asks_its_own_list() {
    let doc = treatment_entry();
    let requires = doc.conditional_entries()[0]
        .requirements()
        .expect("an object");
    let other = SplashClient {
        treatments: vec!["u".to_owned()],
        platforms: vec!["t".to_owned()],
        stores: vec!["t".to_owned()],
        ..SplashClient::default()
    };
    assert!(!requires.passes(&other));
}

#[test]
fn a_conditional_entry_adds_its_splashes_for_a_client_that_passes() {
    let tagged = SplashClient {
        treatments: vec!["t".to_owned()],
        ..SplashClient::default()
    };
    assert_eq!(pool_of(&treatment_entry(), &tagged), ["x"]);
}

const CATEGORIES: [&str; 3] = ["platforms", "stores", "treatments"];

fn entry_requiring(
    member: &str,
    written: &str,
) -> bedrock_addon_core::document::Document<Splashes> {
    parse(&format!(
        r#"{{ "conditional": [{{ "requires": {{ "{member}": {written} }}, "splashes": ["x"] }}] }}"#
    ))
}

#[test]
fn a_category_passes_when_any_of_its_strings_matches() {
    for member in CATEGORIES {
        let doc = entry_requiring(member, r#"["q", "p"]"#);
        let requires = doc.conditional_entries()[0].requirements().unwrap();
        assert!(requires.passes(&client_with(member)), "{member}");
        assert!(!requires.passes(&SplashClient::default()), "{member}");
    }
}

#[test]
fn a_category_of_only_non_strings_fails_for_every_client() {
    for member in CATEGORIES {
        let doc = entry_requiring(member, "[1, true]");
        let requires = doc.conditional_entries()[0].requirements().unwrap();
        assert!(!requires.passes(&client_with(member)), "{member}");
    }
}

#[test]
fn a_category_that_is_null_a_non_array_or_empty_holds() {
    for member in CATEGORIES {
        for written in ["null", "\"p\"", "[]", "{}"] {
            let doc = entry_requiring(member, written);
            let requires = doc.conditional_entries()[0].requirements().unwrap();
            assert!(
                requires.passes(&SplashClient::default()),
                "{member}: {written}"
            );
        }
    }
}

#[test]
fn non_strings_are_converted_to_text() {
    let doc = parse(r#"{ "splashes": ["a", 3, true, null, {}] }"#);
    assert_eq!(doc.texts(), ["a", "", "true", "", ""]);
}

#[test]
fn a_conditional_entry_s_non_strings_are_converted_to_text() {
    let doc = parse(r#"{ "conditional": [{ "requires": {}, "splashes": [false, "x"] }] }"#);
    assert_eq!(doc.conditional_entries()[0].texts(), ["false", "x"]);
}

#[test]
fn a_splashes_object_is_iterated_by_key_as_the_game_does() {
    let doc = parse(r#"{ "splashes": { "b": "second", "a": "first" } }"#);
    assert_eq!(doc.texts(), ["first", "second"]);
}

#[test]
fn a_splashes_scalar_gives_no_splash() {
    let doc = parse(r#"{ "splashes": "one" }"#);
    assert_eq!(doc.texts(), [] as [&str; 0]);
}

#[test]
fn a_root_that_is_no_object_is_an_empty_copy_that_keeps_the_root() {
    for root in ["3", "\"a\"", "null", "true"] {
        let doc = parse(root);
        let kept = Splashes {
            written: Some(json(root)).into(),
            ..Splashes::default()
        };
        assert_eq!(doc.value(), &kept, "{root}");
        assert_eq!(*doc.written, kept.written.0, "{root}");
    }
}

#[test]
fn unknown_members_are_kept() {
    let doc = parse(r#"{ "note": 1, "splashes": ["a"] }"#);
    assert_eq!(doc.extra.get("note"), Some(&json("1")));
}

#[test]
fn a_member_named_extra_is_an_unknown_member() {
    let doc = parse(r#"{ "extra": 5, "splashes": ["a"] }"#);
    assert_eq!(doc.extra.get("extra"), Some(&json("5")));
    assert_eq!(doc.texts(), ["a"]);
}

#[test]
fn a_member_written_twice_keeps_its_last_value() {
    let doc = parse(r#"{ "splashes": ["a"], "canMerge": true, "splashes": ["b"], "canMerge": 0 }"#);
    assert_eq!(doc.texts(), ["b"]);
    assert!(!doc.merges());
}

#[test]
fn splashes_are_placed_at_the_pack_root() {
    assert_eq!(Splashes::default().default_path().as_str(), "splashes.json");
}
