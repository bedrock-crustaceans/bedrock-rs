//! Expansion tests for the `Described` impl every derive emits: the
//! descriptor of toys for each kind of struct, each tagging of an enum, flattening, skips,
//! presence, constraints, generics and recursion, each a golden value.
#![allow(dead_code, reason = "the toys are only described, never built")]

use bedrock_addon_core::schema::Schema;
use bedrock_addon_derive::{Components, Json};
use bedrock_addon_json::Value;
use bedrock_addon_json::descriptor::{
    Described, Descriptor, Form, Kind, Presence, Repr, Scalar, Special,
};
use indexmap::IndexMap;

#[derive(Json)]
struct Named {
    id: u32,
    #[schema(rename = "display")]
    label: String,
    note: Option<String>,
    #[schema(default)]
    count: i64,
    #[schema(alias = "old")]
    new: bool,
}

#[test]
fn a_named_struct_lists_its_fields_in_order() {
    let fields = Named::DESCRIPTOR.fields();
    let names: Vec<_> = fields.iter().map(|f| f.name).collect();
    assert_eq!(names, ["id", "display", "note", "count", "new"]);
    let presence: Vec<_> = fields.iter().map(|f| f.presence).collect();
    assert_eq!(
        presence,
        [
            Presence::Required,
            Presence::Required,
            Presence::Optional,
            Presence::Default,
            Presence::Required
        ]
    );
    assert_eq!(fields[4].aliases, ["old"]);
    assert!(
        Named::DESCRIPTOR.name.ends_with("::Named"),
        "{}",
        Named::DESCRIPTOR.name
    );
    let Kind::Struct(shape) = Named::DESCRIPTOR.kind else {
        panic!("a struct");
    };
    assert_eq!((shape.form, shape.transparent), (Form::Named, false));
}

#[test]
fn a_field_links_to_the_descriptor_of_its_type() {
    let fields = Named::DESCRIPTOR.fields();
    assert!(fields[0].descriptor().is::<u32>());
    assert!(matches!(
        fields[0].descriptor().kind,
        Kind::Scalar(Scalar::U32)
    ));
    assert!(fields[2].descriptor().is::<Option<String>>());
    assert!(matches!(fields[2].descriptor().kind, Kind::Option(_)));
}

#[derive(Json)]
#[schema(rename_all = "camelCase")]
struct Renamed {
    hud_range: u8,
    #[schema(rename = "Other")]
    other_name: u8,
}

#[test]
fn rename_all_names_the_members() {
    let names: Vec<_> = Renamed::DESCRIPTOR
        .fields()
        .iter()
        .map(|f| f.name)
        .collect();
    assert_eq!(names, ["hudRange", "Other"]);
    assert_eq!(Renamed::DESCRIPTOR.fields()[0].rust_name, "hud_range");
}

#[derive(Json)]
struct Skips {
    kept: u8,
    #[schema(skip)]
    never: u8,
    #[schema(skip_read, default)]
    written: u8,
    #[schema(skip_write)]
    read: u8,
}

#[test]
fn skips_say_which_side_leaves_the_field_out() {
    let flags: Vec<_> = Skips::DESCRIPTOR
        .fields()
        .iter()
        .map(|f| (f.skip_read, f.skip_write))
        .collect();
    assert_eq!(
        flags,
        [(false, false), (true, true), (true, false), (false, true)]
    );
}

/// A type with no descriptor, behind a skipped field: the descriptor needs none.
struct NotDescribed;

#[derive(Json)]
struct SkipsAnUndescribedType {
    kept: u8,
    #[schema(skip)]
    cache: std::marker::PhantomData<NotDescribed>,
}

#[test]
fn a_skipped_field_needs_no_descriptor_for_its_type() {
    let fields = SkipsAnUndescribedType::DESCRIPTOR.fields();
    assert!(matches!(fields[1].descriptor().kind, Kind::Opaque));
    assert!(fields[0].descriptor().is::<u8>());
}

#[derive(Json)]
struct Inner {
    x: f32,
}

#[derive(Json)]
struct Flattened {
    id: u8,
    #[schema(flatten)]
    inner: Inner,
    #[schema(flatten)]
    maybe: Option<Inner>,
    #[schema(flatten)]
    rest: IndexMap<String, Value>,
}

#[test]
fn flatten_is_a_flag_of_the_field() {
    let flat: Vec<_> = Flattened::DESCRIPTOR
        .fields()
        .iter()
        .map(|f| f.flatten)
        .collect();
    assert_eq!(flat, [false, true, true, true]);
    let rest = &Flattened::DESCRIPTOR.fields()[3];
    assert!(matches!(rest.descriptor().kind, Kind::Map { .. }));
}

#[derive(Json)]
struct Pair(u8, String);

#[derive(Json)]
struct Marker;

