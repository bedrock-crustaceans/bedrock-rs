//! What a load reads from the pack: only the files it parses, and the pack-root geometry file by
//! name alone.

use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_persona::PersonaPiece;

use crate::common::{
    HAT_NAME, META, Watched, builtin_pack, lines, load, meta, only, ordinary_pack, piece_pack,
};

#[test]
fn a_load_reads_only_the_files_it_parses() {
    let pack = piece_pack(&[
        (
            META,
            r#"{ "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "hat", "piece_type": "persona_emote", "texture_sources": [{ "texture": "hat", "tint_map": "hat_tintmap" }], "geometry_sources": [{ "geometry": "g" }], "animation_sources": [{ "name": "animation.wave", "animationFile": "wave.animation.json" }, { "name": "animation.wave", "animationFile": "wave.animation.json" }] }"#,
        ),
        ("pieces/hat/hat.png", "png"),
        ("pieces/hat/hat_tintmap.tga", "tga"),
        ("pieces/hat/hat.geometry.json", r#"{ "g": {} }"#),
        (
            "pieces/hat/hat.store_info.json",
            r#"{ "piece_store_name": "hat", "piece_thumbnail": "textures/thumb" }"#,
        ),
        (
            "pieces/hat/wave.animation.json",
            r#"{ "animations": { "animation.wave": {} } }"#,
        ),
        ("pieces/hat/texts/en_US.lang", "persona.offer.title=Wave\n"),
        (
            "pieces/hat/texts/de_DE.lang",
            "persona.offer.title=Winken\n",
        ),
        ("pieces/hat/unused.json", "{}"),
        ("textures/thumb.png", "png"),
        ("texts/en_US.lang", "a=b\n"),
        ("texts/de_DE.lang", "a=b\n"),
        ("contents.json", "{}"),
    ]);
    let watched = Watched::new(&pack, &[]);
    let pieces = PersonaPiece::load_all(&watched);
    assert_eq!(lines(&pieces), Vec::<String>::new());
    let read = watched.reads();
    assert_eq!(
        read,
        [
            "pieces/hat/hat.geometry.json",
            "pieces/hat/hat.meta.json",
            "pieces/hat/hat.store_info.json",
            "pieces/hat/texts/en_US.lang",
            // Named by two entries, read once.
            "pieces/hat/wave.animation.json",
        ]
    );
}

#[test]
fn the_pack_root_geometry_file_is_named_and_not_read() {
    // The client loads the pack-root `geometry.json` as a model pack. No rule of a piece looks
    // a name up in it, so the load names the file and leaves its bytes (here: no JSON at all)
    // to the geometry reader.
    let pack = piece_pack(&[
        (
            META,
            &meta(r#""geometry_sources": [{ "geometry": "geometry.shared" }]"#),
        ),
        ("geometry.json", "not read"),
        ("texts/en_US.lang", HAT_NAME),
    ]);
    let watched = Watched::new(&pack, &[]);
    let pieces = PersonaPiece::load_all(&watched);
    assert_eq!(
        pieces.shared_geometry.as_ref().map(PackPath::as_str),
        Some("geometry.json")
    );
    assert_eq!(watched.reads(), [META, "texts/en_US.lang"]);
}

#[test]
fn a_model_is_looked_up_in_the_pieces_own_geometry_file_alone() {
    let pack = piece_pack(&[
        (
            META,
            &meta(r#""geometry_sources": [{ "geometry": "geometry.shared" }]"#),
        ),
        ("geometry.json", "{ \"geometry.shared\": {} }"),
        ("texts/en_US.lang", HAT_NAME),
    ]);
    let pieces = load(&pack);
    assert_eq!(
        lines(&pieces),
        [format!(
            "error persona/geometry_name_not_found {META} geometry_sources/0/geometry"
        )]
    );
    assert!(only(&pieces).geometry.is_none());
}

#[test]
fn only_a_geometry_json_at_the_root_is_the_shared_geometry() {
    let elsewhere = load(&piece_pack(&[
        (META, &meta("")),
        ("Geometry.json", "{}"),
        ("geometry.JSON", "{}"),
        ("pieces/geometry.json", "{}"),
        ("pieces/hat/geometry.json", "{}"),
        ("texts/en_US.lang", HAT_NAME),
    ]));
    assert_eq!(elsewhere.shared_geometry, None);
    assert_eq!(lines(&elsewhere), Vec::<String>::new());
}

#[test]
fn a_built_in_pack_has_a_shared_geometry_file_at_its_root() {
    let built_in = load(&builtin_pack(&[("geometry.json", "{}")]));
    assert_eq!(
        built_in.shared_geometry.as_ref().map(PackPath::as_str),
        Some("geometry.json")
    );
}

#[test]
fn an_ordinary_pack_has_no_shared_geometry_file() {
    let ordinary = load(&ordinary_pack(&[("geometry.json", "{}")]));
    assert_eq!(ordinary.shared_geometry, None);
    assert_eq!(lines(&ordinary), Vec::<String>::new());
}

#[test]
fn the_packs_names_are_read_only_when_a_name_needs_them() {
    let pack = piece_pack(&[
        (META, &meta("")),
        ("texts/en_US.lang", "persona.hat.title=Hat\n"),
        ("texts/de_DE.lang", "a=b\n"),
    ]);
    let watched = Watched::new(&pack, &[]);
    let pieces = PersonaPiece::load_all(&watched);
    assert_eq!(lines(&pieces), Vec::<String>::new());
    let read = watched.reads();
    assert_eq!(read, [META, "texts/de_DE.lang", "texts/en_US.lang"]);
}
