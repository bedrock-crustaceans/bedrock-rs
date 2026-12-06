//! `flatten`: a flattened struct, option, map, type parameter or enum writes its members in
//! its place in the owner's object.

use bedrock_addon_json::{EncodeError, Members, ToJson, ToJsonMembers, Unrepresentable, Writing};
use bedrock_addon_macros::Json;
use indexmap::IndexMap;

use super::{Base, Inner, Kept, Kind, Wrapper, both_backends, both_backends_with, new, refusal};

#[derive(Debug, Default, Json)]
struct Middle {
    m: i32,
    #[schema(flatten)]
    base: Base,
}

#[derive(Debug, Default, Json)]
struct Flat {
    id: String,
    #[schema(flatten)]
    middle: Middle,
    #[schema(flatten)]
    maybe: Option<Other>,
    tail: bool,
}

#[derive(Debug, Default, Json)]
struct Other {
    o: i32,
}

#[test]
fn a_flattened_struct_writes_its_members_in_its_place_nested_too() {
    let flat = Flat {
        id: "x".into(),
        middle: Middle {
            m: 1,
            base: Base { a: 2, b: None },
        },
        maybe: None,
        tail: true,
    };
    assert_eq!(
        both_backends(&flat),
        r#"{"id":"x","m":1,"a":2,"tail":true}"#
    );
}

#[test]
fn a_flattened_option_writes_its_value_members_or_none() {
    let flat = Flat {
        maybe: Some(Other { o: 3 }),
        ..Flat::default()
    };
    assert_eq!(
        both_backends(&flat),
        r#"{"id":"","m":0,"a":0,"o":3,"tail":false}"#
    );
}

#[derive(Debug, Default, Json)]
struct WithMap {
    first: i32,
    #[schema(flatten)]
    rest: IndexMap<String, i32>,
    last: i32,
}

