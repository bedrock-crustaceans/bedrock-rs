//! Strict `new` against lenient `parse`: what is refused, and what is kept as written.

use bedrock_addon_core::id::{BlockId, GeometryId, IdError, SoundEventName, TexturePath};

use super::common::assert_same_key;

#[test]
fn empty_text_is_rejected() {
    assert!(matches!(BlockId::new(""), Err(IdError::Empty)));
    assert!(matches!(SoundEventName::new(""), Err(IdError::Empty)));
    assert!(matches!(TexturePath::new(""), Err(IdError::Empty)));
}

#[test]
fn an_empty_namespace_or_path_is_empty() {
    assert!(matches!(BlockId::new(":stone"), Err(IdError::Empty)));
    assert!(matches!(BlockId::new("demo:"), Err(IdError::Empty)));
}

#[test]
fn whitespace_in_a_namespaced_id_is_an_invalid_char() {
    assert!(matches!(
        BlockId::new("demo:ruby block"),
        Err(IdError::InvalidChar { index: 9, ch: ' ' })
    ));
}

#[test]
fn a_second_colon_in_a_block_id_is_an_invalid_char() {
    assert!(matches!(
        BlockId::new("a:b:c"),
        Err(IdError::InvalidChar { index: 3, ch: ':' })
    ));
}

#[test]
fn an_angle_bracket_outside_an_entity_event_is_an_invalid_char() {
    assert!(matches!(
        BlockId::new("demo:a<b>"),
        Err(IdError::InvalidChar { index: 6, ch: '<' })
    ));
}

#[test]
fn a_namespaced_id_longer_than_the_limit_is_too_long() {
    let long = format!("demo:{}", "a".repeat(70_000));
    assert!(matches!(BlockId::new(long), Err(IdError::TooLong)));
}

#[test]
fn lenient_parse_keeps_every_malformed_text_as_written() {
    for text in ["", "demo:ruby block", "a:b:c", ":x", "minecraft:"] {
        let id = BlockId::parse(text);
        assert_eq!(id.as_str(), text);
        assert!(!id.is_well_formed(), "{text:?} is not well formed");
        assert!(BlockId::new(text).is_err());
    }
    let wrong = GeometryId::parse("animation.zombie");
    assert!(!wrong.is_well_formed());
    assert_eq!(wrong.as_str(), "animation.zombie");
}

#[test]
fn lenient_parse_of_a_good_text_is_well_formed_and_equal_to_new() {
    let parsed = BlockId::parse("minecraft:stone");
    assert!(parsed.is_well_formed());
    assert_same_key(&parsed, &BlockId::new("stone").unwrap());
}

#[test]
fn errors_render_their_rule() {
    assert_eq!(IdError::Empty.to_string(), "empty identifier");
    assert_eq!(
        IdError::InvalidChar { index: 3, ch: ' ' }.to_string(),
        "invalid character ' ' at byte 3"
    );
}
