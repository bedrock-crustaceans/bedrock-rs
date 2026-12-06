//! The read of a form over a spread of inputs, pinned for each backend: what it reads, and how
//! it refuses the rest. The backends differ: `serde_json` is strict JSON and refuses an unknown
//! member wherever the form denies one; `facet-json` takes some texts `serde_json` refuses (a
//! trailing comma, a leading zero, a number for a string) and does not refuse an unknown member
//! beside a `type` tag.

use bedrock_form::error::FormError;
use bedrock_form::forms::Form;

use crate::common::Backend;

/// What `serde_json` makes of a text: a form, or the category of its error.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Serde {
    Ok,
    Syntax,
    Data,
    Eof,
}

/// What `facet-json` makes of a text.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Facet {
    Ok,
    Refused,
}

fn cases() -> Vec<(&'static str, Serde, Facet, String)> {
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
        ("button without image", Serde::Ok, Facet::Ok, simple(r#"{"text":"x"}"#)),
        ("button with null image", Serde::Ok, Facet::Ok, simple(r#"{"text":"x","image":null}"#)),
        ("button with url image", Serde::Ok, Facet::Ok, simple(r#"{"text":"x","image":{"type":"url","data":"u"}}"#)),
        ("image of unknown type", Serde::Data, Facet::Refused, simple(r#"{"text":"x","image":{"type":"emoji","data":"u"}}"#)),
        ("image without data", Serde::Data, Facet::Refused, simple(r#"{"text":"x","image":{"type":"url"}}"#)),
        ("image with extra key", Serde::Data, Facet::Ok, simple(r#"{"text":"x","image":{"type":"url","data":"u","x":1}}"#)),
        ("image of the wrong kind", Serde::Data, Facet::Refused, simple(r#"{"text":"x","image":"u"}"#)),
        ("button with extra key", Serde::Data, Facet::Refused, simple(r#"{"text":"x","extra":1}"#)),
        ("button without text", Serde::Data, Facet::Refused, simple(r"{}")),
        ("button text a number", Serde::Data, Facet::Ok, simple(r#"{"text":1}"#)),
        ("buttons not an array", Serde::Data, Facet::Refused, r#"{"type":"form","title":"t","content":"b","buttons":{}}"#.into()),
        ("slider with integers", Serde::Ok, Facet::Ok, slider("0")),
        ("slider with reals", Serde::Ok, Facet::Ok, slider("0.5")),
        ("slider with exponent", Serde::Ok, Facet::Ok, slider("1e2")),
        ("slider with a string", Serde::Data, Facet::Ok, slider(r#""0""#)),
        ("slider with null", Serde::Data, Facet::Ok, slider("null")),
        ("slider with huge number", Serde::Syntax, Facet::Ok, slider("1e999")),
        ("dropdown default int", Serde::Ok, Facet::Ok, dropdown("2")),
        ("dropdown default whole real", Serde::Data, Facet::Ok, dropdown("2.0")),
        ("dropdown default fraction", Serde::Data, Facet::Refused, dropdown("2.5")),
        ("dropdown default exponent", Serde::Data, Facet::Ok, dropdown("1e2")),
        ("dropdown default negative", Serde::Ok, Facet::Ok, dropdown("-1")),
        ("dropdown default i32 max", Serde::Ok, Facet::Ok, dropdown("2147483647")),
        ("dropdown default past i32", Serde::Data, Facet::Refused, dropdown("2147483648")),
        ("dropdown default past i64", Serde::Data, Facet::Refused, dropdown("9223372036854775808")),
        ("dropdown default string", Serde::Data, Facet::Ok, dropdown(r#""1""#)),
        ("dropdown default bool", Serde::Data, Facet::Refused, dropdown("true")),
        ("toggle default a number", Serde::Data, Facet::Refused, custom(r#"{"type":"toggle","text":"t","default":1}"#)),
        ("toggle", Serde::Ok, Facet::Ok, custom(r#"{"type":"toggle","text":"t","default":true}"#)),
        ("input", Serde::Ok, Facet::Ok, custom(r#"{"type":"input","text":"t","default":"","placeholder":"p"}"#)),
        ("input without placeholder", Serde::Data, Facet::Refused, custom(r#"{"type":"input","text":"t","default":""}"#)),
        ("label", Serde::Ok, Facet::Ok, custom(r#"{"type":"label","text":"t"}"#)),
        ("label with a toggle's key", Serde::Data, Facet::Ok, custom(r#"{"type":"label","text":"t","default":true}"#)),
        ("step slider", Serde::Ok, Facet::Ok, custom(r#"{"type":"step_slider","text":"t","steps":["a"],"default":0}"#)),
        ("step slider with options key", Serde::Data, Facet::Refused, custom(r#"{"type":"step_slider","text":"t","options":["a"],"default":0}"#)),
        ("dropdown with steps key", Serde::Data, Facet::Refused, custom(r#"{"type":"dropdown","text":"t","steps":["a"],"default":0}"#)),
        ("element of unknown type", Serde::Data, Facet::Refused, custom(r#"{"type":"image","text":"t"}"#)),
        ("element without type", Serde::Data, Facet::Refused, custom(r#"{"text":"t"}"#)),
        ("element type a number", Serde::Data, Facet::Refused, custom(r#"{"type":1,"text":"t"}"#)),
        ("element type null", Serde::Data, Facet::Refused, custom(r#"{"type":null,"text":"t"}"#)),
        ("element not an object", Serde::Data, Facet::Refused, custom("1")),
        ("element type after members", Serde::Ok, Facet::Ok, custom(r#"{"text":"t","default":true,"type":"toggle"}"#)),
        ("duplicate key", Serde::Data, Facet::Ok, r#"{"type":"form","title":"a","title":"b","content":"b","buttons":[]}"#.into()),
        ("duplicate type", Serde::Data, Facet::Ok, r#"{"type":"form","type":"modal","title":"a","content":"b","buttons":[]}"#.into()),
        ("unknown key beside the tag", Serde::Data, Facet::Ok, r#"{"type":"form","title":"t","content":"b","buttons":[],"x":1}"#.into()),
        ("unknown key beside the tag, first", Serde::Data, Facet::Ok, r#"{"x":1,"type":"form","title":"t","content":"b","buttons":[]}"#.into()),
        ("form without type", Serde::Data, Facet::Refused, r#"{"title":"t","content":"b","buttons":[]}"#.into()),
        ("form of unknown type", Serde::Data, Facet::Refused, r#"{"type":"menu","title":"t"}"#.into()),
        ("form type with the wrong case", Serde::Data, Facet::Refused, r#"{"type":"Form","title":"t","content":"b","buttons":[]}"#.into()),
        ("custom form with buttons key", Serde::Data, Facet::Ok, r#"{"type":"custom_form","title":"t","content":[],"buttons":[]}"#.into()),
        ("modal", Serde::Ok, Facet::Ok, r#"{"type":"modal","title":"t","content":"b","button1":{"text":"y"},"button2":{"text":"n"}}"#.into()),
        ("modal without button2", Serde::Data, Facet::Refused, r#"{"type":"modal","title":"t","content":"b","button1":{"text":"y"}}"#.into()),
        ("modal button null", Serde::Data, Facet::Refused, r#"{"type":"modal","title":"t","content":"b","button1":null,"button2":{"text":"n"}}"#.into()),
        ("empty custom form", Serde::Ok, Facet::Ok, r#"{"type":"custom_form","title":"","content":[]}"#.into()),
        ("title with escapes", Serde::Ok, Facet::Ok, r#"{"type":"custom_form","title":"é\n\"😀","content":[]}"#.into()),
        ("title with a lone surrogate", Serde::Syntax, Facet::Refused, r#"{"type":"custom_form","title":"\ud83d","content":[]}"#.into()),
        ("title with a bad escape", Serde::Syntax, Facet::Ok, r#"{"type":"custom_form","title":"\q","content":[]}"#.into()),
        ("not an object", Serde::Data, Facet::Refused, "[]".into()),
        ("a string", Serde::Data, Facet::Refused, r#""form""#.into()),
        ("null", Serde::Data, Facet::Refused, "null".into()),
        ("empty text", Serde::Eof, Facet::Refused, String::new()),
        ("truncated", Serde::Eof, Facet::Refused, r#"{"type":"form""#.into()),
        ("trailing comma", Serde::Syntax, Facet::Ok, r#"{"type":"custom_form","title":"t","content":[],}"#.into()),
        ("trailing content", Serde::Syntax, Facet::Ok, r#"{"type":"custom_form","title":"t","content":[]} x"#.into()),
        ("a comment", Serde::Syntax, Facet::Refused, r#"{"type":"custom_form",/*c*/"title":"t","content":[]}"#.into()),
        ("a byte order mark", Serde::Syntax, Facet::Refused, "\u{feff}{\"type\":\"custom_form\",\"title\":\"t\",\"content\":[]}".into()),
        ("leading zeros", Serde::Syntax, Facet::Ok, slider("01")),
        ("plus sign", Serde::Syntax, Facet::Refused, slider("+1")),
        ("negative zero", Serde::Ok, Facet::Ok, slider("-0")),
        ("nan", Serde::Syntax, Facet::Refused, slider("NaN")),
        ("deep nesting", Serde::Data, Facet::Refused, format!("{}{}", "[".repeat(2000), "]".repeat(2000))),
    ]
}

/// Requires `got` to be the pinned outcome; a form read must write and read back as itself.
fn check(backend: Backend, name: &str, read_ok: bool, got: Result<Form, FormError>) {
    match got {
        Ok(form) if read_ok => match backend.write()(&form) {
            Ok(written) => assert_eq!(
                backend.read()(&written).ok().as_ref(),
                Some(&form),
                "{backend:?} {name}"
            ),
            // A number past a double reads as infinity, which no text spells.
            Err(error) => assert!(
                matches!(error, FormError::NotFinite { .. }),
                "{backend:?} {name}: {error:?}"
            ),
        },
        Ok(form) => panic!("{backend:?} {name}: read {form:?}"),
        Err(error) if read_ok => panic!("{backend:?} {name}: refused with {error:?}"),
        Err(_) => {}
    }
}

#[test]
#[cfg_attr(
    not(all(feature = "serde", feature = "facet")),
    expect(unused_variables, reason = "a build with one backend reads one pin")
)]
fn every_case_reads_or_is_refused_as_pinned() {
    for (name, serde, facet, text) in cases() {
        for backend in Backend::all() {
            let got = backend.read()(&text);
            match backend {
                #[cfg(feature = "serde")]
                Backend::Serde => {
                    if let Err(error) = &got {
                        let FormError::Serde(error) = error else {
                            panic!("serde {name}: {error:?}");
                        };
                        let kind = match error.classify() {
                            serde_json::error::Category::Syntax => Serde::Syntax,
                            serde_json::error::Category::Data => Serde::Data,
                            serde_json::error::Category::Eof => Serde::Eof,
                            serde_json::error::Category::Io => panic!("serde {name}: io"),
                        };
                        assert_eq!(kind, serde, "serde {name}: {error}");
                    }
                    check(backend, name, serde == Serde::Ok, got);
                }
                #[cfg(feature = "facet")]
                Backend::Facet => {
                    if let Err(error) = &got {
                        assert!(
                            matches!(error, FormError::FacetRead(_)),
                            "facet {name}: {error:?}"
                        );
                    }
                    check(backend, name, facet == Facet::Ok, got);
                }
            }
        }
    }
}
