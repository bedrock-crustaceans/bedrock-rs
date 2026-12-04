//! Members of a meta file read into the typed value: the body variant, the zone, and the text
//! the way the game's reader takes it.

use bedrock_addon_family_persona::{BodySize, Written, Zones};

use crate::common::{found, hat, hat_with, load_hat, meta, value};

#[test]
fn a_piece_without_a_body_variant_is_medium() {
    let absent = hat_with("");
    assert_eq!(found(&absent), Vec::<String>::new());
    assert_eq!(value(&absent).body_variant, None);
    assert_eq!(value(&absent).body_variant(), BodySize::Medium);
}

#[test]
fn an_empty_body_variant_is_the_unspecified_size_and_reads_as_medium() {
    // The empty text is the bound constant 5, which the game takes for medium.
    let empty = hat_with(r#""body_variant": """#);
    assert_eq!(found(&empty), Vec::<String>::new());
    assert_eq!(
        value(&empty).body_variant,
        Some(Written::Known(BodySize::Unspecified))
    );
    assert_eq!(value(&empty).body_variant(), BodySize::Medium);
}

#[test]
fn each_body_variant_name_reads_as_its_size() {
    for (name, size) in [
        ("smaller", BodySize::Smaller),
        ("small", BodySize::Small),
        ("medium", BodySize::Medium),
        ("tall", BodySize::Tall),
    ] {
        let pieces = hat_with(&format!(r#""body_variant": "{name}""#));
        assert_eq!(found(&pieces), Vec::<String>::new());
        assert_eq!(value(&pieces).body_variant(), size);
    }
}

#[test]
fn a_zone_may_be_one_text() {
    let one = hat_with(r#""zone": "body_front_upper""#);
    assert_eq!(found(&one), Vec::<String>::new());
    assert_eq!(
        value(&one).zone,
        Some(Zones::One("body_front_upper".to_owned()))
    );
}

#[test]
fn a_zone_may_be_a_list_of_texts() {
    let many = hat_with(r#""zone": ["a", "b"]"#);
    assert_eq!(found(&many), Vec::<String>::new());
    assert_eq!(
        value(&many).zone,
        Some(Zones::Many(vec!["a".to_owned(), "b".to_owned()]))
    );
    assert_eq!(value(&many).zone.as_ref().unwrap().as_slice().len(), 2);
}

#[test]
fn a_geometry_source_has_a_zone_of_its_own() {
    let source = hat(
        &meta(r#""geometry_sources": [{ "geometry": "g", "zone": ["head", "body"] }]"#),
        &[("hat.geometry.json", r#"{ "g": {} }"#)],
    );
    let sources = value(&source).geometry_sources.as_ref().unwrap();
    assert_eq!(
        sources[0].zone,
        Some(Zones::Many(vec!["head".to_owned(), "body".to_owned()]))
    );
}

#[test]
fn a_meta_file_with_a_byte_order_mark_comments_and_a_repeated_member_reads_as_the_game_reads_it() {
    // A byte-order mark, comments and a member written twice (the last stands).
    let text = "\u{feff}// a comment\n{ \"piece_id\": \"x\", \"piece_name\": \"first\", /* another */ \"piece_type\": \"persona_hair\", \"piece_name\": \"hat\" }";
    let pieces = load_hat(text);
    assert_eq!(found(&pieces), Vec::<String>::new());
    assert_eq!(value(&pieces).piece_name.as_deref(), Some("hat"));
}
