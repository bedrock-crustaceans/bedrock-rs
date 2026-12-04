//! The members of the payload and its entries: unknown and missing members, their types, the
//! pack ids and `last_used`.

use bedrock_addon::diagnostic::Severity;
use uuid::Uuid;

use crate::pack::settings::common::{
    PACK, WORLD, at, document, fails_at, fixture, loads, loads_text, names, one_entry, parse_text,
    refused, refused_text,
};

#[test]
fn an_unknown_member_of_an_entry_is_an_error_and_fails_the_file() {
    let name = "unknown_member.json";
    fails_at(
        &refused(name),
        name,
        "minecraft:pack_settings/settings/0/comment",
        |c| matches!(c.id(), "core/unrecognized_field"),
    );
}

#[test]
fn an_unknown_member_of_the_payload_is_an_error() {
    let text = document("\"1.21.100\"", r#"{"settings": [], "comment": "x"}"#);
    fails_at(
        &refused_text(WORLD, &text),
        WORLD,
        "minecraft:pack_settings/comment",
        |c| matches!(c.id(), "core/unrecognized_field"),
    );
}

#[test]
fn a_member_named_like_a_kept_field_is_an_unknown_member() {
    let text = document(
        "\"1.21.100\"",
        r#"{"settings": [{"pack_id": "d3349771-6782-4420-875a-fcd6179a8915", "values": {}, "extra": 1}]}"#,
    );
    fails_at(
        &refused_text(WORLD, &text),
        WORLD,
        "minecraft:pack_settings/settings/0/extra",
        |c| matches!(c.id(), "core/unrecognized_field"),
    );
}

/// The game reads a malformed pack id as the nil UUID in silence; we add an information.
#[test]
fn a_malformed_pack_id_loads_as_the_nil_uuid_with_an_information() {
    let loaded = loads("bad_uuid.json");
    assert_eq!(loaded.settings[0].pack_id, Uuid::nil());
    // The game's setter cannot report: an information of ours.
    assert_eq!(
        names(loaded.diagnostics(), Severity::Info),
        ["core/invalid_value"]
    );
    assert!(names(loaded.diagnostics(), Severity::Warning).is_empty());
    let information = at(
        loaded.diagnostics(),
        "minecraft:pack_settings/settings/0/pack_id",
    );
    assert_eq!(information.len(), 1);
    // The nil UUID applies to no pack.
    assert!(loaded.get(PACK).is_none());
}

#[test]
fn a_pack_id_without_hyphens_or_in_upper_case_is_a_uuid() {
    for id in [
        "d33497716782442087 5afcd6179a8915".replace(' ', ""),
        "D3349771-6782-4420-875A-FCD6179A8915".to_owned(),
    ] {
        let text = document(
            "\"1.21.100\"",
            &format!(r#"{{"settings": [{{"pack_id": "{id}", "values": {{}}}}]}}"#),
        );
        let loaded = loads_text(&text);
        assert_eq!(loaded.settings[0].pack_id, PACK, "{id}");
        assert!(loaded.diagnostics().is_empty(), "{id}");
    }
    // Braced and URN forms are not `mce::UUID::fromString` forms.
    for id in [
        "{d3349771-6782-4420-875a-fcd6179a8915}",
        "urn:uuid:d3349771-6782-4420-875a-fcd6179a8915",
    ] {
        let text = document(
            "\"1.21.100\"",
            &format!(r#"{{"settings": [{{"pack_id": "{id}", "values": {{}}}}]}}"#),
        );
        assert_eq!(loads_text(&text).settings[0].pack_id, Uuid::nil(), "{id}");
    }
}

#[test]
fn a_pack_id_that_is_no_string_is_a_type_error() {
    let name = "bad_uuid.json";
    let text = String::from_utf8(fixture(name))
        .unwrap()
        .replace("\"BadPackID\"", "5");
    let found = match parse_text(name, &text) {
        Ok(_) => panic!("loaded"),
        Err(rejected) => rejected.diagnostics,
    };
    fails_at(
        &found,
        name,
        "minecraft:pack_settings/settings/0/pack_id",
        |c| matches!(c.id(), "core/invalid_type"),
    );
}

#[test]
fn a_pack_id_that_is_a_number_of_any_size_is_a_type_error() {
    for id in ["5", "123456789012345678901234567890"] {
        let text = document(
            "\"1.21.100\"",
            &format!(r#"{{"settings": [{{"pack_id": {id}, "values": {{}}}}]}}"#),
        );
        let found = refused_text(WORLD, &text);
        assert_eq!(
            names(&found, Severity::Error),
            ["core/invalid_type", "pack_settings/load_failed"],
            "{id}"
        );
        assert!(names(&found, Severity::Warning).is_empty(), "{id}");
    }
}

/// The game takes the first entry of a pack in silence; we add an information.
#[test]
fn a_duplicate_pack_id_loads_with_an_information_and_the_first_entry_wins() {
    let loaded = loads("duplicate_pack_id.json");
    assert_eq!(loaded.settings.len(), 2, "the later entry is kept");
    assert_eq!(
        names(loaded.diagnostics(), Severity::Info),
        ["core/duplicate_identifier"]
    );
    let warning = at(
        loaded.diagnostics(),
        "minecraft:pack_settings/settings/1/pack_id",
    );
    assert_eq!(warning.len(), 1);
    let first = loaded.get(PACK).expect("an entry");
    assert_eq!(
        first.values["banana:slider"],
        bedrock_addon::pack::settings::SettingValue::Float(5.0)
    );
}

#[test]
fn two_malformed_pack_ids_are_both_nil_and_duplicates() {
    let payload = r#"{"settings": [
        {"pack_id": "one", "values": {}},
        {"pack_id": "d3349771-6782-4420-875a-fcd6179a891", "values": {}}
    ]}"#;
    let loaded = loads_text(&document("\"1.21.100\"", payload));
    assert!(loaded.settings.iter().all(|e| e.pack_id == Uuid::nil()));
    // Each malformed id is an information of ours, and so is the duplicate
    // (the game takes the first match in silence).
    assert_eq!(
        names(loaded.diagnostics(), Severity::Info),
        [
            "core/invalid_value",
            "core/invalid_value",
            "core/duplicate_identifier"
        ]
    );
}

#[test]
fn three_entries_of_one_pack_are_told_twice_and_distinct_packs_never() {
    let entry = |id: &str| format!(r#"{{"pack_id": "{id}", "values": {{}}}}"#);
    let a = "d3349771-6782-4420-875a-fcd6179a8915";
    let b = "8f4e6e3c-5b2a-4c1d-9e7f-0a1b2c3d4e5f";
    let payload = format!(
        r#"{{"settings": [{}, {}, {}, {}]}}"#,
        entry(a),
        entry(b),
        entry(a),
        entry(a)
    );
    let loaded = loads_text(&document("\"1.21.100\"", &payload));
    let paths: Vec<String> = loaded
        .diagnostics()
        .iter()
        .filter(|d| matches!(d.code.id(), "core/duplicate_identifier"))
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(
        paths,
        [
            "minecraft:pack_settings/settings/2/pack_id",
            "minecraft:pack_settings/settings/3/pack_id"
        ]
    );
}

#[test]
fn a_missing_required_member_is_an_error() {
    for (payload, path) in [
        (r"{}".to_owned(), "minecraft:pack_settings/settings"),
        (
            r#"{"settings": [{"values": {}}]}"#.to_owned(),
            "minecraft:pack_settings/settings/0/pack_id",
        ),
        (
            r#"{"settings": [{"pack_id": "d3349771-6782-4420-875a-fcd6179a8915"}]}"#.to_owned(),
            "minecraft:pack_settings/settings/0/values",
        ),
    ] {
        let found = refused_text(WORLD, &document("\"1.21.100\"", &payload));
        fails_at(&found, WORLD, path, |c| {
            matches!(c.id(), "core/missing_required_field")
        });
    }
}

#[test]
fn a_null_object_or_mixed_array_value_is_a_type_error() {
    for value in ["null", "{}", r#"["apple", 1]"#] {
        let text = document(
            "\"1.26.40\"",
            &one_entry(&format!(r#"{{"banana:x": {value}}}"#)),
        );
        let found = refused_text(WORLD, &text);
        fails_at(
            &found,
            WORLD,
            "minecraft:pack_settings/settings/0/values/banana:x",
            |c| matches!(c.id(), "core/invalid_type"),
        );
    }
}

#[test]
fn a_last_used_that_is_no_unsigned_integer_is_a_type_error() {
    for value in ["-1", "1.5", "5.0", "\"5\"", "null", "[5]"] {
        let text = document(
            "\"1.21.100\"",
            &format!(
                r#"{{"settings": [{{"pack_id": "d3349771-6782-4420-875a-fcd6179a8915", "last_used": {value}, "values": {{}}}}]}}"#
            ),
        );
        let found = refused_text(WORLD, &text);
        fails_at(
            &found,
            WORLD,
            "minecraft:pack_settings/settings/0/last_used",
            |c| matches!(c.id(), "core/invalid_type"),
        );
    }
}

#[test]
fn last_used_takes_the_whole_unsigned_64_bit_range() {
    let with = |value: &str| {
        document(
            "\"1.21.100\"",
            &format!(
                r#"{{"settings": [{{"pack_id": "d3349771-6782-4420-875a-fcd6179a8915", "last_used": {value}, "values": {{}}}}]}}"#
            ),
        )
    };
    assert_eq!(loads_text(&with("0")).settings[0].last_used, Some(0));
    assert_eq!(
        loads_text(&with("18446744073709551615")).settings[0].last_used,
        Some(u64::MAX)
    );
    fails_at(
        &refused_text(WORLD, &with("18446744073709551616")),
        WORLD,
        "minecraft:pack_settings/settings/0/last_used",
        |c| matches!(c.id(), "core/invalid_type"),
    );
}

#[test]
fn settings_that_are_no_array_are_a_type_error() {
    for value in ["{}", "null", "5", "\"x\"", "true"] {
        let payload = format!(r#"{{"settings": {value}}}"#);
        let found = refused_text(WORLD, &document("\"1.21.100\"", &payload));
        fails_at(&found, WORLD, "minecraft:pack_settings/settings", |c| {
            matches!(c.id(), "core/invalid_type")
        });
    }
}

#[test]
fn an_entry_values_or_payload_of_another_type_is_a_type_error_at_its_path() {
    for (payload, path) in [
        (r#"{"settings": [5]}"#, "minecraft:pack_settings/settings/0"),
        (
            r#"{"settings": [null]}"#,
            "minecraft:pack_settings/settings/0",
        ),
        (
            r#"{"settings": [{"pack_id": "d3349771-6782-4420-875a-fcd6179a8915", "values": []}]}"#,
            "minecraft:pack_settings/settings/0/values",
        ),
        (
            r#"{"settings": [{"pack_id": "d3349771-6782-4420-875a-fcd6179a8915", "values": null}]}"#,
            "minecraft:pack_settings/settings/0/values",
        ),
        ("[]", "minecraft:pack_settings"),
        ("null", "minecraft:pack_settings"),
    ] {
        let found = refused_text(WORLD, &document("\"1.21.100\"", payload));
        fails_at(&found, WORLD, path, |c| {
            matches!(c.id(), "core/invalid_type")
        });
    }
}

#[test]
fn every_failure_of_one_file_is_reported() {
    let payload = r#"{"settings": [
        {"pack_id": 5, "values": {"a:x": null}, "note": 1},
        {"pack_id": "d3349771-6782-4420-875a-fcd6179a8915", "values": {"a:y": {}}}
    ], "extra": true}"#;
    let found = refused_text(WORLD, &document("\"1.21.100\"", payload));
    let errors: Vec<String> = found
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .map(|d| format!("{} {}", d.code.id(), d.location.json_path))
        .collect();
    assert_eq!(
        errors,
        [
            "core/unrecognized_field minecraft:pack_settings/extra",
            "core/unrecognized_field minecraft:pack_settings/settings/0/note",
            "core/invalid_type minecraft:pack_settings/settings/0/pack_id",
            "core/invalid_type minecraft:pack_settings/settings/0/values/a:x",
            "core/invalid_type minecraft:pack_settings/settings/1/values/a:y",
            "pack_settings/load_failed ",
        ]
    );
}
