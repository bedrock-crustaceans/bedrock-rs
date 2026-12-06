//! `write_with`: a field or a container written by a function, `refused` among them.

use bedrock_addon_json::{EncodeError, Unrepresentable, Writing};
use bedrock_addon_macros::Json;

use super::{both_backends, refusal};

/// A type with no writer of its own.
#[derive(Debug, Default)]
struct Undescribed(u8);

/// `Undescribed` as its number, the hand writer a field names.
fn as_number(value: &Undescribed, w: &mut bedrock_addon_json::Writer) -> Result<(), EncodeError> {
    w.write(&value.0)
}

#[derive(Debug, Default, Json)]
struct WrittenWith {
    shown: i32,
    #[schema(write_with = as_number)]
    number: Undescribed,
    #[schema(write_with = as_number)]
    maybe: Option<Undescribed>,
    #[schema(write_with = bedrock_addon_json::refused)]
    hidden: Undescribed,
}

#[test]
fn a_field_written_with_refused_is_refused_at_its_member() {
    let value = WrittenWith {
        shown: 1,
        number: Undescribed(2),
        maybe: Some(Undescribed(3)),
        hidden: Undescribed(4),
    };
    assert_eq!(
        refusal(&value, Writing::REAL),
        ("hidden".to_owned(), Unrepresentable::Unsupported)
    );
}

#[derive(Debug, Default, Json)]
struct WrittenWithout {
    #[schema(write_with = as_number)]
    number: Undescribed,
    #[schema(write_with = as_number)]
    maybe: Option<Undescribed>,
}

#[test]
fn a_function_writes_the_value_of_a_some_and_a_none_is_no_member() {
    let mut value = WrittenWithout {
        number: Undescribed(2),
        maybe: Some(Undescribed(3)),
    };
    assert_eq!(both_backends(&value), r#"{"number":2,"maybe":3}"#);
    value.maybe = None;
    assert_eq!(both_backends(&value), r#"{"number":2}"#);
}

#[derive(Debug, Default, Json)]
struct Withheld {
    #[schema(write_with = bedrock_addon_json::refused)]
    held: Option<Undescribed>,
}

#[test]
fn an_option_field_that_is_refused_follows_the_option_rule() {
    assert_eq!(both_backends(&Withheld::default()), "{}");
    let refused = refusal(
        &Withheld {
            held: Some(Undescribed(1)),
        },
        Writing::REAL,
    );
    assert_eq!(refused, ("held".to_owned(), Unrepresentable::Unsupported));
}

#[derive(Debug, Default, Json)]
#[schema(write_with = bedrock_addon_json::refused)]
struct Sealed {
    _inner: Undescribed,
}

#[test]
fn a_type_written_with_refused_is_refused_at_its_path() {
    let refused = refusal(&vec![Sealed::default()], Writing::REAL);
    assert_eq!(refused, ("0".to_owned(), Unrepresentable::Unsupported));
}
