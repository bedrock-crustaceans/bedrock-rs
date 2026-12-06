//! The derive on a generic type: each impl bounds the type parameters by what the fields' types
//! need (`FromJson` for the read, `SchemaFields` for the check and the trigger list,
//! `MolangFields` for the Molang walk).

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::read::{Node, Read};
use bedrock_addon_core::schema::{FromJson, Schema, SchemaCx};
use bedrock_addon_core::shared::EventTrigger;
use bedrock_addon_core::versioning::Reading;
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::{Value, from_str_jsonc};

/// `{"weight", "data"}`, the weight bound to 1 or more.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Weighted<T> {
    #[schema(min = 1)]
    pub weight: u32,
    pub data: T,
}

/// A value and the triggers a list of it holds.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Slots<T> {
    pub on_fill: Option<EventTrigger>,
    pub items: Vec<T>,
    pub extra: Option<T>,
}

/// A struct nothing is required of, so it has a `Default`.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Maybe<T> {
    pub value: Option<T>,
}

/// A transparent newtype around its parameter.
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(transparent)]
pub struct Wrapped<T>(pub T);

/// A name and whatever else the parameter reads from the same object.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Beside<T> {
    pub name: String,
    #[schema(flatten)]
    pub rest: T,
}

#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(untagged)]
#[repr(u8)]
pub enum OneOf<A, B> {
    Left(A),
    Right(B),
}

#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(tag = "kind")]
#[repr(u8)]
pub enum Tagged<T> {
    #[schema(rename = "one")]
    One { value: T },
    #[schema(rename = "none")]
    None,
}

#[derive(Clone, Debug, PartialEq, Schema)]
#[repr(u8)]
pub enum External<T> {
    #[schema(rename = "wrap")]
    Wrap(T),
    #[schema(rename = "plain")]
    Plain,
}

fn read<T: FromJson>(text: &str) -> (Option<T>, Diagnostics) {
    let json: Value = from_str_jsonc(text).unwrap();
    let mut found = Diagnostics::default();
    let value = {
        let mut reader = Read::new(Reading::DOCUMENT, &mut found);
        T::from_json(&Node::new(&json, JsonPath::new()), &mut reader)
    };
    (value, found)
}

fn told(found: &Diagnostics) -> Vec<String> {
    found
        .iter()
        .map(|d| format!("{} {}", d.code.id(), d.location.json_path))
        .collect()
}

#[test]
fn a_generic_struct_reads_its_parameter_as_its_field() {
    let (value, found) = read::<Weighted<String>>(r#"{"weight": 3, "data": "x"}"#);
    assert_eq!(
        value,
        Some(Weighted {
            weight: 3,
            data: "x".to_owned()
        })
    );
    assert!(found.is_empty());
    // A list of them: the instantiation is the list's.
    let (value, _) = read::<Vec<Weighted<Vec<u8>>>>(
        r#"[{"weight": 1, "data": [1, 2]}, {"weight": 2, "data": []}]"#,
    );
    assert_eq!(value.map(|list| list.len()), Some(2));
}

#[test]
fn the_findings_of_a_generic_structs_parameter_are_told_at_its_member() {
    let (value, found) = read::<Weighted<u8>>(r#"{"weight": 3, "data": "x"}"#);
    assert_eq!(value, None);
    assert_eq!(told(&found), ["core/invalid_type data"]);
}

#[test]
fn a_generic_struct_names_what_is_missing_and_what_is_unknown() {
    let (value, found) = read::<Weighted<u8>>(r#"{"weight": 3, "zz": 1}"#);
    assert_eq!(value, None);
    assert_eq!(
        told(&found),
        [
            "core/unrecognized_field zz",
            "core/missing_required_field data"
        ]
    );
}

#[test]
fn a_generic_struct_checks_its_bounds_and_walks_into_its_parameter() {
    let mut value = Weighted {
        weight: 0,
        data: Weighted {
            weight: 0,
            data: 1u8,
        },
    };
    let mut out = Diagnostics::default();
    let mut cx = SchemaCx::new(Reading::DOCUMENT, JsonPath::new(), &mut out);
    value.check(&mut cx);
    assert_eq!(
        told(&out),
        [
            "core/invalid_value weight",
            "core/invalid_value data/weight"
        ]
    );
}

#[test]
fn a_generic_struct_lists_the_triggers_of_its_parameter() {
    assert_eq!(Slots::<u8>::triggers(), ["on_fill"]);
    assert_eq!(Weighted::<Slots<u8>>::triggers(), ["data.on_fill"]);
    assert_eq!(
        Slots::<Slots<u8>>::triggers(),
        ["on_fill", "items[].on_fill", "extra.on_fill"]
    );
}

#[test]
fn a_generic_struct_with_nothing_required_has_a_default() {
    assert_eq!(Maybe::<u8>::default(), Maybe { value: None });
    let (value, _) = read::<Maybe<u8>>("{}");
    assert_eq!(value, Some(Maybe::default()));
}

#[test]
fn a_generic_struct_reads_a_flattened_parameter_from_its_own_object() {
    let (value, found) = read::<Beside<Maybe<u8>>>(r#"{"name": "a", "value": 3}"#);
    assert_eq!(
        value,
        Some(Beside {
            name: "a".to_owned(),
            rest: Maybe { value: Some(3) }
        })
    );
    assert!(found.is_empty());
}

#[test]
fn what_neither_a_generic_struct_nor_its_flattened_parameter_reads_is_told_by_the_owner() {
    let (value, found) = read::<Beside<Maybe<u8>>>(r#"{"name": "a", "zz": 1}"#);
    assert_eq!(value.map(|beside| beside.rest), Some(Maybe { value: None }));
    assert_eq!(told(&found), ["core/unrecognized_field zz"]);
}

#[test]
fn a_generic_transparent_newtype_reads_as_its_parameter() {
    let (value, found) = read::<Wrapped<u8>>("7");
    assert_eq!(value, Some(Wrapped(7)));
    assert!(found.is_empty());
}

#[test]
fn a_generic_untagged_enum_takes_the_arm_the_value_fits() {
    let (value, _) = read::<OneOf<bool, String>>("true");
    assert_eq!(value, Some(OneOf::Left(true)));
    let (value, _) = read::<OneOf<bool, String>>(r#""x""#);
    assert_eq!(value, Some(OneOf::Right("x".to_owned())));
}

#[test]
fn a_generic_tagged_enum_reads_its_variant_beside_the_tag() {
    let (value, _) = read::<Tagged<u8>>(r#"{"kind": "one", "value": 4}"#);
    assert_eq!(value, Some(Tagged::One { value: 4 }));
    let (value, _) = read::<Tagged<u8>>(r#"{"kind": "none"}"#);
    assert_eq!(value, Some(Tagged::None));
}

#[test]
fn a_generic_externally_tagged_enum_reads_its_payload() {
    let (value, _) = read::<External<u8>>(r#"{"wrap": 4}"#);
    assert_eq!(value, Some(External::Wrap(4)));
    let (value, _) = read::<External<u8>>(r#""plain""#);
    assert_eq!(value, Some(External::Plain));
}
