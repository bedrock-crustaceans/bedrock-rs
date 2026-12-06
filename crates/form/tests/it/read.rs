//! The read of a form over a spread of inputs: what it reads, and the variant of the error
//! it refuses the rest with.

use bedrock_form::error::FormError;
use bedrock_form::forms::Form;

/// What a read of a text comes to.
#[derive(Clone, Copy)]
enum Reads {
    Ok,
    Refused(Kind),
}

/// The variant of a [`FormError`].
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Syntax,
    WrongType,
    NotAnI32,
    MissingMember,
    UnknownMember,
    UnknownVariant,
}

impl Kind {
    fn of(error: &FormError) -> Self {
        match error {
            FormError::Syntax(_) => Self::Syntax,
            FormError::WrongType { .. } => Self::WrongType,
            FormError::NotAnI32 { .. } => Self::NotAnI32,
            FormError::MissingMember { .. } => Self::MissingMember,
            FormError::UnknownMember { .. } => Self::UnknownMember,
            FormError::UnknownVariant { .. } => Self::UnknownVariant,
            other => panic!("a read gave {other:?}"),
        }
    }
}

fn cases() -> Vec<(&'static str, Reads, String)> {
    let simple = |button: &str| {
        format!(r#"{{"type":"form","title":"t","content":"b","buttons":[{button}]}}"#)
    };
    let custom =
        |element: &str| format!(r#"{{"type":"custom_form","title":"t","content":[{element}]}}"#);
    let slider = |min: &str| {
        custom(&format!(
            r#"{{"type":"slider","text":"s","min":{min},"max":10,"step":1,"default":2}}"#
        ))
    };
    let dropdown = |default: &str| {
        custom(&format!(
            r#"{{"type":"dropdown","text":"d","options":["a"],"default":{default}}}"#
        ))
    };
    vec![
        ("button without image", Reads::Ok, simple(r#"{"text":"x"}"#)),
        ("button with null image", Reads::Ok, simple(r#"{"text":"x","image":null}"#)),
        ("button with url image", Reads::Ok, simple(r#"{"text":"x","image":{"type":"url","data":"u"}}"#)),
        ("image of unknown type", Reads::Refused(Kind::UnknownVariant), simple(r#"{"text":"x","image":{"type":"emoji","data":"u"}}"#)),
        ("image without data", Reads::Refused(Kind::MissingMember), simple(r#"{"text":"x","image":{"type":"url"}}"#)),
        ("image with extra key", Reads::Refused(Kind::UnknownMember), simple(r#"{"text":"x","image":{"type":"url","data":"u","x":1}}"#)),
        ("image of the wrong kind", Reads::Refused(Kind::WrongType), simple(r#"{"text":"x","image":"u"}"#)),
        ("button with extra key", Reads::Refused(Kind::UnknownMember), simple(r#"{"text":"x","extra":1}"#)),
        ("button without text", Reads::Refused(Kind::MissingMember), simple(r"{}")),
        ("button text a number", Reads::Refused(Kind::WrongType), simple(r#"{"text":1}"#)),
        ("buttons not an array", Reads::Refused(Kind::WrongType), r#"{"type":"form","title":"t","content":"b","buttons":{}}"#.into()),
        ("slider with integers", Reads::Ok, slider("0")),
        ("slider with reals", Reads::Ok, slider("0.5")),
        ("slider with exponent", Reads::Ok, slider("1e2")),
        ("slider with a string", Reads::Refused(Kind::WrongType), slider(r#""0""#)),
        ("slider with null", Reads::Refused(Kind::WrongType), slider("null")),
        ("slider with huge number", Reads::Ok, slider("1e999")),
        ("dropdown default int", Reads::Ok, dropdown("2")),
        ("dropdown default whole real", Reads::Ok, dropdown("2.0")),
        ("dropdown default fraction", Reads::Refused(Kind::NotAnI32), dropdown("2.5")),
        ("dropdown default exponent", Reads::Ok, dropdown("1e2")),
        ("dropdown default negative", Reads::Ok, dropdown("-1")),
        ("dropdown default i32 max", Reads::Ok, dropdown("2147483647")),
        ("dropdown default past i32", Reads::Refused(Kind::NotAnI32), dropdown("2147483648")),
        ("dropdown default past i64", Reads::Refused(Kind::NotAnI32), dropdown("9223372036854775808")),
        ("dropdown default string", Reads::Refused(Kind::WrongType), dropdown(r#""1""#)),
        ("dropdown default bool", Reads::Refused(Kind::WrongType), dropdown("true")),
        ("toggle default a number", Reads::Refused(Kind::WrongType), custom(r#"{"type":"toggle","text":"t","default":1}"#)),
        ("toggle", Reads::Ok, custom(r#"{"type":"toggle","text":"t","default":true}"#)),
        ("input", Reads::Ok, custom(r#"{"type":"input","text":"t","default":"","placeholder":"p"}"#)),
        ("input without placeholder", Reads::Refused(Kind::MissingMember), custom(r#"{"type":"input","text":"t","default":""}"#)),
        ("label", Reads::Ok, custom(r#"{"type":"label","text":"t"}"#)),
        ("label with a toggle's key", Reads::Refused(Kind::UnknownMember), custom(r#"{"type":"label","text":"t","default":true}"#)),
        ("step slider", Reads::Ok, custom(r#"{"type":"step_slider","text":"t","steps":["a"],"default":0}"#)),
        ("step slider with options key", Reads::Refused(Kind::UnknownMember), custom(r#"{"type":"step_slider","text":"t","options":["a"],"default":0}"#)),
        ("dropdown with steps key", Reads::Refused(Kind::UnknownMember), custom(r#"{"type":"dropdown","text":"t","steps":["a"],"default":0}"#)),
        ("element of unknown type", Reads::Refused(Kind::UnknownVariant), custom(r#"{"type":"image","text":"t"}"#)),
        ("element without type", Reads::Refused(Kind::MissingMember), custom(r#"{"text":"t"}"#)),
        ("element type a number", Reads::Refused(Kind::WrongType), custom(r#"{"type":1,"text":"t"}"#)),
        ("element type null", Reads::Refused(Kind::WrongType), custom(r#"{"type":null,"text":"t"}"#)),
        ("element not an object", Reads::Refused(Kind::WrongType), custom("1")),
        ("element type after members", Reads::Ok, custom(r#"{"text":"t","default":true,"type":"toggle"}"#)),
        ("duplicate key", Reads::Ok, r#"{"type":"form","title":"a","title":"b","content":"b","buttons":[]}"#.into()),
        ("duplicate type", Reads::Refused(Kind::UnknownMember), r#"{"type":"form","type":"modal","title":"a","content":"b","buttons":[]}"#.into()),
        ("unknown key beside the tag", Reads::Refused(Kind::UnknownMember), r#"{"type":"form","title":"t","content":"b","buttons":[],"x":1}"#.into()),
        ("unknown key beside the tag, first", Reads::Refused(Kind::UnknownMember), r#"{"x":1,"type":"form","title":"t","content":"b","buttons":[]}"#.into()),
        ("form without type", Reads::Refused(Kind::MissingMember), r#"{"title":"t","content":"b","buttons":[]}"#.into()),
        ("form of unknown type", Reads::Refused(Kind::UnknownVariant), r#"{"type":"menu","title":"t"}"#.into()),
        ("form type with the wrong case", Reads::Refused(Kind::UnknownVariant), r#"{"type":"Form","title":"t","content":"b","buttons":[]}"#.into()),
        ("custom form with buttons key", Reads::Refused(Kind::UnknownMember), r#"{"type":"custom_form","title":"t","content":[],"buttons":[]}"#.into()),
        ("modal", Reads::Ok, r#"{"type":"modal","title":"t","content":"b","button1":{"text":"y"},"button2":{"text":"n"}}"#.into()),
        ("modal without button2", Reads::Refused(Kind::MissingMember), r#"{"type":"modal","title":"t","content":"b","button1":{"text":"y"}}"#.into()),
        ("modal button null", Reads::Refused(Kind::WrongType), r#"{"type":"modal","title":"t","content":"b","button1":null,"button2":{"text":"n"}}"#.into()),
        ("empty custom form", Reads::Ok, r#"{"type":"custom_form","title":"","content":[]}"#.into()),
        ("title with escapes", Reads::Ok, r#"{"type":"custom_form","title":"é\n\"😀","content":[]}"#.into()),
        ("title with a lone surrogate", Reads::Refused(Kind::Syntax), r#"{"type":"custom_form","title":"\ud83d","content":[]}"#.into()),
        ("title with a bad escape", Reads::Refused(Kind::Syntax), r#"{"type":"custom_form","title":"\q","content":[]}"#.into()),
        ("not an object", Reads::Refused(Kind::WrongType), "[]".into()),
        ("a string", Reads::Refused(Kind::WrongType), r#""form""#.into()),
        ("null", Reads::Refused(Kind::WrongType), "null".into()),
        ("empty text", Reads::Refused(Kind::Syntax), String::new()),
        ("truncated", Reads::Refused(Kind::Syntax), r#"{"type":"form""#.into()),
        ("trailing comma", Reads::Ok, r#"{"type":"custom_form","title":"t","content":[],}"#.into()),
        ("trailing content", Reads::Ok, r#"{"type":"custom_form","title":"t","content":[]} x"#.into()),
        ("a comment", Reads::Refused(Kind::Syntax), r#"{"type":"custom_form",/*c*/"title":"t","content":[]}"#.into()),
        ("a byte order mark", Reads::Refused(Kind::Syntax), "\u{feff}{\"type\":\"custom_form\",\"title\":\"t\",\"content\":[]}".into()),
        ("leading zeros", Reads::Ok, slider("01")),
        ("plus sign", Reads::Refused(Kind::Syntax), slider("+1")),
        ("negative zero", Reads::Ok, slider("-0")),
        ("nan", Reads::Refused(Kind::Syntax), slider("NaN")),
        ("deep nesting", Reads::Refused(Kind::Syntax), format!("{}{}", "[".repeat(2000), "]".repeat(2000))),
    ]
}

#[test]
fn every_case_reads_or_is_refused_as_pinned() {
    for (name, expected, text) in cases() {
        match (expected, Form::try_from(text.as_str())) {
            (Reads::Ok, Ok(form)) => {
                // A number past a double reads as infinity, which no text spells.
                match String::try_from(form.clone()) {
                    Ok(written) => assert_eq!(
                        Form::try_from(written.as_str()).as_ref(),
                        Ok(&form),
                        "{name}"
                    ),
                    Err(error) => assert!(matches!(error, FormError::Write(_)), "{name}"),
                }
            }
            (Reads::Refused(kind), Err(error)) => assert_eq!(kind, Kind::of(&error), "{name}"),
            (_, got) => panic!("{name}: read {got:?}"),
        }
    }
}
