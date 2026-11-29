//! `json!`: a [`Value`](crate::Value) from JSON-like syntax.

/// A [`Value`](crate::Value) from JSON-like syntax.
///
/// `null`, `true` and `false` are the literals; `[..]` is an array and `{..}` an object, each
/// member a key, a colon and a value, separated by commas (a trailing one is allowed). A key
/// is a string literal or any expression in parentheses that converts into a `String`. Any
/// other value is an expression converted with `Value::from`: a number keeps its type's tag
/// (`1` is an integer, `1.0` a real, an `f32` the real its shortest decimal reads as), an
/// `Option` is `null` when it is `None`. An expression with a comma at its top level goes in
/// parentheses.
///
/// ```
/// use bedrock_addon_json::{Value, json};
///
/// let name = "minecraft:zombie";
/// let value = json!({
///     "format_version": "1.21.0",
///     "identifier": name,
///     "rolls": [1, 2.5, null],
///     ("is_" .to_owned() + "spawnable"): true,
/// });
/// assert_eq!(value["identifier"].as_str(), Some(name));
/// assert_eq!(value["rolls"][1].as_f64(), Some(2.5));
/// assert_eq!(value["is_spawnable"], Value::TRUE);
/// ```
#[macro_export]
macro_rules! json {
    (null) => {
        $crate::Value::Null
    };
    (true) => {
        $crate::Value::Bool(true)
    };
    (false) => {
        $crate::Value::Bool(false)
    };
    ([]) => {
        $crate::Value::Array(::std::vec::Vec::new())
    };
    ([ $($elements:tt)+ ]) => {
        $crate::Value::Array($crate::__json_array!([] $($elements)+))
    };
    ({}) => {
        $crate::Value::Object($crate::Object::new())
    };
    ({ $($members:tt)+ }) => {{
        let mut object = $crate::Object::new();
        $crate::__json_object!(object $($members)+);
        $crate::Value::Object(object)
    }};
    ($other:expr) => {
        $crate::Value::from($other)
    };
}

/// The elements of a `json!` array: the ones done in the brackets, then the tokens left.
#[doc(hidden)]
#[macro_export]
macro_rules! __json_array {
    ([ $($done:expr,)* ]) => {
        ::std::vec![$($done,)*]
    };
    ([ $($done:expr,)* ] null $(, $($rest:tt)*)?) => {
        $crate::__json_array!([ $($done,)* $crate::json!(null), ] $($($rest)*)?)
    };
    ([ $($done:expr,)* ] true $(, $($rest:tt)*)?) => {
        $crate::__json_array!([ $($done,)* $crate::json!(true), ] $($($rest)*)?)
    };
    ([ $($done:expr,)* ] false $(, $($rest:tt)*)?) => {
        $crate::__json_array!([ $($done,)* $crate::json!(false), ] $($($rest)*)?)
    };
    ([ $($done:expr,)* ] [ $($array:tt)* ] $(, $($rest:tt)*)?) => {
        $crate::__json_array!([ $($done,)* $crate::json!([ $($array)* ]), ] $($($rest)*)?)
    };
    ([ $($done:expr,)* ] { $($object:tt)* } $(, $($rest:tt)*)?) => {
        $crate::__json_array!([ $($done,)* $crate::json!({ $($object)* }), ] $($($rest)*)?)
    };
    ([ $($done:expr,)* ] $next:expr $(, $($rest:tt)*)?) => {
        $crate::__json_array!([ $($done,)* $crate::Value::from($next), ] $($($rest)*)?)
    };
}

/// The members of a `json!` object, inserted into `$object` one by one.
#[doc(hidden)]
#[macro_export]
macro_rules! __json_object {
    ($object:ident) => {};
    ($object:ident $key:tt : null $(, $($rest:tt)*)?) => {
        $object.insert($key, $crate::json!(null));
        $crate::__json_object!($object $($($rest)*)?);
    };
    ($object:ident $key:tt : true $(, $($rest:tt)*)?) => {
        $object.insert($key, $crate::json!(true));
        $crate::__json_object!($object $($($rest)*)?);
    };
    ($object:ident $key:tt : false $(, $($rest:tt)*)?) => {
        $object.insert($key, $crate::json!(false));
        $crate::__json_object!($object $($($rest)*)?);
    };
    ($object:ident $key:tt : [ $($array:tt)* ] $(, $($rest:tt)*)?) => {
        $object.insert($key, $crate::json!([ $($array)* ]));
        $crate::__json_object!($object $($($rest)*)?);
    };
    ($object:ident $key:tt : { $($inner:tt)* } $(, $($rest:tt)*)?) => {
        $object.insert($key, $crate::json!({ $($inner)* }));
        $crate::__json_object!($object $($($rest)*)?);
    };
    ($object:ident $key:tt : $value:expr $(, $($rest:tt)*)?) => {
        $object.insert($key, $crate::Value::from($value));
        $crate::__json_object!($object $($($rest)*)?);
    };
}
