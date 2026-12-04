//! `HexOr`: the text form is kept as written (even a text that is no colour), the array form
//! reads exactly its channels, and both write back as read (a unit channel written as an
//! integer token comes back as a real).

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::molang::JsonType;
use bedrock_addon_core::schema::{Schema, SchemaCx};
use bedrock_addon_core::shared::ShapeErrorKind;
use bedrock_addon_core::versioning::Reading;
use bedrock_addon_json::{JsonPath, Value};
use bedrock_addon_shared_shapes::HexOr;
use bedrock_addon_test_support::value::{compact, read, round_trip};

/// The read error of `HexOr<C>` for `json` (the value itself, not through a typed reader).
fn error<C: bedrock_addon_shared_shapes::Channels + std::fmt::Debug>(json: &str) -> ShapeErrorKind {
    let value: Value = bedrock_addon_json::from_str_jsonc(json).expect("JSON");
    HexOr::<C>::try_from(value).expect_err("must be rejected")
}

#[test]
fn the_text_form_is_kept_as_written() {
    let color: HexOr<[i32; 3]> = round_trip(r##""#a0B1c2""##);
    assert_eq!(color, HexOr::Hex("#a0B1c2".to_owned()));
    // A text that is no colour is kept, so a later check can report it.
    let color: HexOr<[i32; 3]> = round_trip(r#""red""#);
    assert_eq!(color, HexOr::Hex("red".to_owned()));
    assert_eq!(color.rgb(), None);
}

#[test]
fn integer_channels_are_kept_unclamped_and_clamped_on_use() {
    let color: HexOr<[i32; 3]> = round_trip("[-5, 300, 7]");
    assert_eq!(color, HexOr::Array([-5, 300, 7]));
    assert_eq!(color.rgb(), Some([0, 255, 7]));
    let color: HexOr<[i32; 4]> = round_trip("[1, 2, 3, 400]");
    assert_eq!(color.rgba(), Some([1, 2, 3, 255]));
}

#[test]
fn an_eight_digit_text_gives_rgba_and_a_six_digit_one_none() {
    let hex: HexOr<[i32; 4]> = round_trip(r##""#01020304""##);
    assert_eq!(hex.rgba(), Some([1, 2, 3, 4]));
    assert_eq!(HexOr::<[i32; 4]>::Hex("#010203".into()).rgba(), None);
}

#[test]
fn an_array_of_the_wrong_shape_is_refused() {
    assert_eq!(
        error::<[i32; 3]>("[1, 2]"),
        ShapeErrorKind::ArrayLength {
            expected: "exactly 3",
            len: 2
        }
    );
    assert_eq!(
        error::<[i32; 4]>("[1, 2, 3]"),
        ShapeErrorKind::ArrayLength {
            expected: "exactly 4",
            len: 3
        }
    );
    assert_eq!(
        error::<[i32; 3]>("[1, 2.0, 3]"),
        ShapeErrorKind::WrongType {
            expected: "a colour string or an array of integers",
            found: JsonType::Number
        }
    );
    assert_eq!(
        error::<[i32; 3]>("7"),
        ShapeErrorKind::WrongType {
            expected: "a colour string or an array of integers",
            found: JsonType::Number
        }
    );
    assert_eq!(
        error::<[i32; 3]>("[1, 2, 3000000000]"),
        ShapeErrorKind::OutOfRange
    );
    assert_eq!(error::<[u8; 3]>("[1, 2, 256]"), ShapeErrorKind::OutOfRange);
    assert_eq!(error::<[u8; 3]>("[1, 2, -1]"), ShapeErrorKind::OutOfRange);
    assert!(read::<HexOr<[i32; 3]>>("[1, 2]").is_none());
}

#[test]
fn byte_channels_are_scaled_to_unit_channels() {
    let color: HexOr<[u8; 3]> = round_trip("[255, 128, 0]");
    assert_eq!(color.unit_rgb(), [1.0, 128.0 / 255.0, 0.0]);
}

#[test]
fn unit_channels_are_kept_unclamped_and_clamped_on_use() {
    let color: HexOr<[f32; 3]> = round_trip("[1.5, -0.2, 0.5]");
    assert_eq!(color, HexOr::Array([1.5, -0.2, 0.5]));
    assert_eq!(color.unit_rgb(), [1.0, 0.0, 0.5]);
}

#[test]
fn an_integer_unit_channel_reads_and_writes_as_a_real() {
    // A unit channel is a number: an integer token reads, and writes as a real.
    let color: HexOr<[f32; 3]> = read("[1, 0, 0.1]").unwrap();
    assert_eq!(color, HexOr::Array([1.0, 0.0, 0.1]));
    assert_eq!(compact(&color), "[1.0,0.0,0.1]");
}

#[test]
fn a_text_gives_unit_channels_with_zero_for_a_pair_that_is_not_hex() {
    // The fog's reading of a text: 0 for a digit pair that is not hex.
    assert_eq!(
        HexOr::<[u8; 3]>::Hex("#ff00zz".into()).unit_rgb(),
        [1.0, 0.0, 0.0]
    );
    assert_eq!(
        HexOr::<[f32; 3]>::Hex("#FF0080".into()).unit_rgb(),
        [1.0, 0.0, 128.0 / 255.0]
    );
}

/// The generic colours held by a `#[derive(Schema)]` struct, as a family holds them: the derive's
/// check and Molang walks reach them through their hand `SchemaFields` and `MolangFields` impls
/// (the derive takes no generics, and the leaf macros none either).
#[derive(Clone, Debug, PartialEq, Schema)]
struct Holder {
    #[schema(min = 0)]
    count: i32,
    color: HexOr<[i32; 3]>,
    tint: Option<HexOr<[f32; 3]>>,
}

#[test]
fn a_derived_struct_reads_and_writes_its_colours() {
    let holder: Holder =
        round_trip(r##"{"count": -1, "color": "#a0b0c0", "tint": [1.0, 0.5, 0.0]}"##);
    assert_eq!(holder.color, HexOr::Hex("#a0b0c0".to_owned()));
    assert_eq!(holder.tint, Some(HexOr::Array([1.0, 0.5, 0.0])));
}

#[test]
fn a_derived_check_walks_past_its_colours() {
    let mut holder: Holder =
        round_trip(r##"{"count": -1, "color": "#a0b0c0", "tint": [1.0, 0.5, 0.0]}"##);
    // The derive's check walks the struct: its own bound tells, the shapes walk nothing.
    let mut found = Diagnostics::default();
    let mut cx = SchemaCx::new(Reading::DOCUMENT, JsonPath::new(), &mut found);
    holder.check(&mut cx);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(Holder::triggers().is_empty());
}