#[derive(Json)]
#[schema(transparent)]
struct Id(String);

#[test]
fn tuple_unit_and_transparent_structs_have_their_form() {
    let form = |d: &Descriptor| match d.kind {
        Kind::Struct(s) => (s.form, s.transparent, s.fields.len()),
        _ => panic!("a struct"),
    };
    assert_eq!(form(Pair::DESCRIPTOR), (Form::Tuple, false, 2));
    assert_eq!(form(Marker::DESCRIPTOR), (Form::Unit, false, 0));
    assert_eq!(form(Id::DESCRIPTOR), (Form::Tuple, true, 1));
    let names: Vec<_> = Pair::DESCRIPTOR.fields().iter().map(|f| f.name).collect();
    assert_eq!(names, ["0", "1"]);
}

#[derive(Json)]
#[schema(rename_all = "snake_case")]
#[repr(u8)]
enum Slot {
    Head,
    #[schema(rename = "main")]
    MainHand,
}

#[test]
fn a_unit_enum_is_its_names() {
    assert_eq!(Slot::DESCRIPTOR.constraints.names, ["head", "main"]);
    let variants = Slot::DESCRIPTOR.variants();
    assert_eq!(variants[1].rust_name, "MainHand");
    assert_eq!(variants[1].form, Form::Unit);
}

#[derive(Json)]
#[repr(u8)]
enum External {
    Plain,
    Newtype(u32),
    Struct { a: u8, b: Option<u8> },
}

#[derive(Json)]
#[schema(tag = "type")]
#[repr(u8)]
enum Internal {
    A(Inner),
    B { y: u8 },
}

#[derive(Json)]
#[schema(tag = "t", content = "c")]
#[repr(u8)]
enum Adjacent {
    A(u8),
    B,
}

#[derive(Json)]
#[schema(untagged)]
#[repr(u8)]
enum Untagged {
    Number(f64),
    Text(String),
    Object { id: u8 },
}

#[test]
fn every_tagging_of_an_enum_is_told() {
    let repr = |d: &Descriptor| match d.kind {
        Kind::Enum(e) => e.repr,
        _ => panic!("an enum"),
    };
    assert_eq!(repr(External::DESCRIPTOR), Repr::External);
    assert_eq!(repr(Internal::DESCRIPTOR), Repr::Internal { tag: "type" });
    assert_eq!(
        repr(Adjacent::DESCRIPTOR),
        Repr::Adjacent {
            tag: "t",
            content: "c"
        }
    );
    assert_eq!(repr(Untagged::DESCRIPTOR), Repr::Untagged);
    let forms: Vec<_> = External::DESCRIPTOR
        .variants()
        .iter()
        .map(|v| v.form)
        .collect();
    assert_eq!(forms, [Form::Unit, Form::Tuple, Form::Named]);
    assert!(
        External::DESCRIPTOR.constraints.names.is_empty(),
        "names are for unit-only enums"
    );
    let payload = &External::DESCRIPTOR.variants()[1].fields[0];
    assert!(matches!(
        payload.descriptor().kind,
        Kind::Scalar(Scalar::U32)
    ));
}

#[derive(Json)]
struct Wrapper<T> {
    value: T,
    list: Vec<T>,
}

#[test]
fn a_generic_type_links_to_its_parameters_descriptor() {
    let value = &Wrapper::<u8>::DESCRIPTOR.fields()[0];
    assert!(value.descriptor().is::<u8>());
    let other = Wrapper::<String>::DESCRIPTOR;
    assert!(!other.is::<Wrapper<u8>>() && other.is::<Wrapper<String>>());
    assert_eq!(
        other.name,
        Wrapper::<u8>::DESCRIPTOR.name,
        "the Rust path has no arguments"
    );
    let list = &other.fields()[1];
    let Kind::List(element) = list.descriptor().kind else {
        panic!("a list");
    };
    assert!(element().is::<String>());
}

#[test]
fn a_generic_type_names_its_arguments_beside_its_path() {
    let (bytes, text) = (Wrapper::<u8>::DESCRIPTOR, Wrapper::<String>::DESCRIPTOR);
    assert_eq!(bytes.args.len(), 1);
    assert!(bytes.args[0]().is::<u8>());
    assert!(text.args[0]().is::<String>());
    assert!(Named::DESCRIPTOR.args.is_empty());
}

#[derive(Json)]
struct Tree {
    name: String,
    children: Vec<Tree>,
    parent: Option<Box<Tree>>,
}

#[test]
fn a_type_that_holds_itself_is_described_through_links() {
    let children = &Tree::DESCRIPTOR.fields()[1];
    let Kind::List(element) = children.descriptor().kind else {
        panic!("a list");
    };
    assert!(element().is::<Tree>());
    let Kind::Option(boxed) = Tree::DESCRIPTOR.fields()[2].descriptor().kind else {
        panic!("an option");
    };
    let Kind::Pointer(target) = boxed().kind else {
        panic!("a pointer");
    };
    assert!(target().is::<Tree>());
}

