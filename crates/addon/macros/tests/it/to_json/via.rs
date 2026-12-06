//! `via`: a container or a field written through a proxy type.

use bedrock_addon_json::{Unrepresentable, Value, Writing};
use bedrock_addon_macros::Json;

use super::{both_backends, new, new_value, refusal};

/// Why a proxy conversion failed.
#[derive(Debug)]
struct Refused;

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("refused")
    }
}

/// A ratio, written through a `Value` proxy that widens it to `f64`.
#[derive(Debug, Json)]
#[schema(via = Value)]
struct Ratio(f32);

impl TryFrom<&Ratio> for Value {
    type Error = Refused;

    fn try_from(ratio: &Ratio) -> Result<Self, Refused> {
        Ok(Value::from(f64::from(ratio.0)))
    }
}

impl TryFrom<Value> for Ratio {
    type Error = Refused;

    #[allow(clippy::cast_possible_truncation, reason = "a test proxy")]
    fn try_from(value: Value) -> Result<Self, Refused> {
        let number = value.as_number().ok_or(Refused)?;
        Ok(Ratio(number.as_f64() as f32))
    }
}

#[test]
fn a_proxied_float_is_written_at_its_declared_width() {
    // The float is written at its declared width, not the proxy's widened double.
    assert_eq!(new(&Ratio(0.1)), "0.1");
    assert_eq!(new_value(&Ratio(0.1), Writing::REAL), "0.1");
}

/// A count written through a `Value` proxy that refuses a negative one.
#[derive(Debug, Json)]
#[schema(via = Value)]
struct Count(i32);

impl TryFrom<&Count> for Value {
    type Error = Refused;

    fn try_from(count: &Count) -> Result<Self, Refused> {
        if count.0 < 0 {
            return Err(Refused);
        }
        Ok(Value::from(format!("#{}", count.0).as_str()))
    }
}

impl TryFrom<Value> for Count {
    type Error = Refused;

    fn try_from(_: Value) -> Result<Self, Refused> {
        Err(Refused)
    }
}

#[derive(Debug, Json)]
struct Counts {
    list: Vec<Count>,
    #[schema(via = Value)]
    field: Celsius,
    #[schema(via = Shown)]
    maybe: Option<Celsius>,
}

/// The text a field's proxy writes.
#[derive(Debug, Json)]
#[schema(transparent)]
struct Shown(String);

/// A temperature, written through its field's proxy.
#[derive(Debug, Clone, Copy)]
struct Celsius(i32);

impl TryFrom<&Celsius> for Value {
    type Error = Refused;

    fn try_from(c: &Celsius) -> Result<Self, Refused> {
        Ok(Value::from(format!("{}C", c.0).as_str()))
    }
}

impl TryFrom<&Option<Celsius>> for Shown {
    type Error = Refused;

    fn try_from(c: &Option<Celsius>) -> Result<Self, Refused> {
        Ok(Shown(c.map_or_else(String::new, |c| format!("{}C?", c.0))))
    }
}

impl TryFrom<Value> for Celsius {
    type Error = Refused;

    fn try_from(_: Value) -> Result<Self, Refused> {
        Err(Refused)
    }
}

impl TryFrom<Shown> for Option<Celsius> {
    type Error = Refused;

    fn try_from(_: Shown) -> Result<Self, Refused> {
        Err(Refused)
    }
}

#[test]
fn a_container_and_a_field_proxy_write_their_proxy() {
    let counts = Counts {
        list: vec![Count(1), Count(2)],
        field: Celsius(20),
        maybe: Some(Celsius(5)),
    };
    assert_eq!(
        both_backends(&counts),
        r##"{"list":["#1","#2"],"field":"20C","maybe":"5C?"}"##
    );
    let none = Counts {
        maybe: None,
        ..counts
    };
    assert_eq!(
        both_backends(&none),
        r##"{"list":["#1","#2"],"field":"20C"}"##
    );
}

#[test]
fn a_failed_proxy_conversion_is_refused_at_its_path() {
    let counts = Counts {
        list: vec![Count(1), Count(-1)],
        field: Celsius(0),
        maybe: None,
    };
    let refused = refusal(&counts, Writing::REAL);
    assert_eq!(refused, ("list/1".to_owned(), Unrepresentable::Unsupported));
}