#[test]
fn a_flattened_map_writes_its_entries_in_its_place() {
    let with = WithMap {
        first: 1,
        rest: [("x".to_owned(), 2), ("y".to_owned(), 3)]
            .into_iter()
            .collect(),
        last: 4,
    };
    assert_eq!(both_backends(&with), r#"{"first":1,"x":2,"y":3,"last":4}"#);
}

#[test]
fn a_member_written_twice_into_one_object_is_refused_on_both_backends() {
    // A flattened map's entry named like a member of the owner.
    let with = WithMap {
        first: 1,
        rest: [("first".to_owned(), 2)].into_iter().collect(),
        last: 4,
    };
    assert_eq!(
        refusal(&with, Writing::REAL),
        ("first".to_owned(), Unrepresentable::Unsupported)
    );
    // A flattened struct's member named like another flattened one's.
    let flat = Flat {
        maybe: Some(Other { o: 3 }),
        middle: Middle {
            base: Base { a: 1, b: None },
            ..Middle::default()
        },
        ..Flat::default()
    };
    let twice = Twice {
        base: flat.middle.base,
        again: Base { a: 2, b: None },
    };
    assert_eq!(
        refusal(&twice, Writing::REAL),
        ("a".to_owned(), Unrepresentable::Unsupported)
    );
}

#[derive(Debug, Default, Json)]
struct Twice {
    #[schema(flatten)]
    base: Base,
    #[schema(flatten)]
    again: Base,
}

#[test]
fn a_flattened_type_parameter_writes_the_members_of_its_type() {
    let wrapper = Wrapper {
        name: "w".into(),
        inner: Base { a: 1, b: Some(2) },
    };
    assert_eq!(both_backends(&wrapper), r#"{"name":"w","a":1,"b":2}"#);
}

#[derive(Debug, Json)]
struct Tagged {
    id: i32,
    #[schema(flatten)]
    kind: Kind,
    after: bool,
}

#[test]
fn a_flattened_internally_tagged_enum_writes_its_tag_then_its_variant() {
    let sized = Tagged {
        id: 1,
        kind: Kind::Sized {
            size: 2,
            label: Some("l".into()),
        },
        after: true,
    };
    assert_eq!(
        both_backends(&sized),
        r#"{"id":1,"kind":"sized","size":2,"label":"l","after":true}"#
    );
    let wrapped = Tagged {
        kind: Kind::Wrapped(Base { a: 3, b: Some(4) }),
        ..sized
    };
    assert_eq!(
        both_backends(&wrapped),
        r#"{"id":1,"kind":"wrapped","a":3,"b":4,"after":true}"#
    );
}

#[test]
fn a_flattened_tagged_enum_in_a_flattened_variant_writes_both_tags() {
    let deeper = Tagged {
        id: 1,
        kind: Kind::Deeper(Inner::Leaf { v: 4 }),
        after: true,
    };
    // Both tags are written, the inner one too.
    assert_eq!(
        both_backends_with(&deeper, Writing::REAL),
        r#"{"id":1,"kind":"deeper","inner":"Leaf","v":4,"after":true}"#
    );
}

#[test]
fn a_flattened_unit_variant_writes_its_tag() {
    let plain = Tagged {
        id: 1,
        kind: Kind::Plain,
        after: false,
    };
    // A flattened unit variant writes its tag.
    assert_eq!(
        both_backends_with(&plain, Writing::REAL),
        r#"{"id":1,"kind":"plain","after":false}"#
    );
}

#[test]
fn a_none_in_a_flattened_newtype_variant_is_left_out() {
    let wrapped = Tagged {
        id: 1,
        kind: Kind::Wrapped(Base { a: 3, b: None }),
        after: true,
    };
    // The `None` of a struct a flattened newtype variant holds is left out.
    assert_eq!(
        both_backends_with(&wrapped, Writing::REAL),
        r#"{"id":1,"kind":"wrapped","a":3,"after":true}"#
    );
}

#[test]
fn a_none_in_a_flattened_variant_is_left_out() {
    let sized = Tagged {
        id: 1,
        kind: Kind::Sized {
            size: 2,
            label: None,
        },
        after: true,
    };
    // The `None` of a variant is left out.
    assert_eq!(
        both_backends_with(&sized, Writing::REAL),
        r#"{"id":1,"kind":"sized","size":2,"after":true}"#
    );
}

#[derive(Debug, Json)]
#[repr(u8)]
enum Payload {
    #[schema(rename = "minecraft:a")]
    A(Base),
    #[schema(rename = "minecraft:b")]
    B { x: i32 },
}

#[derive(Debug, Json)]
struct Keyed {
    format: i32,
    #[schema(flatten)]
    payload: Payload,
}

#[test]
fn a_flattened_externally_tagged_enum_writes_its_variant_as_a_member() {
    let a = Keyed {
        format: 1,
        payload: Payload::A(Base { a: 2, b: None }),
    };
    assert_eq!(both_backends(&a), r#"{"format":1,"minecraft:a":{"a":2}}"#);
    let b = Keyed {
        format: 1,
        payload: Payload::B { x: 3 },
    };
    assert_eq!(both_backends(&b), r#"{"format":1,"minecraft:b":{"x":3}}"#);
}

// The members of a flattened value, written by hand.

#[test]
fn a_struct_writes_its_members_into_an_object_its_owner_opened() {
    /// An owner that opens the object and writes a derived struct's members into it.
    struct Owner(Base);

    impl ToJson for Owner {
        fn write_to(&self, w: &mut bedrock_addon_json::Writer) -> Result<(), EncodeError> {
            w.begin_object()?;
            let mut object = Members::new(<Base as ToJsonMembers>::KEEPS_UNKNOWN);
            object.key(w, "own")?;
            w.bool(true)?;
            self.0.write_members(w, &mut object)?;
            object.finish(w, &[])?;
            w.end_object()
        }
    }

    assert_eq!(new(&Owner(Base { a: 1, b: None })), r#"{"own":true,"a":1}"#);
}

#[test]
fn keeps_unknown_says_whether_a_struct_or_what_it_flattens_holds_unknown_members() {
    const {
        assert!(!<Base as ToJsonMembers>::KEEPS_UNKNOWN);
        assert!(<Kept as ToJsonMembers>::KEEPS_UNKNOWN);
        assert!(<Wrapper<Kept> as ToJsonMembers>::KEEPS_UNKNOWN);
    }
}