#[derive(Json)]
struct Constrained {
    #[schema(min = 0, below = 10.5)]
    low: u8,
    #[schema(fallback = 1.0, min = -1.5, max = 4)]
    speed: Option<f32>,
    #[schema(fallback = "none", min_len = 1, max_len = 8)]
    name: Option<String>,
    #[schema(fallback = false, multiple_of = 0.25)]
    flag: Option<f64>,
    #[schema(fallback = -3, above = -10, below = 100)]
    delta: Option<i32>,
    #[schema(fallback = i32::MAX)]
    computed: Option<i32>,
}

#[test]
fn constraints_are_the_json_level_keys() {
    let fields = Constrained::DESCRIPTOR.fields();
    let c = |i: usize| fields[i].constraints;
    assert_eq!((c(0).min, c(0).below), (Some(0.0), Some(10.5)));
    assert_eq!(
        (c(1).min, c(1).max, c(1).fallback),
        (Some(-1.5), Some(4.0), Some("1.0"))
    );
    assert_eq!(
        (c(2).min_len, c(2).max_len, c(2).fallback),
        (Some(1), Some(8), Some("\"none\""))
    );
    assert_eq!(
        (c(3).multiple_of, c(3).fallback),
        (Some(0.25), Some("false"))
    );
    assert_eq!(
        (c(4).fallback, c(4).above, c(4).below),
        (Some("-3"), Some(-10.0), Some(100.0))
    );
    assert_eq!(c(5).fallback, None, "a fallback only Rust can compute");
    assert_eq!(c(0).max, None);
}

