//! `BlockSpecifier`: a block name or a block object with states, and no tag form.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::id::BlockId;
use bedrock_addon_core::molang::JsonType;
use bedrock_addon_core::schema::Schema;
use bedrock_addon_core::shared::{ShapeError, ShapeErrorKind};
use bedrock_addon_json::{JsonPath, Value};
use bedrock_addon_shared_shapes::{BlockSpecifier, StateValue};
use bedrock_addon_test_support::value::{compact, read, round_trip};

use crate::common::{path, read_fixture, unrecognized, value};

/// The read error of a `BlockSpecifier` for `json`.
fn error(json: &str) -> ShapeError {
    BlockSpecifier::try_from(value(json)).expect_err("must be rejected")
}

#[test]
fn a_string_names_the_block_without_states() {
    let s: BlockSpecifier = round_trip(r#""minecraft:dirt""#);
    assert_eq!(s.name, BlockId::new("minecraft:dirt").unwrap());
    assert!(!s.object && s.states.is_empty());
}

#[test]
fn the_object_form_carries_states_and_keeps_unknown_members() {
    let s: BlockSpecifier =
        round_trip(r#"{"name": "minecraft:log", "states": {"pillar_axis": "y"}, "x": 1}"#);
    assert!(s.object);
    assert_eq!(s.states["pillar_axis"], StateValue::String("y".into()));
    assert_eq!(s.extra.get("x"), Some(&Value::from(1i64)));
}

#[test]
fn tags_and_every_shape_that_names_no_block_are_refused() {
    for (json, at, kind) in [
        (
            r#"{"tags": "q.any_tag('a')"}"#,
            path(&["tags"]),
            ShapeErrorKind::UnknownName,
        ),
        (
            "{}",
            path(&[]),
            ShapeErrorKind::MissingMember { member: "name" },
        ),
        (
            "5",
            path(&[]),
            ShapeErrorKind::WrongType {
                expected: "a string or an object",
                found: JsonType::Number,
            },
        ),
        (
            r#"{"name": 1}"#,
            path(&["name"]),
            ShapeErrorKind::WrongType {
                expected: "a string",
                found: JsonType::Number,
            },
        ),
        (
            r#"{"name": "a:b", "states": {"s": 1.5}}"#,
            path(&["states", "s"]),
            ShapeErrorKind::WrongType {
                expected: "a boolean, an integer or a string",
                found: JsonType::Number,
            },
        ),
    ] {
        let e = error(json);
        assert_eq!((e.path, e.kind), (at, kind), "{json}");
        assert!(read::<BlockSpecifier>(json).is_none(), "{json}");
    }
}

#[test]
fn a_read_error_in_a_state_names_the_state() {
    let e = error(r#"{"name": "a:b", "states": {"age": 1.5}}"#);
    assert_eq!(e.path, path(&["states", "age"]));
}

#[test]
fn an_unknown_member_of_a_specifier_is_a_warning_at_its_path() {
    let s = BlockSpecifier::try_from(value(r#"{"name": "a:b", "x": 1}"#)).unwrap();
    assert_eq!(
        unrecognized(&s.check(&JsonPath::new(), Severity::Warning)),
        [path(&["x"])]
    );
}

#[test]
fn new_writes_the_plain_name() {
    let id = BlockId::new("minecraft:stone").unwrap();
    assert_eq!(compact(&BlockSpecifier::new(id)), r#""minecraft:stone""#);
}

#[test]
fn a_jigsaw_predicate_reads_its_block_state_as_a_name_or_an_object() {
    #[derive(Schema)]
    struct Predicate {
        predicate_type: String,
        block_state: BlockSpecifier,
    }
    #[derive(Schema)]
    struct Fixture {
        string: Predicate,
        object: Predicate,
    }
    let fixture: Fixture = read_fixture(include_str!(
        "../fixtures/jigsaw/blockstate_match_predicates.json"
    ));
    assert_eq!(fixture.string.predicate_type, "minecraft:blockstate_match");
    assert_eq!(fixture.string.block_state.name.as_str(), "minecraft:stone");
    assert!(!fixture.string.block_state.object);
    let object = &fixture.object.block_state;
    assert!(object.object);
    assert_eq!(object.name.as_str(), "minecraft:oak_log");
    assert_eq!(object.states.len(), 1);
}
