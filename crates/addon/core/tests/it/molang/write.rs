//! Writing Molang fields back: each form as it was read, a constant as the token an author
//! writes for it, through `molang::write` and through the crate's JSON writer.

use bedrock_addon_core::molang::{
    self, JsonScalar, Molang, MolangList, MolangSource, RawVersion, ReadField, ReaderKind,
};
use bedrock_addon_core::schema::Json;
use bedrock_addon_json::from_str_jsonc;

/// Writing back gives the form that was read: an object stays an object, a
/// string a string, a bool a bool, a number a number of the same value.
#[test]
fn write_gives_back_the_form_that_was_read() {
    for json in [
        "0.5",
        "-3",
        "true",
        "false",
        r#""q.is_baby ? 1 : 2""#,
        r#""""#,
        r#"{"expression": "1 + 2", "version": 42}"#,
        r#"{"expression": "v.x", "version": -1}"#,
    ] {
        let value = from_str_jsonc(json).unwrap();
        let Ok(ReadField::Value(read)) =
            molang::read(&value, ReaderKind::LenientVersioned, RawVersion(6))
        else {
            panic!("{json} reads as one value");
        };
        let written = molang::write(&read).unwrap();
        assert_eq!(written.json_type(), value.json_type(), "{json}");
        assert_eq!(
            molang::json_scalar(&written),
            molang::json_scalar(&value),
            "{json}"
        );
        assert_eq!(
            molang::read(&written, ReaderKind::LenientVersioned, RawVersion(6)),
            Ok(ReadField::Value(read)),
            "{json} reads back"
        );
    }
}

/// The text of `json` read as a Molang constant and written back, through `molang::write`
/// (a `Value`) and through the typed writer; the two must agree.
fn rewritten(json: &str) -> String {
    let value = from_str_jsonc(json).unwrap();
    let Ok(ReadField::Value(read)) =
        molang::read(&value, ReaderKind::LenientVersioned, RawVersion(6))
    else {
        panic!("{json} reads as one value");
    };
    assert!(matches!(read, Molang::Const(_)), "{json} is a constant");
    let by_value = bedrock_addon_json::to_text(&molang::write(&read).unwrap()).unwrap();
    let typed = bedrock_addon_json::to_text(&read).unwrap();
    assert_eq!(by_value, typed, "{json}: both writers give one text");
    // Whatever the text, it reads back as the same constant.
    let again = from_str_jsonc(typed.trim_end()).unwrap();
    assert_eq!(
        molang::read(&again, ReaderKind::LenientVersioned, RawVersion(6)),
        Ok(ReadField::Value(read)),
        "{json} reads back"
    );
    typed.trim_end().to_owned()
}

/// A constant is written as the token an author writes for it, not widened (`1`, not `1.0`;
/// `0.1`, not `0.10000000149011612`).
#[test]
fn a_constant_keeps_the_token_an_author_writes() {
    for token in [
        "1",
        "0",
        "-3",
        "64",
        "16777215",
        "-16777215",
        "0.5",
        "0.1",
        "2.5",
        "-0.25",
        "3.14159",
        "100.5",
    ] {
        assert_eq!(rewritten(token), token);
    }
}

/// What the constant does not hold is not kept: an integral real becomes the integer, more
/// digits than an `f32` has become its shortest spelling. The value is the same.
#[test]
fn a_constant_spelled_another_way_is_written_in_its_shortest_form() {
    for (token, written) in [
        ("1.0", "1"),
        ("-2.00", "-2"),
        ("1e3", "1000"),
        ("0.10", "0.1"),
        ("0.100000001490116", "0.1"),
        ("0.30000001192092896", "0.3"),
        // An `f32` holds every integer below 2^24; from there on the real spelling is kept, so
        // a value the integer token would not name exactly is never written as one.
        ("16777216", "16777216.0"),
        ("16777217", "16777216.0"),
        ("1e10", "10000000000.0"),
        // The sign of a negative zero is a real's.
        ("-0.0", "-0.0"),
        // An integer `-0` is zero: there is no negative integer zero to read.
        ("-0", "0"),
    ] {
        assert_eq!(rewritten(token), written, "{token}");
    }
}

/// A spread of `f32` values, the neighbours of each included: the written text always reads
/// back as the same `f32`, also where the shortest decimal lies between two `f64`s.
#[test]
fn every_written_constant_reads_back_as_the_same_f32() {
    let mut bits = 0x0000_0001_u32;
    let mut checked = 0_u32;
    while bits < 0x7f80_0000 {
        for candidate in [bits.saturating_sub(1), bits, bits + 1] {
            for sign in [0, 0x8000_0000] {
                let x = f32::from_bits(candidate | sign);
                if !x.is_finite() {
                    continue;
                }
                let written = molang::write(&Molang::Const(x)).unwrap();
                let JsonScalar::Number(back) = molang::json_scalar(&written) else {
                    panic!("{x:?} is written as a number");
                };
                #[allow(clippy::cast_possible_truncation)]
                let back = back as f32;
                assert_eq!(back.to_bits(), x.to_bits(), "{x:?}");
                checked += 1;
            }
        }
        // A stride that is no power of two visits every exponent and many mantissas.
        bits += 0x0003_9f1b;
    }
    assert!(checked > 50_000, "{checked}");
}

#[test]
fn a_non_finite_constant_is_not_written() {
    use bedrock_addon_json::Unrepresentable;
    assert_eq!(
        molang::write(&Molang::Const(f32::NAN)),
        Err(Unrepresentable::NaN)
    );
    assert_eq!(
        molang::write(&Molang::Const(f32::INFINITY)),
        Err(Unrepresentable::Infinity)
    );
    assert_eq!(
        molang::write(&Molang::Const(f32::NEG_INFINITY)),
        Err(Unrepresentable::NegativeInfinity)
    );
}

/// The typed write-back through the crate's JSON writer keeps each form too.
#[test]
fn the_json_writer_keeps_each_form() {
    #[derive(Json)]
    struct Fields {
        number: Molang,
        flag: Molang,
        text: Molang,
        object: Molang,
        list: Option<MolangList>,
    }
    let fields = Fields {
        number: Molang::Const(2.5),
        flag: Molang::Bool(true),
        text: Molang::Expr(MolangSource::string("q.x", 13)),
        object: Molang::Expr(MolangSource::object("q.x", 4)),
        list: Some(MolangList::Many(vec![
            MolangList::One(Molang::Const(1.5)),
            MolangList::One(Molang::Expr(MolangSource::string("v.y", 13))),
        ])),
    };
    let text = bedrock_addon_json::to_text(&fields).unwrap();
    let value = from_str_jsonc(&text).unwrap();
    let object = value.as_object().unwrap();
    assert_eq!(
        molang::json_scalar(object.get("number").unwrap()),
        JsonScalar::Number(2.5)
    );
    assert_eq!(object.get("flag").unwrap().as_bool(), Some(true));
    assert_eq!(
        molang::json_scalar(object.get("text").unwrap()),
        JsonScalar::String("q.x".into())
    );
    assert_eq!(
        molang::json_scalar(object.get("object").unwrap()),
        JsonScalar::Object {
            expression: "q.x".into(),
            version: RawVersion(4)
        }
    );
    assert_eq!(
        molang::read_list(object.get("list").unwrap(), RawVersion(13)).unwrap(),
        fields.list
    );
}
