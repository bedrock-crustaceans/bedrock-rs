//! An enum: a string enum by its names, and each tagging (external, internal, adjacent, none)
//! of the other variant forms.

use bedrock_addon_derive::Json;
use bedrock_addon_json::{Unrepresentable, Writing};
use indexmap::IndexMap;

use super::{Base, Inner, Kind, both_backends, both_backends_with, new, refusal};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Json)]
#[schema(rename_all = "snake_case")]
#[repr(u8)]
enum Slot {
    MainHand,
    #[schema(rename = "off")]
    OffHand,
}

#[test]
fn a_string_enum_is_its_name() {
    assert_eq!(both_backends(&Slot::MainHand), r#""main_hand""#);
    assert_eq!(both_backends(&Slot::OffHand), r#""off""#);
}

#[test]
fn a_map_keyed_by_a_string_enum_is_an_object_of_its_names() {
    let map: IndexMap<Slot, i32> = [(Slot::MainHand, 1), (Slot::OffHand, 2)]
        .into_iter()
        .collect();
    // A key is named by the variant's JSON name.
    assert_eq!(
        both_backends_with(&map, Writing::REAL),
        r#"{"main_hand":1,"off":2}"#
    );
}

#[derive(Debug, Json)]
#[repr(u8)]
enum External {
    Unit,
    New(i32),
    Pair(i32, String),
    Named { x: i32, y: Option<i32> },
    Empty {},
}

#[test]
fn an_externally_tagged_enum_is_its_name_or_an_object_of_one_member() {
    assert_eq!(both_backends(&External::Unit), r#""Unit""#);
    assert_eq!(both_backends(&External::New(1)), r#"{"New":1}"#);
    assert_eq!(
        both_backends(&External::Pair(1, "a".into())),
        r#"{"Pair":[1,"a"]}"#
    );
    assert_eq!(
        both_backends(&External::Named { x: 1, y: Some(2) }),
        r#"{"Named":{"x":1,"y":2}}"#
    );
    assert_eq!(both_backends(&External::Empty {}), r#"{"Empty":{}}"#);
}

#[test]
fn a_none_in_a_struct_variant_is_left_out() {
    let named = External::Named { x: 1, y: None };
    // A `None` is left out.
    assert_eq!(
        both_backends_with(&named, Writing::REAL),
        r#"{"Named":{"x":1}}"#
    );
}

#[test]
fn an_internally_tagged_enum_is_an_object_with_its_tag_first() {
    assert_eq!(both_backends(&Kind::Plain), r#"{"kind":"plain"}"#);
    assert_eq!(
        both_backends(&Kind::Sized {
            size: 1,
            label: Some("l".into())
        }),
        r#"{"kind":"sized","size":1,"label":"l"}"#
    );
    assert_eq!(
        both_backends(&Kind::Wrapped(Base { a: 1, b: Some(2) })),
        r#"{"kind":"wrapped","a":1,"b":2}"#
    );
    assert_eq!(
        both_backends(&Kind::Deeper(Inner::Leaf { v: 1 })),
        r#"{"kind":"deeper","inner":"Leaf","v":1}"#
    );
}

#[derive(Debug, Json)]
#[schema(tag = "t")]
#[repr(u8)]
enum TaggedTuple {
    Pair(i32, i32),
}

#[test]
fn an_internally_tagged_tuple_variant_is_refused() {
    assert_eq!(
        refusal(&TaggedTuple::Pair(1, 2), Writing::REAL),
        (String::new(), Unrepresentable::Unsupported)
    );
}

#[derive(Debug, Json)]
#[schema(tag = "t", content = "c")]
#[repr(u8)]
enum Adjacent {
    Unit,
    New(i32),
    Pair(i32, i32),
    Named { x: i32 },
}

#[test]
fn an_adjacently_tagged_enum_is_its_tag_and_its_content() {
    assert_eq!(both_backends(&Adjacent::Unit), r#"{"t":"Unit"}"#);
    assert_eq!(both_backends(&Adjacent::New(1)), r#"{"t":"New","c":1}"#);
    assert_eq!(
        both_backends(&Adjacent::Pair(1, 2)),
        r#"{"t":"Pair","c":[1,2]}"#
    );
    assert_eq!(
        both_backends(&Adjacent::Named { x: 1 }),
        r#"{"t":"Named","c":{"x":1}}"#
    );
}

#[derive(Debug, Json)]
#[schema(untagged)]
#[repr(u8)]
enum Untagged {
    Unit,
    Num(i32),
    Pair(i32, i32),
    Named { x: i32, y: Option<i32> },
}

#[test]
fn an_untagged_enum_is_its_payload() {
    assert_eq!(both_backends(&Untagged::Unit), r#""Unit""#);
    assert_eq!(both_backends(&Untagged::Num(1)), "1");
    assert_eq!(both_backends(&Untagged::Pair(1, 2)), "[1,2]");
    assert_eq!(
        both_backends(&Untagged::Named { x: 1, y: Some(2) }),
        r#"{"x":1,"y":2}"#
    );
}

/// A name set declared through `macro_rules!`, whose `rename` literal reaches the derive wrapped
/// in an invisible group.
macro_rules! named_set {
    ($name:ident { $($variant:ident => $text:literal,)+ }) => {
        #[derive(Debug, Clone, Copy, Json)]
        #[repr(u8)]
        enum $name {
            $( #[schema(rename = $text)] $variant, )+
        }
    };
}

named_set!(Piece { Hair => "persona_hair", Hat => "persona_hat", });

#[test]
fn a_rename_literal_from_a_macro_rules_variable_names_the_variant() {
    assert_eq!(new(&Piece::Hair), r#""persona_hair""#);
    assert_eq!(new(&Piece::Hat), r#""persona_hat""#);
}

/// A plain struct's `Option` field.
#[derive(Json)]
struct PlainBounds {
    min: Option<u32>,
    max: Option<u32>,
}

/// The same fields in a struct variant of an untagged enum (trade's `Quantity::Range`).
#[derive(Json)]
#[schema(untagged)]
#[repr(u8)]
#[allow(dead_code, reason = "written, never matched")]
enum Bounds {
    Exact(u32),
    Range { min: Option<u32>, max: Option<u32> },
}

/// A `None` field of an untagged enum's struct variant is left out, as in a struct.
#[test]
fn an_untagged_struct_variant_leaves_a_none_field_out() {
    assert_eq!(
        new(&PlainBounds {
            min: Some(1),
            max: None
        }),
        r#"{"min":1}"#
    );
    let range = Bounds::Range {
        min: Some(1),
        max: None,
    };
    assert_eq!(new(&range), r#"{"min":1}"#);
}
