//! A member of the wrong JSON type. The game's strict schema fails it ("unknown child schema
//! option type"); a coercing read would take `"3"` as 3 and `5` as `"5"`, so the members are
//! read by the strict scalar rules the client entity and attachable read them by.

use bedrock_addon_shared_visual::{Scripts, SpawnEgg};

use crate::common::*;

/// The strict read of `json` as a `T`: whether it gave a value, and the code and path of each
/// finding.
fn strict<T: bedrock_addon_core::schema::FromJson>(json: &str) -> (bool, Vec<(String, String)>) {
    use bedrock_addon_core::diagnostic::Diagnostics;
    use bedrock_addon_core::read::{Node, Profile, Read};
    use bedrock_addon_json::JsonPath;
    use bedrock_addon_json::parse::{Options, parse};
    let parsed = parse(json, Options::default()).unwrap();
    let mut d = Diagnostics::default();
    let value = {
        let reading = bedrock_addon_core::versioning::Reading::OWN.strict();
        let mut read = Read::new(reading, &mut d).profile(Profile::FIRST_FAILURE);
        bedrock_addon_core::schema::read_document::<T>(
            &Node::parsed(&parsed, JsonPath::new()),
            &mut read,
        )
    };
    let found = d
        .iter()
        .map(|f| (f.code.id().to_owned(), f.location.json_path.to_string()))
        .collect();
    (value.is_some(), found)
}

/// Requires the strict read of `json` as a `T` to be refused with one wrong type, at `at`.
#[track_caller]
fn refused_as_the_wrong_type_at<T: bedrock_addon_core::schema::FromJson>(json: &str, at: &str) {
    let (read, found) = strict::<T>(json);
    assert!(!read, "{json} is read");
    assert_eq!(
        found,
        [("core/invalid_type".to_owned(), at.to_owned())],
        "{json}"
    );
}

#[test]
fn a_spawn_egg_member_of_the_wrong_json_type_is_refused() {
    for (json, at) in [
        (r#"{ "texture_index": "3" }"#, "texture_index"),
        (r#"{ "texture_index": 3.5 }"#, "texture_index"),
        (r#"{ "base_color": 5 }"#, "base_color"),
        (r#"{ "texture": 5 }"#, "texture"),
    ] {
        refused_as_the_wrong_type_at::<SpawnEgg>(json, at);
    }
}

#[test]
fn a_scripts_member_of_the_wrong_json_type_is_refused() {
    for (json, at) in [
        (r#"{ "initialize": [5] }"#, "initialize/0"),
        (r#"{ "pre_animation": [true] }"#, "pre_animation/0"),
        (
            r#"{ "variables": { "variable.a": 1 } }"#,
            "variables/variable.a",
        ),
    ] {
        refused_as_the_wrong_type_at::<Scripts>(json, at);
    }
}

/// The description members the resolver merges (`VisualSlots`).
#[test]
fn a_description_member_of_the_wrong_json_type_is_refused() {
    for (json, at) in [
        (
            r#"{ "identifier": "demo:ghost", "queryable_geometry": 5 }"#,
            "queryable_geometry",
        ),
        (
            r#"{ "identifier": "demo:ghost", "enable_attachables": "true" }"#,
            "enable_attachables",
        ),
        (
            r#"{ "identifier": "demo:ghost", "held_item_ignores_lighting": 1 }"#,
            "held_item_ignores_lighting",
        ),
        (
            r#"{ "identifier": "demo:ghost", "hide_armor": "false" }"#,
            "hide_armor",
        ),
        (
            r#"{ "identifier": "demo:ghost", "held_item_scale": [1.0] }"#,
            "held_item_scale",
        ),
        (
            r#"{ "identifier": "demo:ghost", "held_item_scale": { "expression": "1.0", "version": 13 } }"#,
            "held_item_scale",
        ),
    ] {
        refused_as_the_wrong_type_at::<Description>(json, at);
    }
}
