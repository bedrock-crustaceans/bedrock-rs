//! Expansion tests for `#[derive(MolangFields)]`: the walk it emits is the one `Schema` emits for
//! the same shape. Each toy is declared twice by `toys!`, once deriving `Json` and
//! `MolangFields` and once deriving `Schema`, and the paths each walk visits are compared.
#![allow(dead_code, reason = "the toys are only walked, never all built")]

use bedrock_addon_core::molang::{Molang, MolangFieldSpec, MolangFields, visit_fields_under};
use bedrock_addon_json::JsonPath;

/// Declares the toys, deriving `$derives`.
macro_rules! toys {
    ($($derives:ident),+) => {
    #[derive($($derives),+)]
    #[schema(rename_all = "camelCase")]
    pub struct Named {
        pub fire_rate: Option<Molang>,
        pub steps: Vec<Molang>,
        pub inner: Option<Inner>,
        #[schema(rename = "on")]
        pub condition: Molang,
        #[schema(skip)]
        pub hidden: u8,
        #[schema(flatten)]
        pub shared: Inner,
        pub label: Option<String>,
    }
    #[derive($($derives),+)]
    pub struct Inner {
        pub delay: Option<Molang>,
    }
    #[derive($($derives),+)]
    #[schema(transparent)]
    pub struct Wrapper(pub Inner);
    #[derive($($derives),+)]
    #[schema(untagged)]
    pub enum Loose {
        One(Inner),
        Many { first: Molang, rest: Vec<Molang> },
        Nothing,
    }
    #[derive($($derives),+)]
    pub enum External {
        Delay(Inner),
        Timed { seconds: Molang },
        Done,
    }
    #[derive($($derives),+)]
    #[schema(tag = "type")]
    pub enum Internal {
        Delay { seconds: Option<Molang> },
        Done,
    }
    #[derive($($derives),+)]
    pub enum Names {
        One,
        Two,
    }
    };
}

mod derived {
    use super::*;
    use bedrock_addon_derive::{Json, MolangFields};
    toys!(Clone, Debug, PartialEq, Json, MolangFields);
}

mod schema {
    use super::*;
    use bedrock_addon_derive::Schema;
    toys!(Clone, Debug, PartialEq, Schema);
}

/// The paths a walk of `value` visits, each with its spec's admission, in order.
fn walked<T: MolangFields>(value: &mut T) -> Vec<(String, String)> {
    let mut seen = Vec::new();
    visit_fields_under(
        value,
        &JsonPath::new(),
        &MolangFieldSpec::DEFAULT,
        |field| {
            seen.push((
                field.path.to_string(),
                format!("{:?}", field.spec.admission),
            ));
        },
    );
    seen
}

/// Builds the same value in both modules and requires the same walk, which must not be empty.
macro_rules! same_walk {
    ($ty:ident $(:: $variant:ident)*, $($build:tt)*) => {{
        let derived = walked(&mut {
            use derived::*;
            $($build)*
        });
        let schema = walked(&mut {
            use schema::*;
            $($build)*
        });
        assert_eq!(derived, schema, "{}", stringify!($ty $(:: $variant)*));
        derived
    }};
}

fn m(n: f32) -> Molang {
    Molang::Const(n)
}

#[test]
fn a_struct_walks_its_fields_by_their_json_keys() {
    let seen = same_walk!(
        Named,
        Named {
            fire_rate: Some(m(1.0)),
            steps: vec![m(2.0), m(3.0)],
            inner: Some(Inner {
                delay: Some(m(4.0))
            }),
            condition: m(5.0),
            hidden: 0,
            shared: Inner {
                delay: Some(m(6.0))
            },
            label: None,
        }
    );
    let paths: Vec<&str> = seen.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "fireRate",
            "steps/0",
            "steps/1",
            "inner/delay",
            "on",
            "delay"
        ]
    );
}

#[test]
fn a_transparent_newtype_walks_as_its_field() {
    let seen = same_walk!(
        Wrapper,
        Wrapper(Inner {
            delay: Some(m(1.0))
        })
    );
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].0, "delay");
}

#[test]
fn an_untagged_enum_walks_its_active_variant() {
    let one = same_walk!(
        Loose::One,
        Loose::One(Inner {
            delay: Some(m(1.0))
        })
    );
    assert_eq!(one[0].0, "delay");
    let many = same_walk!(
        Loose::Many,
        Loose::Many {
            first: m(1.0),
            rest: vec![m(2.0)]
        }
    );
    let paths: Vec<&str> = many.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(paths, ["first", "rest/0"]);
    assert!(same_walk!(Loose::Nothing, Loose::Nothing).is_empty());
}

#[test]
fn an_externally_tagged_variant_walks_one_key_down() {
    let delay = same_walk!(
        External::Delay,
        External::Delay(Inner {
            delay: Some(m(1.0))
        })
    );
    assert_eq!(delay[0].0, "Delay/delay");
    let timed = same_walk!(External::Timed, External::Timed { seconds: m(1.0) });
    assert_eq!(timed[0].0, "Timed/seconds");
    assert!(same_walk!(External::Done, External::Done).is_empty());
}

#[test]
fn an_internally_tagged_variant_walks_beside_its_tag() {
    let seen = same_walk!(
        Internal::Delay,
        Internal::Delay {
            seconds: Some(m(1.0))
        }
    );
    assert_eq!(seen[0].0, "seconds");
    assert!(same_walk!(Internal::Done, Internal::Done).is_empty());
}

#[test]
fn a_string_enum_walks_nothing() {
    assert!(same_walk!(Names, Names::One).is_empty());
}

/// A type written through another (`via`) is told by that type's JSON, not by its variants' names:
/// its walk takes the active variant's fields where the value is.
#[derive(bedrock_addon_derive::MolangFields)]
#[schema(via = bedrock_addon_json::Value)]
enum Proxied {
    Plain(derived::Inner),
    Several(Vec<derived::Inner>),
}

#[test]
fn a_via_enum_walks_without_its_variants_names() {
    let mut proxied = Proxied::Several(vec![
        derived::Inner {
            delay: Some(m(1.0)),
        },
        derived::Inner {
            delay: Some(m(2.0)),
        },
    ]);
    let paths: Vec<String> = walked(&mut proxied)
        .into_iter()
        .map(|(path, _)| path)
        .collect();
    assert_eq!(paths, ["0/delay", "1/delay"]);
    let mut plain = Proxied::Plain(derived::Inner {
        delay: Some(m(1.0)),
    });
    assert_eq!(walked(&mut plain)[0].0, "delay");
}
