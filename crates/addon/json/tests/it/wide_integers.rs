//! An integer token too large for 64 bits reads as the double it spells, through every entry
//! point of the text reader: never as a string, never as the end of the file. Vanilla's readers
//! (rapidjson, jsoncpp, the Minecraft Document reader) read such a token as a double, never as a
//! string of its digits and never refused.

use std::borrow::Cow;

use bedrock_addon_json::Number;
use bedrock_addon_json::parse::{Options, members_of, parse, parse_bytes, parse_slice};
use bedrock_addon_json::{JsonSlice, Value, from_str, from_str_jsonc, last_wins, to_text};

fn decimal(digits: usize) -> String {
    "1234567890".chars().cycle().take(digits).collect()
}

/// The double a wide integer spells, and the real token that spells it: the shortest decimal
/// that reads back to it, `1e999` beyond the range of a double.
fn real_of(token: &str) -> (f64, String) {
    let value: f64 = token.parse().unwrap();
    let text = if value.is_infinite() {
        (if value < 0.0 { "-1e999" } else { "1e999" }).to_owned()
    } else {
        format!("{value:?}")
    };
    assert!(text.contains(['.', 'e']), "`{text}` is a real token");
    (value, text)
}

/// A document with wide integers of every size class, as values at several depths.
fn wide_document() -> (String, [f64; 4]) {
    let tokens = [
        "18446744073709551616".to_owned(),
        "-9223372036854775809".to_owned(),
        decimal(40),
        format!("-{}", decimal(100)),
    ];
    let text = format!(
        "{{\"a\": {}, \"b\": [{}, {{\"c\": {}}}], \"d\": {}, \"e\": \"kept\"}}",
        tokens[0], tokens[1], tokens[2], tokens[3]
    );
    (text, tokens.map(|token| real_of(&token).0))
}

/// The four wide integers of [`wide_document`] as `value` holds them.
fn four_of(value: &Value) -> [f64; 4] {
    let real = |value: &Value| {
        let number = value.as_number().expect("a number");
        assert!(number.is_float());
        number.as_f64()
    };
    let object = value.as_object().unwrap();
    let b = object.get("b").unwrap().as_array().unwrap();
    assert_eq!(object.get("e").unwrap().as_str().unwrap(), "kept");
    [
        real(object.get("a").unwrap()),
        real(&b[0]),
        real(b[1].as_object().unwrap().get("c").unwrap()),
        real(object.get("d").unwrap()),
    ]
}

/// Digits in keys, strings and comments are text, and a number with a fraction or an
/// exponent is a real already: none of them is touched.
#[test]
fn digit_runs_outside_integer_tokens_are_untouched() {
    let run = decimal(60);
    let text = format!(
        "// {run}\n{{ /* {run} */ \"{run}\": \"{run}\", \"-{run}\": [\"a {run} b\", \
         \"\\\"{run}\"], // {run}\n \"real\": [{run}.5, {run}e0, {run}E+2, -{run}.0e-3, \
         1e999, 0.{run}, 1e{run}] }} // {run}"
    );
    let from_text: Value = from_str_jsonc(&text).unwrap();
    let object = from_text.as_object().unwrap();
    assert_eq!(object.get(run.as_str()).unwrap().as_str().unwrap(), run);
    let list = object.get(format!("-{run}").as_str()).unwrap();
    let list = list.as_array().unwrap();
    assert_eq!(list[0].as_str().unwrap(), format!("a {run} b"));
    assert_eq!(list[1].as_str().unwrap(), format!("\"{run}"));
    // The same text as the slices of its members: the key and the strings are the file's.
    let members = members_of(JsonSlice::new(&text)).unwrap();
    let (key, raw) = members.get_index(0).unwrap();
    assert_eq!(key, &run);
    assert_eq!(raw.text, format!("\"{run}\""));
    let real = object.get("real").unwrap().as_array().unwrap();
    assert!(
        real.iter()
            .all(|number| { number.as_number().is_some_and(Number::is_float) })
    );
}