#[derive(Json)]
#[schema(transparent)]
struct Speed(#[schema(min = 0.0, max = 2)] f32);

#[test]
fn a_transparent_newtype_carries_its_fields_range() {
    assert_eq!(Speed::DESCRIPTOR.constraints.min, Some(0.0));
    assert_eq!(Speed::DESCRIPTOR.constraints.max, Some(2.0));
}

/// A type with no writer and no descriptor of its own.
struct Foreign;

impl From<String> for Foreign {
    fn from(_: String) -> Self {
        Self
    }
}

impl From<&Foreign> for String {
    fn from(_: &Foreign) -> Self {
        String::new()
    }
}

#[derive(Json)]
struct Proxied {
    #[schema(via = String)]
    name: Foreign,
    #[schema(write_with = foreign_text)]
    raw: Foreign,
}

#[test]
fn a_via_field_links_to_the_proxys_descriptor() {
    let fields = Proxied::DESCRIPTOR.fields();
    assert!(fields[0].via);
    assert!(fields[0].descriptor().is::<String>());
    assert!(!fields[1].via);
    assert!(matches!(fields[1].descriptor().kind, Kind::Opaque));
}

#[derive(Json)]
#[schema(via = String)]
struct ProxiedContainer(u8);

impl From<String> for ProxiedContainer {
    fn from(text: String) -> Self {
        Self(u8::try_from(text.len()).unwrap_or(u8::MAX))
    }
}

impl From<&ProxiedContainer> for String {
    fn from(value: &ProxiedContainer) -> Self {
        value.0.to_string()
    }
}

#[test]
fn a_proxied_type_is_described_as_its_proxy_under_its_own_name() {
    let descriptor = ProxiedContainer::DESCRIPTOR;
    assert!(descriptor.is::<ProxiedContainer>());
    assert!(descriptor.name.ends_with("::ProxiedContainer"));
    assert!(matches!(descriptor.kind, Kind::Scalar(Scalar::String)));
    assert!(descriptor.via, "a proxied type says so");
    assert!(!String::DESCRIPTOR.via);
    assert!(!Untyped::DESCRIPTOR.via);
}

/// A marker that is no wire type: it implements neither `Described` nor `ToJson`.
struct NoWireType;

#[derive(Json)]
struct Untyped {
    any: Value,
}

#[test]
fn the_untyped_value_is_a_special_leaf() {
    let any = Untyped::DESCRIPTOR.fields()[0].descriptor();
    assert_eq!(any.special, Some(Special::Value));
    assert!(any.is::<Value>());
}

#[derive(Schema, Clone, Debug, PartialEq)]
struct Door {
    #[schema(fallback = 0)]
    priority: Option<i32>,
    #[schema(fallback = 1.0, min = 0.0, since_format = "1.21.60")]
    speed: Option<f32>,
}

#[test]
fn a_schema_type_is_described_beside_its_rows() {
    let fields = Door::DESCRIPTOR.fields();
    assert_eq!(fields[1].constraints.min, Some(0.0));
    assert_eq!(fields[1].constraints.fallback, Some("1.0"));
    assert_eq!(fields[0].presence, Presence::Optional);
}

#[derive(Json)]
struct Friction(f32);

/// An older version's component enum: `From` impls and no table, so no component keys.
#[derive(Components)]
#[component(from_only, unknown = Unknown)]
enum OlderComponent {
    Friction(Friction),
    Unknown(Value),
}

#[test]
fn a_component_enum_is_an_external_enum_over_its_payloads() {
    let Kind::Enum(shape) = OlderComponent::DESCRIPTOR.kind else {
        panic!("an enum");
    };
    assert_eq!(shape.repr, Repr::External);
    let names: Vec<_> = shape
        .variants
        .iter()
        .map(|v| (v.name, v.rust_name))
        .collect();
    assert_eq!(names, [("Friction", "Friction"), ("Unknown", "Unknown")]);
    assert!(shape.variants[0].fields[0].descriptor().is::<Friction>());
    assert_eq!(
        shape.variants[1].fields[0].descriptor().special,
        Some(Special::Value)
    );
}

/// The engines of a field and of a variant are linked as `Facts`.
#[derive(Schema)]
#[schema(tag = "kind")]
#[repr(u8)]
enum Engines {
    #[schema(until_engine = "1.26.45")]
    Old {
        #[schema(since_engine = "1.21.0")]
        size: Option<i32>,
        plain: Option<i32>,
    },
    #[schema(since_engine = "1.26.45")]
    New,
    Always,
}

#[test]
fn engines_are_linked_from_the_variant_and_the_field() {
    use bedrock_addon_core::schema::{Facts, VersionRange};
    use bedrock_addon_core::version::FormatVersion;
    let variants = Engines::DESCRIPTOR.variants();
    let engines: Vec<_> = variants
        .iter()
        .map(|variant| Facts::of(variant.ext).engines)
        .collect();
    let v = FormatVersion::new(1, 26, 45);
    assert_eq!(engines[0], VersionRange::below(v));
    assert_eq!(engines[1], VersionRange::since(v));
    assert_eq!(engines[2], VersionRange::default());
    assert!(
        variants[2].ext.is_none(),
        "a variant of every engine links nothing"
    );
    let fields = variants[0].fields;
    assert_eq!(
        Facts::of(fields[0].ext).engines,
        VersionRange::since(FormatVersion::new(1, 21, 0))
    );
    assert!(fields[1].ext.is_none());
}

/// `Foreign` as its text, the hand writer a field names.
fn foreign_text(
    _: &Foreign,
    w: &mut bedrock_addon_json::Writer,
) -> Result<(), bedrock_addon_json::EncodeError> {
    w.write("foreign")
}

#[derive(Json)]
struct HandWritten {
    shown: u8,
    #[schema(write_with = foreign_text)]
    raw: Foreign,
    #[schema(omit_empty)]
    list: Vec<u8>,
}

#[test]
fn a_field_written_by_a_function_links_to_the_opaque_leaf() {
    let fields = HandWritten::DESCRIPTOR.fields();
    assert!(fields[0].descriptor().is::<u8>());
    assert!(!fields[1].via);
    assert!(matches!(fields[1].descriptor().kind, Kind::Opaque));
    assert!(fields[2].descriptor().is::<Vec<u8>>());
}

/// A container written by a function: its descriptor links no field, so the marker need not
/// be described.
#[derive(Json)]
#[schema(write_with = bedrock_addon_json::refused)]
struct WrittenOver<K: 'static> {
    held: std::marker::PhantomData<fn() -> K>,
}

#[test]
fn a_type_written_by_a_function_is_opaque_and_does_not_bound_its_parameters() {
    let descriptor = WrittenOver::<NoWireType>::DESCRIPTOR;
    assert!(descriptor.is::<WrittenOver<NoWireType>>());
    assert!(matches!(descriptor.kind, Kind::Opaque));
}

#[derive(Json)]
struct Defaults {
    #[schema(default = 55)]
    int: i32,
    #[schema(default = true)]
    flag: bool,
    #[schema(default = -2.5)]
    real: f64,
    #[schema(default = "a \"b\"")]
    text: String,
    #[schema(default)]
    of_type: Vec<u8>,
    #[schema(default = Vec::new())]
    expression: Vec<u8>,
    none: Option<u8>,
}

#[test]
fn a_literal_default_is_linked_as_json_text() {
    let defaults: Vec<_> = Defaults::DESCRIPTOR
        .fields()
        .iter()
        .map(|field| field.default)
        .collect();
    assert_eq!(
        defaults,
        [
            Some("55"),
            Some("true"),
            Some("-2.5"),
            Some(r#""a \"b\"""#),
            None,
            None,
            None
        ]
    );
}
