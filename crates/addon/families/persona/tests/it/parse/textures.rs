//! The texture view of a meta file: the entries the game's texture builder takes from the texture
//! and geometry sources, and the defaults it gives their members.

use bedrock_addon_family_persona::{PieceMetadata, TextureSource};

use crate::common::{found, hat, meta, value};

#[test]
fn an_entry_with_an_empty_texture_is_no_texture_of_the_builder() {
    // `texture` is required from 1.26.40 (`rules::strict`); an empty one is a texture the
    // builder skips.
    let pieces = hat(
        &meta(
            r#""texture_sources": [{ "texture": "", "tint_map": "x_tintmap" }, { "texture": "hat" }]"#,
        ),
        &[("hat.png", "png")],
    );
    let meta = value(&pieces);
    assert_eq!(meta.texture_sources.as_ref().map(Vec::len), Some(2));
    let textures = meta.textures();
    assert_eq!(textures.len(), 1);
    assert_eq!(textures[0].texture, "hat");
}

#[test]
fn a_geometry_source_is_a_texture_of_the_builder_only_when_it_names_a_texture() {
    // Vanilla's 116 geometry sources name no texture: the builder skips them and nothing is
    // lost. One that sets a texture member but no texture loses that member.
    let pieces = hat(
        &meta(
            r#""geometry_sources": [{ "geometry": "geometry.hat" }, { "geometry": "geometry.hat", "tint_map": "t" }, { "geometry": "geometry.hat", "texture": "" }, { "geometry": "geometry.hat", "frames": 2 }, { "geometry": "geometry.hat", "animated": true }, { "geometry": "geometry.hat", "texture": "hat", "tint_map": "hat" }]"#,
        ),
        &[
            ("hat.png", "png"),
            ("hat.geometry.json", r#"{ "geometry.hat": {} }"#),
        ],
    );
    let textures = value(&pieces).textures();
    assert_eq!(textures.len(), 1);
    assert_eq!(textures[0].geometry_source, Some(5));
    assert_eq!(textures[0].tint_map.as_deref(), Some("hat"));
}

#[test]
fn a_texture_source_left_at_its_defaults_reads_with_the_games_defaults() {
    let pieces = hat(
        &meta(r#""texture_sources": [{ "texture": "hat" }]"#),
        &[("hat.png", "png")],
    );
    assert_eq!(found(&pieces), Vec::<String>::new());
    let read = value(&pieces);
    let source = &read.texture_sources.as_ref().unwrap()[0];
    assert_eq!(
        (
            source.animated,
            source.frames,
            source.use_face_uv,
            &source.tint_map
        ),
        (None, None, None, &None)
    );
    assert_eq!(read.allow_tint_override, None);
    assert!(read.allows_tint_override());
    let texture = &read.textures()[0];
    assert!(!texture.animated);
    assert_eq!(texture.frames, 1);
    assert!(!texture.use_face_uv);
    assert_eq!(texture.geometry_source, None);
}

#[test]
fn the_members_set_on_texture_and_geometry_sources_are_on_the_texture_view() {
    let set = hat(
        &meta(
            r#""allow_tint_override": false, "texture_sources": [{ "texture": "hat", "animated": true, "frames": 2, "use_face_uv": true, "tint_map": "hat" }], "geometry_sources": [{ "geometry": "geometry.hat", "texture": "hat", "animated": true, "frames": 3 }]"#,
        ),
        &[
            ("hat.png", "png"),
            ("hat.geometry.json", r#"{ "geometry.hat": {} }"#),
        ],
    );
    assert_eq!(found(&set), Vec::<String>::new());
    let meta = value(&set);
    assert!(!meta.allows_tint_override());
    let textures = meta.textures();
    assert!(textures[0].animated && textures[0].use_face_uv);
    assert_eq!(textures[0].frames, 2);
    assert_eq!(textures[0].tint_map.as_deref(), Some("hat"));
    assert!(textures[1].animated);
    assert_eq!(textures[1].frames, 3);
    // Never read for a geometry source.
    assert!(!textures[1].use_face_uv);
}

#[test]
fn frames_that_are_a_whole_number_of_32_bits_load_as_written() {
    // `optional<int>`: a whole number of 32 bits loads.
    for (frames, read) in [
        ("2", 2),
        ("0", 0),
        ("-1", -1),
        ("2147483647", i32::MAX),
        ("-2147483648", i32::MIN),
    ] {
        let pieces = hat(
            &meta(&format!(
                r#""texture_sources": [{{ "texture": "hat", "frames": {frames} }}]"#
            )),
            &[("hat.png", "png")],
        );
        assert_eq!(found(&pieces), Vec::<String>::new(), "{frames}");
        let source = &value(&pieces).texture_sources.as_ref().unwrap()[0];
        assert_eq!(source.frames, Some(read), "{frames}");
        assert_eq!(value(&pieces).textures()[0].frames, read, "{frames}");
    }
}

#[test]
fn a_geometry_source_without_frames_has_the_games_default_of_one() {
    let pieces = hat(
        &meta(
            r#""texture_sources": [{ "texture": "hat" }], "geometry_sources": [{ "geometry": "g", "texture": "hat", "frames": 3 }]"#,
        ),
        &[("hat.png", "png"), ("hat.geometry.json", r#"{ "g": {} }"#)],
    );
    let textures = value(&pieces).textures();
    assert_eq!(textures[0].frames, 1);
    assert_eq!(textures[1].frames, 3);
    assert_eq!(textures[1].geometry_source, Some(0));
}

#[test]
fn the_frame_count_of_a_model_built_by_hand_is_the_games_integer_conversion() {
    // A model built by hand may hold `frames` as written in `extra` (no loaded file does):
    // the frame count is what the JSON library's int conversion makes of it.
    for (frames, read) in [
        ("2.5", 2),
        ("-1e39", i32::MIN),
        ("4294967298", 2),
        ("null", 1),
        ("true", 1),
        (r#""2""#, 0),
    ] {
        let mut meta = PieceMetadata::default();
        let mut source = TextureSource::default();
        source.texture = Some("hat".to_owned());
        source.extra.insert(
            "frames".to_owned(),
            bedrock_addon_json::from_str_jsonc(frames).unwrap(),
        );
        meta.texture_sources = Some(vec![source]);
        assert_eq!(meta.textures()[0].frames, read, "{frames}");
    }
}
