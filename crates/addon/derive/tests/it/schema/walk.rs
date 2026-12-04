//! The walk of `check` and of the trigger list into what a struct holds: lists, maps, boxes,
//! flattened fields, fixed arrays and pairs; and the identifiers and shared values it passes
//! as leaves.

use bedrock_addon_core::schema::Schema;
use bedrock_addon_core::versioning::MemberFailure;
use indexmap::IndexMap;

use super::{Color, Inner, Outer, at, check, inner};

#[test]
fn the_triggers_walk_into_lists_maps_and_flattened_fields() {
    assert_eq!(
        Outer::triggers(),
        ["list[].on_y", "by_name.*.on_y", "events[]", "on_y"]
    );
}

#[test]
fn check_walks_into_lists_maps_and_flattened_fields() {
    let mut outer = Outer {
        list: vec![inner(1), inner(10)],
        by_name: IndexMap::from([("a".to_owned(), inner(11))]),
        events: None,
        shared: inner(12),
    };
    let (out, _) = check(&mut outer, MemberFailure::Refuse);
    assert_eq!(at(&out), ["list/1/x", "by_name/a/x", "x"]);
}

#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Holders {
    pub boxed: Box<Inner>,
    pub indexed: IndexMap<String, Inner>,
    pub sorted: std::collections::BTreeMap<String, Inner>,
}

#[test]
fn the_triggers_walk_into_boxes_and_maps() {
    assert_eq!(
        Holders::triggers(),
        ["boxed.on_y", "indexed.*.on_y", "sorted.*.on_y"]
    );
}

#[test]
fn check_walks_into_boxes_and_maps() {
    let mut holders = Holders {
        boxed: Box::new(inner(10)),
        indexed: [("h".to_owned(), inner(11))].into(),
        sorted: [("s".to_owned(), inner(12))].into(),
    };
    let (out, _) = check(&mut holders, MemberFailure::Refuse);
    assert_eq!(at(&out), ["boxed/x", "indexed/h/x", "sorted/s/x"]);
}

#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Placed {
    pub block: bedrock_addon_core::id::BlockId,
    pub corners: [Inner; 2],
    pub offset: Option<[f32; 3]>,
    pub filter: Option<bedrock_addon_core::shared::Filter>,
    pub replaces: Option<Vec<bedrock_addon_shared_shapes::BlockDescriptor>>,
    pub height: Option<bedrock_addon_core::shared::IntRange>,
}

#[test]
fn the_triggers_walk_into_fixed_arrays_past_identifiers_and_shared_values() {
    assert_eq!(Placed::triggers(), ["corners[].on_y"]);
}

#[test]
fn check_walks_into_fixed_arrays_past_identifiers_and_shared_values() {
    let mut placed = Placed {
        block: bedrock_addon_core::id::BlockId::parse("minecraft:stone"),
        corners: [inner(1), inner(12)],
        offset: Some([0.0; 3]),
        filter: None,
        replaces: None,
        height: None,
    };
    let (out, _) = check(&mut placed, MemberFailure::Refuse);
    assert_eq!(at(&out), ["corners/1/x"]);
}

#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Shared {
    pub filter: Option<bedrock_addon_core::shared::Filter>,
    pub block: bedrock_addon_shared_shapes::BlockSpecifier,
    pub range: Option<bedrock_addon_core::shared::FloatRange>,
    pub inner: Inner,
}

#[test]
fn filters_block_specifiers_and_ranges_hold_no_trigger() {
    assert_eq!(Shared::triggers(), ["inner.on_y"]);
}

#[test]
fn filters_block_specifiers_and_ranges_are_leaves_of_the_check() {
    let mut shared = Shared {
        filter: None,
        block: bedrock_addon_shared_shapes::BlockSpecifier::new(
            bedrock_addon_core::id::BlockId::parse("minecraft:stone"),
        ),
        range: None,
        inner: inner(12),
    };
    let (out, _) = check(&mut shared, MemberFailure::Refuse);
    assert_eq!(at(&out), ["inner/x"]);
}

/// The core value types the families hold in their typed structs, each walked by the derive
/// without a family's own impl.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct CoreValues {
    pub item: bedrock_addon_shared_shapes::ItemDescriptor,
    pub items: Option<Vec<bedrock_addon_shared_shapes::ItemDescriptor>>,
    pub sound: Option<bedrock_addon_core::id::SoundEventName>,
    pub entity: Option<bedrock_addon_core::id::EntityId>,
    pub block: Option<bedrock_addon_core::id::BlockId>,
    pub menu: Option<bedrock_addon_shared_shapes::MenuCategory>,
    pub subject: Option<bedrock_addon_core::shared::FilterSubject>,
    pub ints: Option<bedrock_addon_core::shared::IntRange>,
    pub floats: Option<bedrock_addon_core::shared::FloatRange>,
    pub specifier: Option<bedrock_addon_shared_shapes::BlockSpecifier>,
    pub render_controllers: Option<Vec<bedrock_addon_shared_visual::ControllerUse>>,
    pub animate: Option<Vec<bedrock_addon_shared_visual::AnimateEntry>>,
    pub size: Option<[u32; 2]>,
    pub tint: Option<[u8; 3]>,
    pub inner: Inner,
}

/// Every member of [`CoreValues`] written, and an `inner.x` past its bound.
const CORE_VALUES: &str = r#"{
    "item": {"tags": "query.any_tag('wood')"},
    "items": ["minecraft:stick", {"tags": "query.all_tags('a', 'b')"}, {"item_tag": "minecraft:logs"}],
    "sound": "random.click",
    "entity": "minecraft:pig",
    "block": "minecraft:stone",
    "menu": {"category": "nature", "group": "itemGroup.name.log"},
    "subject": "other",
    "ints": {"range_min": 1, "range_max": 3},
    "floats": [0.5, 1.5],
    "specifier": {"name": "minecraft:stone", "states": {"stone_type": "granite"}},
    "render_controllers": ["controller.render.pig", {"controller.render.saddle": "query.is_saddled"}],
    "animate": ["walk", {"look": "query.is_awake"}],
    "size": [16, 32],
    "tint": [255, 128, 0],
    "inner": {"x": 12}
}"#;

/// [`CORE_VALUES`] read.
pub(super) fn core_values() -> CoreValues {
    let value = bedrock_addon_json::from_str_jsonc(CORE_VALUES).expect("the document is JSON");
    bedrock_addon_core::schema::read_value(&value).expect("the document reads")
}

#[test]
fn core_value_types_hold_no_trigger() {
    assert_eq!(CoreValues::triggers(), ["inner.on_y"]);
}

#[test]
fn core_value_types_are_leaves_of_the_check() {
    let mut values = core_values();
    let before = values.clone();
    let (out, _) = check(&mut values, MemberFailure::Refuse);
    assert_eq!(at(&out), ["inner/x"]);
    assert_eq!(values, before, "a leaf is left as read");
}

/// A struct holding pairs: the derive walks a pair's two elements, each a nested type's check.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Pairs {
    pub list: Vec<(Color, Inner)>,
}

#[test]
fn check_walks_a_pair_element_by_element() {
    let mut pairs = Pairs {
        list: vec![(Color { r: 1, g: 2, b: 3 }, inner(12))],
    };
    let (out, _) = check(&mut pairs, MemberFailure::Refuse);
    assert_eq!(at(&out), ["list/0/1/x"]);
}

#[test]
fn the_triggers_walk_into_a_pair() {
    assert_eq!(Pairs::triggers(), ["list[][].on_y"]);
}
