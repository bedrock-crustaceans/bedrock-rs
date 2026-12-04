//! The store-info file of a piece: the name and thumbnail it sets and the key a name is looked up
//! under.

use bedrock_addon_family_persona::name_key;

use crate::common::{STORE, hat, lines, only, with_store};

#[test]
fn the_store_name_replaces_the_piece_name() {
    let pieces = with_store(r#"{ "piece_store_name": "b", "piece_thumbnail": "textures/x" }"#);
    assert_eq!(lines(&pieces), Vec::<String>::new());
    let piece = only(&pieces);
    assert_eq!(piece.name_key(), "persona.b.title");
    assert_eq!(piece.thumbnail(), Some("textures/x"));
    assert_eq!(
        piece.store_info.as_ref().unwrap().origin().path.as_str(),
        STORE
    );
}

#[test]
fn a_thumbnail_resolves_with_or_without_its_extension() {
    for thumbnail in ["textures/x", "textures/x.png"] {
        let pieces = with_store(&format!(
            r#"{{ "piece_store_name": "b", "piece_thumbnail": "{thumbnail}" }}"#
        ));
        assert_eq!(lines(&pieces), Vec::<String>::new(), "{thumbnail}");
    }
}

#[test]
fn a_piece_name_becomes_its_persona_title_key_once() {
    for name in ["hat", "persona.hat", "hat.title", "persona.hat.title"] {
        assert_eq!(name_key(name), "persona.hat.title", "{name}");
        let pieces = hat(
            &format!(
                r#"{{ "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "{name}", "piece_type": "persona_hair" }}"#
            ),
            &[],
        );
        assert_eq!(lines(&pieces), Vec::<String>::new());
        assert_eq!(only(&pieces).name_key(), "persona.hat.title");
    }
}

#[test]
fn a_name_that_contains_persona_or_title_keeps_that_part_where_it_is() {
    assert_eq!(name_key(""), "persona..title");
    assert_eq!(
        name_key("dr.default.emote.overheadWave"),
        "persona.dr.default.emote.overheadWave.title"
    );
    // "contains", wherever it is.
    assert_eq!(name_key("x.persona.y"), "x.persona.y.title");
    assert_eq!(name_key("a.title.b"), "persona.a.title.b");
}
