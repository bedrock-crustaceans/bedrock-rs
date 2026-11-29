//! The leaf descriptors, and a descriptor a derive would write for a type that holds itself.

use std::any::TypeId;
use std::borrow::Cow;

use indexmap::IndexMap;

use super::*;
use crate::Value;

/// A struct that holds itself in a list, described as a derive writes it.
#[allow(dead_code, reason = "described, never built")]
struct Tree {
    children: Vec<Tree>,
    label: Option<String>,
}

/// What a crate family links to a field.
#[derive(Debug, PartialEq)]
struct Row {
    since: u32,
}

static LABEL_ROW: Row = Row { since: 7 };

impl Described for Tree {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "crate::Tree",
        type_id: TypeId::of::<Self>,
        kind: Kind::Struct(Struct {
            fields: &[
                Field {
                    name: "children",
                    rust_name: "children",
                    presence: Presence::Default,
                    descriptor: descriptor_of::<Vec<Tree>>,
                    constraints: Constraints {
                        max_len: Some(4),
                        ..Constraints::NONE
                    },
                    ..Field::EMPTY
                },
                Field {
                    name: "name",
                    rust_name: "label",
                    aliases: &["label"],
                    presence: Presence::Optional,
                    descriptor: descriptor_of::<Option<String>>,
                    ext: Some(&LABEL_ROW),
                    ..Field::EMPTY
                },
            ],
            ..Struct::EMPTY
        }),
        ..Descriptor::EMPTY
    };
}

#[test]
fn a_type_that_holds_itself_is_described_through_its_links() {
    let tree = Tree::DESCRIPTOR;
    assert!(tree.is::<Tree>());
    let [children, label] = tree.fields() else {
        panic!("two fields")
    };
    let Kind::List(element) = children.descriptor().kind else {
        panic!("a list")
    };
    assert!(element().is::<Tree>());
    assert_eq!(children.constraints.max_len, Some(4));
    assert_eq!((label.name, label.rust_name), ("name", "label"));
    assert_eq!(label.presence, Presence::Optional);
    let row = label.ext.and_then(|ext| ext.downcast_ref::<Row>());
    assert_eq!(row, Some(&Row { since: 7 }));
    assert!(Tree::DESCRIPTOR.variants().is_empty());
}

#[test]
fn a_leaf_is_described_by_its_kind() {
    assert!(matches!(f32::DESCRIPTOR.kind, Kind::Scalar(Scalar::F32)));
    assert!(matches!(
        String::DESCRIPTOR.kind,
        Kind::Scalar(Scalar::String)
    ));
    assert!(matches!(
        <Cow<'static, str>>::DESCRIPTOR.kind,
        Kind::Pointer(inner) if inner().is::<str>()
    ));
    assert!(matches!(
        <Option<u8>>::DESCRIPTOR.kind,
        Kind::Option(inner) if inner().is::<u8>()
    ));
    assert!(matches!(
        <[u8; 3]>::DESCRIPTOR.kind,
        Kind::Array { len: 3, element } if element().is::<u8>()
    ));
    assert!(matches!(
        <IndexMap<String, bool>>::DESCRIPTOR.kind,
        Kind::Map { key, value } if key().is::<String>() && value().is::<bool>()
    ));
    let Kind::Tuple(fields) = <(u8, String)>::DESCRIPTOR.kind else {
        panic!("a tuple")
    };
    assert!(fields[0]().is::<u8>() && fields[1]().is::<String>());
    assert_eq!(Value::DESCRIPTOR.special, Some(Special::Value));
    assert!(matches!(Value::DESCRIPTOR.kind, Kind::Value));
    assert!(matches!(
        bytes::Bytes::DESCRIPTOR.kind,
        Kind::List(element) if element().is::<u8>()
    ));
}

#[test]
fn two_instances_of_a_generic_are_told_apart_by_their_type() {
    assert!(<Vec<u8>>::DESCRIPTOR.is::<Vec<u8>>());
    assert!(!<Vec<u16>>::DESCRIPTOR.is::<Vec<u8>>());
    assert_eq!(<Vec<u8>>::DESCRIPTOR.name, <Vec<u16>>::DESCRIPTOR.name);
}

#[test]
fn the_empty_descriptor_is_the_descriptor_of_no_type() {
    assert!(!Descriptor::EMPTY.is::<()>());
    assert!(<()>::DESCRIPTOR.is::<()>());
}

#[test]
fn the_empty_field_is_required_and_opaque() {
    let field = Field::EMPTY;
    assert_eq!(field.presence, Presence::Required);
    assert!(matches!(field.descriptor().kind, Kind::Opaque));
    assert_eq!(field.constraints, Constraints::default());
}
