//! Identifiers built from `&'static str`: checked at compile time in a const, at run time
//! outside one.

use bedrock_addon_core::id::{BlockId, GeometryId, Id};
use std::collections::HashSet;

use super::common::assert_same_key;

const RUBY: BlockId = Id::from_static("demo:ruby_block");
const ZOMBIE: GeometryId = Id::from_static("geometry.zombie");

#[test]
fn a_const_id_is_validated_at_compile_time() {
    assert_eq!(RUBY.as_str(), "demo:ruby_block");
    assert_eq!(RUBY.namespace(), Some("demo"));
    assert!(RUBY.is_well_formed());
    assert_same_key(&ZOMBIE, &GeometryId::new("GEOMETRY.ZOMBIE").unwrap());
}

#[test]
fn a_static_id_equals_a_shared_one() {
    let shared = BlockId::new(String::from("demo:ruby_block")).unwrap();
    assert_same_key(&RUBY, &shared);
    let set: HashSet<BlockId> = [RUBY, shared].into_iter().collect();
    assert_eq!(set.len(), 1);
}

#[test]
#[should_panic(expected = "identifier")]
fn a_malformed_static_id_panics_outside_a_const() {
    let text: &'static str = "demo:bad block";
    let _ = BlockId::from_static(text);
}
