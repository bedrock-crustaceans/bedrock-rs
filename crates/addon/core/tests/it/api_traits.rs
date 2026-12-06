//! The std traits the public types of the core implement: `Debug` without a content bound,
//! `Clone`/`Hash`/`Eq` where the data allows, conversions and iterator traits.

use std::error::Error;
use std::fmt::Debug;
use std::str::FromStr;

use bedrock_addon_core::id::IdError;
use bedrock_addon_core::load::{AppData, LoadOptions};
use bedrock_addon_core::pack_identity::{PackPath, PathRejected};
use bedrock_addon_core::versioning::testing::{Checks, FailureKind};
use bedrock_addon_core::versioning::{UpgradeCx, ValidateCx};
use bedrock_addon_json::UnknownMembers;
use bedrock_addon_json::{EncodeError, JsonSlice, Value, WriteStyle};

fn assert_debug<T: Debug>() {}
fn assert_clone<T: Clone>() {}
fn assert_eq_hash<T: Eq + std::hash::Hash>() {}
fn assert_error<T: Error>() {}

#[test]
fn the_borrowing_and_context_types_are_debug() {
    assert_debug::<LoadOptions>();
    assert_debug::<UpgradeCx<'_>>();
    assert_debug::<ValidateCx<'_>>();
    assert_debug::<Checks<'_>>();
    assert_clone::<Checks<'_>>();
}

#[test]
fn load_options_debug_shows_whether_built_ins_are_set() {
    let text = format!("{:?}", LoadOptions::default());
    assert!(text.contains("built_ins: \"absent\""), "{text}");
}

#[test]
fn the_error_types_derive_what_the_data_allows() {
    assert_error::<FailureKind>();
    assert_clone::<IdError>();
    assert_eq_hash::<IdError>();
    assert_clone::<EncodeError>();
    assert_eq_hash::<WriteStyle>();
    assert_eq_hash::<JsonSlice<'_>>();
    assert_eq_hash::<bedrock_addon_json::Span>();
    assert_eq!(
        bedrock_addon_json::Span::default(),
        bedrock_addon_json::Span::default()
    );
    assert_eq!(AppData::default(), AppData::default());
}

#[test]
fn extra_collects_extends_and_counts() {
    let mut extra: UnknownMembers = [("b".to_owned(), Value::from(1_i64))].into_iter().collect();
    extra.extend([("a".to_owned(), Value::from(2_i64))]);
    assert_eq!(extra.len(), 2);
    let keys: Vec<&str> = extra.iter().map(|(key, _)| key).collect();
    assert_eq!(keys, ["b", "a"]);
}

#[test]
fn a_pack_path_parses_from_str_and_try_from() {
    assert_eq!(
        PackPath::from_str("blocks\\ruby.json").unwrap(),
        PackPath::new("blocks/ruby.json").unwrap()
    );
    assert_eq!(
        PackPath::try_from("a/b").unwrap(),
        PackPath::new("a/b").unwrap()
    );
    assert!(matches!(
        "a/../b".parse::<PackPath>(),
        Err(PathRejected::DotSegment { .. })
    ));
}
