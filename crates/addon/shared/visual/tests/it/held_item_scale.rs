//! `held_item_scale`: a number, or Molang.

use bedrock_addon_core::molang::Molang;
use bedrock_addon_shared_visual::HeldItemScale;

use crate::common::*;

#[test]
fn a_number_is_read_as_a_number() {
    assert_eq!(
        read::<HeldItemScale>("2").unwrap(),
        HeldItemScale::Number(2.0)
    );
    assert_eq!(
        read::<HeldItemScale>("0.5").unwrap(),
        HeldItemScale::Number(0.5)
    );
}

#[test]
fn a_string_is_read_as_molang() {
    assert!(matches!(
        read::<HeldItemScale>(r#""query.is_on_screen ? 1.5 : 1.0""#).unwrap(),
        HeldItemScale::Molang(Molang::Expr(source)) if source.as_str() == "query.is_on_screen ? 1.5 : 1.0"
    ));
}

/// "Any other non-null value is compiled as Molang", as the game does.
#[test]
fn a_boolean_is_read_as_molang() {
    assert_eq!(
        read::<HeldItemScale>("true").unwrap(),
        HeldItemScale::Molang(Molang::Bool(true))
    );
}

#[test]
fn null_is_no_scale() {
    assert!(read::<HeldItemScale>("null").is_none());
}
