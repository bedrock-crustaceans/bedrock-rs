//! The core types the derived `ToJson` cannot cover write as the reflective writers write
//! them: `Id`, `MolangList`, `Extra` and `UnknownMembers`, each in a struct with a hand
//! `ToJson` in the shape a derived one has (the one of unknown members derived), and checked
//! against the text they write.

use bedrock_addon_core::id::{BlockId, Id};
use bedrock_addon_core::molang::{Molang, MolangList, MolangSource};
use bedrock_addon_core::schema::{Json, write_value_with};
use bedrock_addon_json::descriptor::{Kind, Special};
use bedrock_addon_json::{Described, JsonKey, ToJson, Writer, to_text_with};
use bedrock_addon_json::{EncodeError, Unrepresentable, Value, WriteStyle, from_str_jsonc};
use bedrock_addon_json::{Extra, UnknownMembers};
use bedrock_addon_json::{Unknowns, Writing};
use indexmap::IndexMap;

fn block(text: &str) -> BlockId {
    Id::parse(text)
}

// ---- Id ---------------------------------------------------------------------------------------

#[derive(Debug)]
struct Ids {
    one: BlockId,
    many: Vec<BlockId>,
    named: IndexMap<String, BlockId>,
}

impl ToJson for Ids {
    fn write_to(&self, w: &mut Writer) -> Result<(), bedrock_addon_json::EncodeError> {
        w.begin_object()?;
        w.member("one", &self.one)?;
        w.member("many", &self.many)?;
        w.member("named", &self.named)?;
        w.end_object()
    }
}

fn ids() -> Ids {
    Ids {
        one: block("minecraft:stone"),
        // As written, never canonical: a bare name, another case, a malformed text.
        many: vec![block("STONE"), block("demo:ruby block"), block("")],
        named: IndexMap::from([("a".to_owned(), block("demo:ruby"))]),
    }
}

