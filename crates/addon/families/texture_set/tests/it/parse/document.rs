//! The document around the layers: what is JSON to the reader, the empty file, the root's
//! members and the payload.

use bedrock_addon_core::diagnostic::Severity::Info;
use bedrock_addon_core::document::Content;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_texture_set::{LOADER, LayerKind, LayerValue, TextureName, TextureSet};

use crate::common::{
    PAYLOAD, STONE, STONE_SET, UNKNOWN, error, load_fixture, rendered, rgba, schema_failed,
    stone_path as path, unknown_option, warning,
};

#[test]
fn a_file_that_is_no_json_fails_to_parse() {
    let loaded = load_fixture("unclosed_json");
    let unclosed = loaded.rejected(STONE);
    assert_eq!(unclosed.len(), 1, "{unclosed:?}");
    assert_eq!(
        unclosed[0],
        warning(
            "texture_set/set_no_json",
            "",
            &format!("Failed to parse texture set JSON file ({STONE_SET})")
        )
    );
}

// Content after the root value is no parse failure: the client's reader stops at the end of the
// root value (the same `Json::Reader` as the atlases).
#[test]
fn content_after_the_root_value_is_ignored_with_an_information() {
    let loaded = load_fixture("content_after_the_root");
    let document = loaded.set(STONE);
    assert!(document.color.is_some());
    let found = crate::common::rendered(document.diagnostics().iter());
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        (found[0].0, found[0].1, found[0].2.as_str()),
        ("core/syntax", Info, "")
    );
}

#[test]
fn comments_are_allowed() {
    let loaded = load_fixture("comments");
    assert_eq!(
        loaded.set(STONE).color,
        Some(LayerValue::Array(rgba(1, 2, 3, 4)))
    );
    assert_eq!(loaded.findings(), []);
}

// The client asserts on an empty file and shows the missing texture.
#[test]
fn an_empty_file_is_refused_with_the_assert_s_information() {
    // The `handleAssert` of `loadOrCreateTextureSetDefinition`: an information with
    // its text; the set is not loaded.
    let loaded = load_fixture("empty_file");
    assert_eq!(
        loaded.rejected(STONE),
        [(
            "texture_set/set_empty",
            Info,
            String::new(),
            "load function reported OK, but storage is empty - is the file empty? Something went wrong.".to_owned()
        )]
    );
}

#[test]
fn another_root_member_is_an_unknown_member() {
    let loaded = load_fixture("extra_root_member");
    assert_eq!(
        loaded.rejected(STONE),
        [
            error("core/unrecognized_field", "description", UNKNOWN),
            schema_failed()
        ]
    );
}

#[test]
fn a_file_without_the_payload_misses_a_required_child() {
    let rejected = TextureSet::parse(
        &path(),
        br#"{ "format_version": "1.21.30" }"#,
        &LoadContext::detached(),
    )
    .expect_err("rejected");
    assert_eq!(
        rendered(rejected.diagnostics.iter()),
        [
            error(
                "texture_set/set_required_child",
                "",
                "Required child minecraft:texture_set not found"
            ),
            schema_failed()
        ]
    );
}

#[test]
fn a_payload_that_is_no_object_fits_no_schema_child() {
    let rejected = TextureSet::parse(
        &path(),
        br#"{ "format_version": "1.21.30", "minecraft:texture_set": [] }"#,
        &LoadContext::detached(),
    )
    .expect_err("rejected");
    assert_eq!(
        rendered(rejected.diagnostics.iter()),
        [unknown_option(PAYLOAD, " 'object'"), schema_failed()]
    );
}

/// The sets are found from the pack root: a `*.texture_set.json` anywhere below it.
#[test]
fn sets_are_walked_from_the_pack_root() {
    assert_eq!(LOADER.walk.directories, [""]);
}

// The file is `resource_pack/textures/flame_atlas.texture_set.json`,
// copied unchanged: the one vanilla set with a uniform layer. The census of all 3130 files is
// the smoke test (crates/addon/std/tests/smoke_texture_set.rs).
#[test]
fn the_vanilla_file_with_a_uniform_layer_loads() {
    let loaded = load_fixture("vanilla_flame_atlas");
    let document = loaded.set("textures/flame_atlas");
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 21, 30));
    assert_eq!(
        document.color,
        Some(LayerValue::Texture(TextureName("flame_atlas".to_owned())))
    );
    assert_eq!(
        document.uniform(LayerKind::Mers),
        Some(rgba(0, 255, 255, 0))
    );
    assert_eq!(loaded.findings(), []);
}
