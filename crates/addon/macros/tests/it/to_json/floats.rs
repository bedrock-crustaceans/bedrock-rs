//! A float: the shortest decimal of its width, refused where JSON has no spelling for it; and a
//! Molang constant, written in the form it was read.

use bedrock_addon_core::molang::Molang;
use bedrock_addon_json::{Unrepresentable, Writing};
use bedrock_addon_macros::Json;
use indexmap::IndexMap;

use super::{both_backends, both_backends_with, new, refusal};

#[derive(Debug, Json)]
struct Floats {
    single: f32,
    double: f64,
    list: Vec<f32>,
}

/// A float of each width, alone and in a list.
fn floats() -> Floats {
    Floats {
        single: 0.1,
        double: 0.1,
        list: vec![1.0, 2.5],
    }
}

#[test]
fn a_float_is_the_shortest_decimal_of_its_width() {
    assert_eq!(
        both_backends(&floats()),
        r#"{"single":0.1,"double":0.1,"list":[1.0,2.5]}"#
    );
}

#[test]
fn a_whole_float_is_written_without_a_fraction_under_whole() {
    assert_eq!(
        both_backends_with(&floats(), Writing::WHOLE),
        r#"{"single":0.1,"double":0.1,"list":[1,2.5]}"#
    );
}

#[derive(Debug, Json)]
struct Tree {
    leaves: Vec<Leaf>,
    named: IndexMap<String, Leaf>,
}

#[derive(Debug, Json)]
struct Leaf {
    #[schema(rename = "minecraft:scale")]
    scale: f32,
}

#[test]
fn a_float_json_does_not_spell_is_refused_at_its_path() {
    let tree = Tree {
        leaves: vec![Leaf { scale: 1.0 }, Leaf { scale: f32::NAN }],
        named: IndexMap::new(),
    };
    let refused = refusal(&tree, Writing::REAL);
    assert_eq!(
        refused,
        ("leaves/1/minecraft:scale".to_owned(), Unrepresentable::NaN)
    );
    let tree = Tree {
        leaves: Vec::new(),
        named: [(
            "b".to_owned(),
            Leaf {
                scale: f32::INFINITY,
            },
        )]
        .into_iter()
        .collect(),
    };
    let refused = refusal(&tree, Writing::REAL);
    assert_eq!(
        refused,
        (
            "named/b/minecraft:scale".to_owned(),
            Unrepresentable::Infinity
        )
    );
}

#[derive(Debug, Json)]
struct Expressions {
    constant: Molang,
    whole: Molang,
    flag: Molang,
}

#[test]
fn a_molang_value_is_written_in_the_form_it_was_read() {
    // A constant as its token (a whole one without a fraction), under either
    // float rule.
    let expressions = Expressions {
        constant: Molang::Const(0.1),
        whole: Molang::Const(1.0),
        flag: Molang::Bool(true),
    };
    assert_eq!(
        both_backends(&expressions),
        r#"{"constant":0.1,"whole":1,"flag":true}"#
    );
    assert_eq!(
        both_backends_with(&expressions, Writing::WHOLE),
        r#"{"constant":0.1,"whole":1,"flag":true}"#
    );
}

/// A plain `f32` behind a transparent newtype, as a component payload holds it once its
/// wrapper goes.
#[derive(Debug, Json)]
#[schema(transparent)]
struct PlainTransparent(f32);

/// Plain floats in every place a member holds one.
#[derive(Debug, Json)]
struct PlainFloats {
    member: f32,
    optional: Option<f32>,
    list: Vec<f32>,
    newtype: PlainTransparent,
    optional_newtype: Option<PlainTransparent>,
    wide: f64,
}

#[test]
fn a_declared_f32_is_written_shortest_wherever_it_is_held() {
    assert_eq!(
        new(&PlainFloats {
            member: 0.1,
            optional: Some(2.0),
            list: vec![0.3, 1e20],
            newtype: PlainTransparent(0.4),
            optional_newtype: Some(PlainTransparent(0.6)),
            wide: 0.1,
        }),
        r#"{"member":0.1,"optional":2.0,"list":[0.3,1e20],"newtype":0.4,"optional_newtype":0.6,"wide":0.1}"#
    );
    assert_eq!(new(&PlainTransparent(2.0)), "2.0");
    assert_eq!(
        refusal(&PlainTransparent(f32::NAN), Writing::REAL).1,
        Unrepresentable::NaN
    );
}
