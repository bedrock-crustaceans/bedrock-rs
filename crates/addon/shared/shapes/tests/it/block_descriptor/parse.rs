//! Reading a block descriptor: the name, object and tag forms, the state values, unknown members
//! and the members of a family that hold descriptors.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::id::BlockId;
use bedrock_addon_core::molang::JsonType;
use bedrock_addon_core::schema::Schema;
use bedrock_addon_core::shared::ShapeErrorKind;
use bedrock_addon_json::{JsonPath, Value};
use bedrock_addon_shared_shapes::{BlockDescriptor, StateValue};
use bedrock_addon_test_support::value::{read, round_trip};

use crate::common::{block_tags, block_text, read_fixture, value};

#[test]
fn a_string_names_one_block() {
    let d: BlockDescriptor = round_trip(r#""minecraft:stone""#);
    let BlockDescriptor::Block {
        name,
        states,
        object,
        extra,
    } = &d
    else {
        panic!("not a block")
    };
    assert_eq!(name, &BlockId::new("minecraft:stone").unwrap());
    assert!(states.is_empty() && !object && extra.is_empty());
    assert!(d.check(&JsonPath::new(), Severity::Warning).is_empty());
}

#[test]
fn the_object_form_carries_states_of_three_types() {
    let d: BlockDescriptor = round_trip(
        r#"{"name": "minecraft:wool", "states": {"color": "red", "age": 3, "open_bit": true, "id": "1"}}"#,
    );
    let BlockDescriptor::Block { states, object, .. } = &d else {
        panic!("not a block")
    };
    assert!(object);
    assert_eq!(states["color"], StateValue::String("red".into()));
    assert_eq!(states["age"], StateValue::Int(3));
    assert_eq!(states["open_bit"], StateValue::Bool(true));
    // `"1"` stays a string: vanilla's `Compound::Type` keeps them apart.
    assert_eq!(states["id"], StateValue::String("1".into()));
}

#[test]
fn an_object_without_states_names_one_block() {
    let BlockDescriptor::Block { .. } = round_trip::<BlockDescriptor>(r#"{"name": "a:b"}"#) else {
        panic!("not a block")
    };
}

#[test]
fn the_tags_form_holds_a_molang_expression() {
    let d: BlockDescriptor = round_trip(r#"{"tags": "query.any_tag('stone')"}"#);
    let BlockDescriptor::Tags { tags, .. } = &d else {
        panic!("not tags")
    };
    assert_eq!(tags.as_str(), "query.any_tag('stone')");
    assert!(d.check(&JsonPath::new(), Severity::Warning).is_empty());
}

#[test]
fn unknown_members_are_kept_at_their_level() {
    let d: BlockDescriptor = round_trip(r#"{"name": "a:b", "weight": 2}"#);
    let BlockDescriptor::Block { extra, .. } = &d else {
        panic!("not a block")
    };
    assert_eq!(extra.get("weight"), Some(&Value::from(2i64)));
    let d: BlockDescriptor = round_trip(r#"{"tags": "1", "note": "x"}"#);
    assert!(matches!(&d, BlockDescriptor::Tags { extra, .. } if !extra.is_empty()));
}

#[test]
fn state_value_reads_bool_int_and_string_only() {
    assert_eq!(round_trip::<StateValue>("true"), StateValue::Bool(true));
    assert_eq!(round_trip::<StateValue>("-3"), StateValue::Int(-3));
    assert_eq!(
        round_trip::<StateValue>(r#""1""#),
        StateValue::String("1".into())
    );
    let wrong_type = |found| ShapeErrorKind::WrongType {
        expected: "a boolean, an integer or a string",
        found,
    };
    for (json, kind) in [
        ("1.0", wrong_type(JsonType::Number)),
        ("null", wrong_type(JsonType::Null)),
        ("[]", wrong_type(JsonType::Array)),
        ("{}", wrong_type(JsonType::Object)),
        ("3000000000", ShapeErrorKind::OutOfRange),
    ] {
        let e = StateValue::try_from(value(json)).expect_err("must be rejected");
        assert_eq!((e.path, e.kind), (JsonPath::new(), kind), "{json}");
        assert!(read::<StateValue>(json).is_none(), "{json}");
    }
}

/// The members of a spawn rule or spawn group that hold a list of block descriptors.
#[derive(Schema)]
struct SpawnsOnBlockFilter {
    #[schema(rename = "minecraft:spawns_on_block_filter")]
    on: Vec<BlockDescriptor>,
}

/// The same member holding one descriptor.
#[derive(Schema)]
struct SpawnsOnBlockTags {
    #[schema(rename = "minecraft:spawns_on_block_filter")]
    on: BlockDescriptor,
}

/// A filter with a bad entry beside a good one, and an empty filter.
#[derive(Schema)]
struct DescriptorKept {
    with_a_bad_entry: SpawnsOnBlockFilter,
    empty: SpawnsOnBlockFilter,
}

/// `[5, "minecraft:grass_block"]` keeps both entries, the first `Invalid` with the shape's text.
fn keeps_a_bad_entry_beside_a_good_one(text: &str) {
    let fixture: DescriptorKept = read_fixture(text);
    let on = &fixture.with_a_bad_entry.on;
    assert_eq!(on.len(), 2);
    assert!(matches!(on[0], BlockDescriptor::Invalid(_)));
    assert_eq!(
        block_text(&on[0]),
        "BlockDescriptor requires a string, block object, or any_tag object. Cannot parse 5"
            .to_owned()
    );
    assert!(matches!(on[1], BlockDescriptor::Block { .. }));
    assert!(on[1].check(&JsonPath::new(), Severity::Warning).is_empty());
}

/// `[]` holds no descriptor.
fn an_empty_filter_holds_no_descriptor(text: &str) {
    let fixture: DescriptorKept = read_fixture(text);
    assert!(fixture.empty.on.is_empty());
}

#[test]
fn a_spawn_group_filter_keeps_a_bad_entry_beside_a_good_one() {
    keeps_a_bad_entry_beside_a_good_one(include_str!(
        "../../fixtures/spawn_groups/block_descriptor_kept.json"
    ));
}

#[test]
fn an_empty_spawn_group_filter_holds_no_descriptor() {
    an_empty_filter_holds_no_descriptor(include_str!(
        "../../fixtures/spawn_groups/block_descriptor_kept.json"
    ));
}

#[test]
fn a_block_name_reads_in_a_filter_list_and_as_a_single_member() {
    #[derive(Schema)]
    struct Above {
        blocks: BlockDescriptor,
        distance: u32,
    }
    #[derive(Schema)]
    struct Fixture {
        #[schema(rename = "minecraft:spawns_on_block_filter")]
        on: Vec<BlockDescriptor>,
        #[schema(rename = "minecraft:spawns_on_block_prevented_filter")]
        prevented: Vec<BlockDescriptor>,
        #[schema(rename = "minecraft:spawns_above_block_filter")]
        above: Above,
    }
    let fixture: Fixture = read_fixture(include_str!(
        "../../fixtures/spawn_groups/block_filters.json"
    ));
    for list in [&fixture.on, &fixture.prevented] {
        assert!(
            matches!(list.as_slice(), [BlockDescriptor::Block { name, .. }] if name.as_str() == "test:block")
        );
    }
    assert!(matches!(
        &fixture.above.blocks,
        BlockDescriptor::Block { object: false, .. }
    ));
    assert_eq!(fixture.above.distance, 10);
}

#[test]
fn a_tags_expression_carries_no_molang_version_of_its_own() {
    // The descriptor holds the text without a version; the family applies the version of its
    // reader path.
    let fixture: SpawnsOnBlockTags =
        read_fixture(include_str!("../../fixtures/spawn_groups/tags.json"));
    assert_eq!(block_tags(&fixture.on), "q.any_tag('grass')");
    assert!(
        fixture
            .on
            .check(&JsonPath::new(), Severity::Warning)
            .is_empty()
    );
}

#[test]
fn a_tags_expression_outside_the_query_set_is_kept_as_written() {
    #[derive(Schema)]
    struct Fixture {
        compiles: BlockDescriptor,
        outside_the_query_set: BlockDescriptor,
    }
    let fixture: Fixture = read_fixture(include_str!("../../fixtures/entity/descriptor_tags.json"));
    assert_eq!(block_tags(&fixture.compiles), "query.any_tag('stone')");
    assert_eq!(block_tags(&fixture.outside_the_query_set), "query.is_baby");
}

#[test]
fn a_placement_filter_keeps_its_tags_expressions_as_written() {
    #[derive(Schema)]
    struct PlacementCondition {
        block_filter: Vec<BlockDescriptor>,
    }
    #[derive(Schema)]
    struct Fixture {
        conditions: Vec<PlacementCondition>,
    }
    let fixture: Fixture = read_fixture(include_str!(
        "../../fixtures/block/placement_filter_tags.json"
    ));
    assert_eq!(
        block_tags(&fixture.conditions[0].block_filter[0]),
        "query.any_tag('stone')"
    );
    assert_eq!(
        block_tags(&fixture.conditions[1].block_filter[0]),
        "q.block_state('x')"
    );
}
