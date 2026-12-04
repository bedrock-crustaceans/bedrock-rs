//! The findings of a block descriptor's check: the kept errors of `Mixed` and `Invalid` with
//! vanilla's texts, and the unknown members at their paths.

use bedrock_addon_core::diagnostic::{Kind, Severity};
use bedrock_addon_core::schema::Schema;
use bedrock_addon_json::JsonPath;
use bedrock_addon_shared_shapes::BlockDescriptor;
use bedrock_addon_test_support::value::{normalised, read, round_trip};

use crate::common::{block_tags, block_text, path, read_fixture, unrecognized, value};

/// The one finding of `descriptor`'s check, as the vanilla text it renders.
fn text_of(descriptor: &BlockDescriptor) -> String {
    let found = descriptor.check(&JsonPath::new(), Severity::Warning);
    assert_eq!(found.len(), 1, "{descriptor:?}");
    let finding = found.iter().next().unwrap();
    // The game logs these at level 3 and goes on: a kept error.
    assert_eq!(finding.severity, Severity::Error);
    assert!(finding.kept);
    assert_eq!(
        finding.code.kind(),
        Kind::InvalidValue,
        "{:?}",
        finding.code
    );
    finding.code.vanilla().expect("a vanilla text")
}

#[test]
fn a_name_beside_tags_is_mixed_and_reported() {
    let d: BlockDescriptor = round_trip(r#"{"name": "a:b", "tags": "q.any_tag('x')"}"#);
    assert!(matches!(&d, BlockDescriptor::Mixed { name: Some(_), .. }));
    assert_eq!(
        text_of(&d),
        "Cannot have both a block name and tag expression in a block descriptor for block: a:b"
            .to_owned()
    );
}

#[test]
fn states_beside_tags_are_mixed_and_reported() {
    let d: BlockDescriptor = round_trip(r#"{"states": {"age": 1}, "tags": "q.any_tag('x')"}"#);
    assert!(matches!(&d, BlockDescriptor::Mixed { name: None, .. }));
    assert_eq!(
        text_of(&d),
        "Cannot have both a tag expression and block states in a block descriptor for block: "
            .to_owned()
    );
}

#[test]
fn a_wrong_shape_is_kept_with_the_json_readers_text() {
    for json in [
        "5",
        "true",
        "[]",
        "{}",
        r#"{"states": {"age": 1}}"#,
        r#"{"tags": 1}"#,
    ] {
        let d: BlockDescriptor = round_trip(json);
        assert!(matches!(d, BlockDescriptor::Invalid(_)), "{json}");
        assert_eq!(
            text_of(&d),
            format!(
                "BlockDescriptor requires a string, block object, or any_tag object. Cannot parse {}",
                normalised(json)
            )
            .to_string(),
            "{json}"
        );
    }
}

#[test]
fn a_name_that_is_not_a_string_is_kept_with_its_text() {
    let d: BlockDescriptor = round_trip(r#"{"name": 7}"#);
    assert!(matches!(d, BlockDescriptor::Invalid(_)));
    assert_eq!(
        text_of(&d),
        "Only strings are valid for name. The invalid name value: 7\n".to_owned()
    );
}

#[test]
fn a_state_of_another_type_is_kept_with_its_text() {
    // A real such as `1.0` is invalid: jsoncpp type 3.
    let d: BlockDescriptor = round_trip(r#"{"name": "a:b", "states": {"age": 1.0}}"#);
    assert!(matches!(d, BlockDescriptor::Invalid(_)));
    assert_eq!(
        text_of(&d),
        "Invalid state type during block parsing: block name a:b, state name age, state type 3. State type can only be bool, int, or string.".to_owned()
    );
    let d: BlockDescriptor = read(r#"{"name": "a:b", "states": {"x": null}}"#).unwrap();
    assert_eq!(
        text_of(&d),
        "Invalid state type during block parsing: block name a:b, state name x, state type 0. State type can only be bool, int, or string.".to_owned()
    );
}

#[test]
fn an_unknown_member_of_a_block_object_is_a_warning_at_its_path() {
    let d = BlockDescriptor::from(value(r#"{"name": "a:b", "weight": 2}"#));
    assert_eq!(
        unrecognized(&d.check(&JsonPath::new(), Severity::Warning)),
        [path(&["weight"])]
    );
}

#[test]
fn an_unknown_member_of_a_mixed_descriptor_is_reported_beside_its_line() {
    let d = BlockDescriptor::from(value(r#"{"tags": "1", "name": "a:b", "w": 2}"#));
    let found = d.check(&JsonPath::new(), Severity::Warning);
    assert_eq!(found.len(), 2);
    assert_eq!(unrecognized(&found), [path(&["w"])]);
}

#[test]
fn a_shape_error_is_the_descriptor_s_and_a_molang_error_is_not() {
    #[derive(Schema)]
    struct Above {
        blocks: Vec<BlockDescriptor>,
        distance: u32,
    }
    #[derive(Schema)]
    struct Fixture {
        #[schema(rename = "minecraft:spawns_above_block_filter")]
        above: Above,
    }
    let fixture: Fixture = read_fixture(include_str!(
        "../../fixtures/spawn_groups/tags_shape_then_molang.json"
    ));
    let blocks = &fixture.above.blocks;
    assert_eq!(
        block_text(&blocks[0]),
        "BlockDescriptor requires a string, block object, or any_tag object. Cannot parse 5"
            .to_owned()
    );
    // The shape is fine; the Molang error is the compile pass's.
    assert_eq!(block_tags(&blocks[1]), "1 +");
    assert!(
        blocks[1]
            .check(&JsonPath::new(), Severity::Warning)
            .is_empty()
    );
    assert_eq!(fixture.above.distance, 2);
}
