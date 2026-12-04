//! `textures` and `carried_textures`: one name, up/down/side, or the six faces.

use bedrock_addon_family_block_client::FaceTextures;

use super::obsidian;
use crate::common::{Found, W, faces, file, load_one, six, vanilla};

fn bad_textures(key: &str) -> Found {
    vanilla(
        "block_client/bad_textures",
        W,
        &format!("{key}/textures"),
        &format!("'minecraft:{key}' | Invalid or incomplete texture list."),
    )
}

#[test]
fn the_three_texture_forms_are_applied() {
    let (loaded, found) = obsidian(r#""textures": "t""#);
    assert_eq!(loaded.block("obsidian").textures, Some(faces(["t"; 6])));
    assert_eq!(found, []);
    let (loaded, found) = obsidian(r#""textures": {"up": "u", "down": "d", "side": "s"}"#);
    assert_eq!(
        loaded.block("obsidian").textures,
        Some(faces(["u", "d", "s", "s", "s", "s"]))
    );
    assert_eq!(found, []);
    let (loaded, found) = obsidian(
        r#""textures": {"east": "e", "west": "w", "south": "s", "north": "n", "down": "d", "up": "u"}"#,
    );
    assert_eq!(
        loaded.block("obsidian").textures,
        Some(faces(["u", "d", "n", "s", "w", "e"]))
    );
    assert_eq!(found, []);
}

#[test]
fn an_empty_texture_name_is_a_name() {
    let (loaded, found) = obsidian(r#""textures": """#);
    assert_eq!(loaded.textures("obsidian"), six(""));
    assert_eq!(found, []);
}

#[test]
fn any_other_texture_shape_is_refused_with_vanilla_s_warning() {
    for textures in [
        // Seven members (vanilla's own `azalea`).
        r#"{"up": "a", "down": "a", "side": "a", "north": "a", "south": "a", "east": "a", "west": "a"}"#,
        // Three members that are not up, down and side.
        r#"{"up": "a", "down": "a", "north": "a"}"#,
        // A face that is not a string.
        r#"{"up": "a", "down": "a", "side": 1}"#,
        r#"{"up": "a", "down": "a", "side": null}"#,
        // Six members, one of them not a face.
        r#"{"up": "a", "down": "a", "north": "a", "south": "a", "west": "a", "side": "a"}"#,
        r#"{"up": "a", "down": "a", "north": "a", "south": "a", "west": "a", "east": 5}"#,
        // Other member counts.
        "{}",
        r#"{"up": "a"}"#,
        r#"{"up": "a", "down": "a"}"#,
        r#"{"up": "a", "down": "a", "side": "a", "north": "a"}"#,
        r#"{"up": "a", "down": "a", "north": "a", "south": "a", "west": "a"}"#,
        // Other JSON types.
        r#"["a"]"#,
        "5",
        "true",
    ] {
        let (loaded, found) = obsidian(&format!(r#""textures": {textures}, "sound": "glass""#));
        assert_eq!(loaded.block("obsidian").textures, None, "{textures}");
        assert_eq!(
            loaded.block("obsidian").sound(),
            "glass",
            "the rest of the entry stays"
        );
        assert_eq!(found, [bad_textures("obsidian")], "{textures}");
    }
}

#[test]
fn a_null_texture_list_is_not_set_and_not_warned_about() {
    let (loaded, found) = obsidian(r#""textures": null"#);
    assert_eq!(loaded.block("obsidian").textures, None);
    assert_eq!(found, []);
}

#[test]
fn carried_textures_take_the_same_forms() {
    let (loaded, found) =
        obsidian(r#""textures": "t", "carried_textures": {"up": "u", "down": "d", "side": "s"}"#);
    let block = loaded.block("obsidian");
    assert_eq!(
        block.carried_textures,
        Some(faces(["u", "d", "s", "s", "s", "s"]))
    );
    assert_eq!(
        block.carried_face_textures(),
        ["u", "d", "s", "s", "s", "s"]
    );
    assert_eq!(found, []);
}

#[test]
fn refused_carried_textures_have_their_own_text_and_fall_back_to_the_textures() {
    let (loaded, found) = obsidian(r#""textures": "t", "carried_textures": 5"#);
    assert_eq!(loaded.block("obsidian").carried_textures, None);
    assert_eq!(loaded.block("obsidian").carried_face_textures(), ["t"; 6]);
    assert_eq!(
        found,
        [vanilla(
            "block_client/bad_carried_textures",
            W,
            "obsidian/carried_textures",
            "'minecraft:obsidian' | Invalid or incomplete carried_textures list."
        )]
    );
}

#[test]
fn a_block_without_textures_draws_the_missing_tile_carried_too() {
    let (loaded, _) = obsidian(r#""sound": "x""#);
    assert_eq!(
        loaded.block("obsidian").face_textures(),
        ["missing_tile"; 6]
    );
    assert_eq!(
        loaded.block("obsidian").carried_face_textures(),
        ["missing_tile"; 6]
    );
}

#[test]
fn the_texts_name_the_block_not_the_key() {
    let loaded = load_one(&file(
        r#""Obsidian": {"textures": 5}, "demo:Lamp": {"textures": 5}"#,
    ));
    let texts: Vec<(String, String)> = loaded.found().into_iter().map(|f| (f.at, f.text)).collect();
    assert_eq!(
        texts,
        [
            (
                "Obsidian/textures".to_owned(),
                "'minecraft:obsidian' | Invalid or incomplete texture list.".to_owned()
            ),
            (
                "demo:Lamp/textures".to_owned(),
                "'demo:Lamp' | Invalid or incomplete texture list.".to_owned()
            ),
        ]
    );
}

#[test]
fn one_texture_name_is_the_same_name_on_six_faces() {
    assert_eq!(
        FaceTextures::All("t".to_owned()).to_six_faces(),
        faces(["t"; 6])
    );
}