#[test]
fn every_entry_point_reads_a_wide_integer_as_its_double() {
    let (text, expected) = wide_document();
    assert_eq!(four_of(&from_str(&text).unwrap()), expected);
    assert_eq!(four_of(&from_str_jsonc(&text).unwrap()), expected);
    assert_eq!(
        four_of(&parse(&text, Options::default()).unwrap().value),
        expected
    );
    assert_eq!(
        four_of(&parse_bytes(text.as_bytes(), Options::default()).unwrap()),
        expected
    );
    assert_eq!(
        four_of(
            &parse_slice(JsonSlice::new(&text), Options::default())
                .unwrap()
                .value
        ),
        expected
    );
    // Bytes whose comment is not UTF-8.
    let mut bytes = b"/* \xff */ ".to_vec();
    bytes.extend_from_slice(text.as_bytes());
    assert_eq!(
        four_of(&parse_bytes(&bytes, Options::default()).unwrap()),
        expected
    );
    // With comments, and content after the root that is never read.
    let commented = format!(
        "// {}\n{text} /* {} */ {}",
        decimal(50),
        decimal(50),
        decimal(50)
    );
    assert_eq!(four_of(&from_str_jsonc(&commented).unwrap()), expected);
}

/// Plain JSON has no comments, with a wide integer as without one; content after the root is
/// left unread.
#[test]
fn plain_json_reads_a_wide_integer_and_refuses_a_comment_beside_it() {
    let (text, expected) = wide_document();
    let commented = format!(
        "// {}\n{text} /* {} */ {}",
        decimal(50),
        decimal(50),
        decimal(50)
    );
    assert!(from_str(&commented).is_err());
    assert!(from_str(&format!("/* c */ {text}")).is_err());
    assert!(from_str("/* c */ [1]").is_err());
    let plain = from_str(&format!("{text} tail")).unwrap();
    assert_eq!(four_of(&plain), expected);
}

/// The duplicate cleaner leaves the tokens alone, and its text reads the same.
#[test]
fn last_wins_leaves_a_wide_integer_as_written() {
    let (text, expected) = wide_document();
    let doubled = text.replacen("{\"a\"", "{\"a\": 1, \"a\"", 1);
    let cleaned = last_wins(&doubled);
    assert!(matches!(cleaned, Cow::Owned(_)));
    assert!(cleaned.contains("18446744073709551616"));
    assert_eq!(four_of(&from_str_jsonc(&cleaned).unwrap()), expected);
}

/// A wide integer is written as the shortest decimal that reads back to its double (the one
/// write-back difference of the class: the author's digits are respelt); the written text
/// reads to an equal value and writes to the same text.
#[test]
fn a_wide_integer_is_written_as_the_shortest_decimal_of_its_double() {
    let text = "{\"sound\": 18446744073709551616, \"list\": [123456789012345678901234567890, \
                -9223372036854775809, 18446744073709551615, 7], \"text\": \
                \"18446744073709551616\"}";
    let value: Value = from_str_jsonc(text).unwrap();
    let written = to_text(&value).unwrap();
    for spelling in [
        "\"sound\": 1.8446744073709552e19",
        "1.2345678901234568e29",
        "-9.223372036854776e18",
        "18446744073709551615,",
        "\"text\": \"18446744073709551616\"",
    ] {
        assert!(written.contains(spelling), "`{spelling}` in {written}");
    }
    assert!(!written.contains("\"1234"), "{written}");
    let again: Value = from_str_jsonc(&written).unwrap();
    assert_eq!(again, value);
    assert_eq!(to_text(&again).unwrap(), written);
    // Beyond the range of a double: infinity, which has no JSON form, as `1e999` has none.
    let value: Value = from_str_jsonc(&format!("[{}]", decimal(400))).unwrap();
    assert!(to_text(&value).is_err());
    assert!(to_text(&from_str_jsonc("[1e999]").unwrap()).is_err());
}

/// The cases the soup may miss, by hand: a fault before the integer leaves its digits alone
/// in the message.
#[test]
fn a_fault_before_a_wide_integer_names_the_author_s_characters() {
    let message = |text: &str| {
        parse(text, Options::default())
            .unwrap_err()
            .kind
            .to_string()
    };
    for (text, names) in [
        ("tru18446744073709551616", '1'),
        ("[nul99999999999999999999]", '9'),
        ("[fals-9223372036854775809]", '-'),
        ("fals/**/true", '/'),
        ("[tru// c\n, 18446744073709551616]", '/'),
    ] {
        assert_eq!(
            message(text),
            format!("unexpected character '{names}', expected valid JSON token"),
            "`{text}`"
        );
    }
    // Where the integer itself is what should not be there, it is named as the number it is.
    assert_eq!(
        message("[1 18446744073709551616]"),
        "unexpected token: got F64(1.8446744073709552e19), expected ',' or ']'"
    );
}