#[test]
fn an_identifier_is_written_as_the_text_it_was_read_as() {
    let text = to_text_with(&ids(), WriteStyle::COMPACT, Writing::REAL).unwrap();
    assert!(
        text.contains(r#""many":["STONE","demo:ruby block",""]"#),
        "{text}"
    );
}

#[test]
fn an_identifier_is_a_map_key_by_its_text() {
    let map: IndexMap<BlockId, u32> = IndexMap::from([(block("demo:b"), 1), (block("A"), 2)]);
    let text = to_text_with(&map, WriteStyle::COMPACT, Writing::REAL).unwrap();
    assert_eq!(text, r#"{"demo:b":1,"A":2}"#);
    assert_eq!(block("Demo:X").json_key(), "Demo:X");
}

#[test]
fn an_identifier_describes_a_string_and_its_kind() {
    let descriptor = <BlockId as Described>::DESCRIPTOR;
    assert!(descriptor.is::<BlockId>());
    assert!(matches!(descriptor.kind, Kind::Scalar(_)));
    let info = descriptor
        .ext
        .and_then(|ext| ext.downcast_ref::<bedrock_addon_core::id::IdKindInfo>())
        .expect("the kind of the identifier");
    assert_eq!(info.name, "block");
}

// ---- MolangList -------------------------------------------------------------------------------

#[derive(Debug)]
struct Lists {
    lists: Vec<MolangList>,
}

impl ToJson for Lists {
    fn write_to(&self, w: &mut Writer) -> Result<(), bedrock_addon_json::EncodeError> {
        w.begin_object()?;
        w.member("lists", &self.lists)?;
        w.end_object()
    }
}

fn expression(text: &str) -> Molang {
    Molang::Expr(MolangSource::string_without_context(text))
}

fn lists(lists: Vec<MolangList>) -> Lists {
    Lists { lists }
}

#[test]
fn a_molang_list_is_written_as_its_values() {
    let value = lists(vec![
        MolangList::One(Molang::Const(1.0)),
        MolangList::One(Molang::Const(0.1)),
        MolangList::One(Molang::Const(-3.5)),
        MolangList::One(Molang::Const(16_777_216.0)),
        MolangList::One(Molang::Bool(true)),
        MolangList::One(expression("query.life_time")),
        MolangList::Many(vec![
            MolangList::One(Molang::Const(2.0)),
            MolangList::Many(vec![MolangList::One(expression("v.a"))]),
            MolangList::Many(vec![]),
        ]),
    ]);
    let text = to_text_with(&value, WriteStyle::COMPACT, Writing::REAL).unwrap();
    assert_eq!(
        text,
        r#"{"lists":[1,0.1,-3.5,16777216.0,true,"query.life_time",[2,["v.a"],[]]]}"#
    );
}

#[test]
fn a_constant_is_the_token_an_author_writes() {
    let text = to_text_with(
        &lists(vec![
            MolangList::One(Molang::Const(1.0)),
            MolangList::One(Molang::Const(0.1)),
        ]),
        WriteStyle::COMPACT,
        Writing::REAL,
    )
    .unwrap();
    assert_eq!(text, r#"{"lists":[1,0.1]}"#);
}

/// A list refuses a constant that is not finite at the element (`lists/1/0`).
#[test]
fn a_molang_list_refuses_a_constant_that_is_not_finite_at_its_element() {
    for (bad, what) in [
        (f32::NAN, Unrepresentable::NaN),
        (f32::INFINITY, Unrepresentable::Infinity),
        (f32::NEG_INFINITY, Unrepresentable::NegativeInfinity),
    ] {
        let value = lists(vec![
            MolangList::One(Molang::Const(1.0)),
            MolangList::Many(vec![MolangList::One(Molang::Const(bad))]),
        ]);
        let new = to_text_with(&value, WriteStyle::COMPACT, Writing::REAL).unwrap_err();
        assert!(
            matches!(&new, EncodeError::NotRepresentable { at, what: w }
                if at.to_string() == "lists/1/0" && *w == what),
            "{new:?}"
        );
    }
}

#[test]
fn a_molang_bool_is_refused_where_the_writing_says_so() {
    let value = lists(vec![MolangList::Many(vec![
        MolangList::One(Molang::Const(1.0)),
        MolangList::One(Molang::Bool(false)),
    ])]);
    let strict = Writing::REAL.refusing_molang_bools();
    let refused = bedrock_addon_json::to_value(&value, strict).unwrap_err();
    let EncodeError::NotRepresentable { at, what } = refused else {
        panic!("{refused:?}")
    };
    assert_eq!(
        (at.to_string().as_str(), what),
        ("lists/0/1", Unrepresentable::Unsupported)
    );
}

#[test]
fn a_molang_list_describes_itself_as_the_special_leaf() {
    assert_eq!(
        <MolangList as Described>::DESCRIPTOR.special,
        Some(Special::MolangList)
    );
}

// ---- Extra and UnknownMembers -------------------------------------------------------------------

/// A struct that keeps unknown members: its own members, then the members of the field
/// inline.
#[derive(Debug, Json)]
struct Open {
    a: u32,
    #[schema(default)]
    b: Option<String>,
    #[schema(skip)]
    #[allow(
        dead_code,
        reason = "the mark of a struct that keeps its unknown members"
    )]
    extra: Extra,
    rest: UnknownMembers,
}

fn open(b: Option<&str>, rest: &[(&str, &str)]) -> Open {
    Open {
        a: 1,
        b: b.map(str::to_owned),
        extra: Extra::default(),
        rest: rest
            .iter()
            .map(|(key, json)| ((*key).to_owned(), from_str_jsonc(json).unwrap()))
            .collect(),
    }
}

#[test]
fn unknown_members_come_after_the_known_ones() {
    let value = open(Some("x"), &[("z", "[1, 2.5]"), ("y", r#"{"k": null}"#)]);
    let text = to_text_with(&value, WriteStyle::COMPACT, Writing::REAL).unwrap();
    assert_eq!(text, r#"{"a":1,"b":"x","z":[1,2.5],"y":{"k":null}}"#);
}

#[test]
fn an_absent_member_is_left_out_and_a_member_of_its_key_is_not_known_to_win() {
    // `b` is not written, so under `KnownWins` an unknown `b` is written.
    let value = open(None, &[("b", "7")]);
    let text = to_text_with(&value, WriteStyle::COMPACT, Writing::REAL).unwrap();
    assert_eq!(text, r#"{"a":1,"b":7}"#);
}

#[test]
fn a_typed_member_stands_over_an_unknown_one_of_its_key() {
    let value = open(Some("x"), &[("a", "99"), ("c", "true")]);
    let text = to_text_with(&value, WriteStyle::COMPACT, Writing::REAL).unwrap();
    assert_eq!(text, r#"{"a":1,"b":"x","c":true}"#);
}

#[test]
fn the_writing_may_refuse_an_unknown_member_named_like_a_member() {
    let named = open(None, &[("b", "7")]);
    let writing = Writing::REAL.unknown(Unknowns::NoneNamedKnown);
    let refused = bedrock_addon_json::to_value(&named, writing).unwrap_err();
    let EncodeError::NotRepresentable { at, .. } = refused else {
        panic!("{refused:?}")
    };
    assert_eq!(at.to_string(), "b");
    // One that is no member's name is written.
    let other = open(None, &[("c", "7")]);
    let text = bedrock_addon_json::to_text_with(&other, WriteStyle::COMPACT, writing).unwrap();
    assert_eq!(text, r#"{"a":1,"c":7}"#);
}

#[test]
fn the_writing_may_refuse_every_unknown_member() {
    let writing = Writing::REAL.unknown(Unknowns::Refused);
    let value = open(None, &[("c", "7")]);
    let refused = bedrock_addon_json::to_value(&value, writing).unwrap_err();
    let EncodeError::NotRepresentable { at, .. } = refused else {
        panic!("{refused:?}")
    };
    assert_eq!(at.to_string(), "c");
}

#[test]
fn the_members_alone_are_an_object_in_order() {
    let rest = open(None, &[("z", "1"), ("a", "2")]).rest;
    let text = to_text_with(&rest, WriteStyle::COMPACT, Writing::REAL).unwrap();
    assert_eq!(text, r#"{"z":1,"a":2}"#);
    let value = write_value_with(&rest, Writing::REAL).unwrap();
    assert_eq!(
        value,
        bedrock_addon_json::to_value(&rest, Writing::REAL).unwrap()
    );
    let _: &Value = &value;
}

#[test]
fn the_marker_and_the_members_describe_themselves_as_their_special_leaves() {
    assert_eq!(
        <Extra as Described>::DESCRIPTOR.special,
        Some(Special::Extra)
    );
    assert_eq!(
        <UnknownMembers as Described>::DESCRIPTOR.special,
        Some(Special::UnknownMembers)
    );
    assert_eq!(
        to_text_with(&Extra::default(), WriteStyle::COMPACT, Writing::REAL).unwrap(),
        "{}"
    );
}
