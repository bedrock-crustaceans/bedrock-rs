//! The document around the payload: its members, the text it is read from, and where its
//! findings are placed.

use bedrock_addon_core::diagnostic::{Diagnostic, Kind, Severity};
use bedrock_addon_core::document::Content;
use bedrock_addon_core::pack_identity::PackSide;
use bedrock_addon_core::versioning::Family;
use bedrock_addon_family_biome_client::history::BiomeClientFamily;
use bedrock_addon_family_biome_client::{Beta, BiomeClient};
use bedrock_addon_test_support::{assert_located, read_alone};

use crate::common::{
    PATH, base_game, biome, component, context, count, document, errors, has_at, json, load,
    load_beta, loads, one_error, path, rejected, texts,
};

/// Whether `text` loaded alone, and its findings.
fn read(text: &str) -> (bool, Vec<Diagnostic>) {
    read_alone::<BiomeClient>(PATH, text)
}

/// The family reads `minecraft:client_biome` documents from a resource pack's `biomes/`.
#[test]
fn the_family_reads_minecraft_client_biome_documents_from_biomes() {
    assert_eq!(<BiomeClientFamily as Family>::NAME, "client_biome");
    assert_eq!(
        <BiomeClientFamily as Family>::PAYLOAD_KEY,
        "minecraft:client_biome"
    );
    assert_eq!(
        bedrock_addon_family_biome_client::LOADER.walk.directories,
        ["biomes"]
    );
    assert_eq!(<BiomeClient as Content>::NAME, "client biome");
    assert_eq!(<BiomeClient as Content>::SIDES, &[PackSide::Resource]);
    assert_eq!(<Beta as Content>::SIDES, &[PackSide::Resource]);
}

/// Unknown members are errors and the document is refused, as vanilla's strict loaders do.
#[test]
fn an_unknown_member_refuses_the_document() {
    let text = r##"{"format_version": "1.21.130", "minecraft:client_biome": {
        "description": {"identifier": "myns:glade", "note": 1},
        "components": {"minecraft:sky_color": {"sky_color": "#102030", "extra": true}},
        "tag": "x"}}"##;
    let found = rejected(text, &context());
    for at in [
        "/minecraft:client_biome/description/note",
        "/minecraft:client_biome/components/minecraft:sky_color/extra",
        "/minecraft:client_biome/tag",
    ] {
        assert!(
            has_at(
                &found,
                |c| matches!(c.id(), "core/unrecognized_field"),
                Severity::Error,
                at
            ),
            "{at}: {:?}",
            texts(&found)
        );
    }
}

/// A third root member of a document below 1.21.130 is an unknown member of its struct.
#[test]
fn a_third_root_member_of_a_legacy_document_is_an_unknown_member() {
    let legacy = rejected(
        r#"{"format_version": "1.21.40", "minecraft:client_biome": {"description": {"identifier": "a:b"}, "components": {}}, "note": 1}"#,
        &context(),
    );
    assert!(has_at(
        &legacy,
        |c| matches!(c.id(), "core/unrecognized_field"),
        Severity::Error,
        "/note",
    ));
}

/// From 1.21.130 the document is read as a Minecraft document, which has exactly two root
/// members: a third is the document's one error, at its root.
#[test]
fn a_third_root_member_from_1_21_130_breaks_the_document() {
    let found = rejected(
        r#"{"format_version": "1.21.130", "minecraft:client_biome": {"description": {"identifier": "a:b"}, "components": {}}, "note": 1}"#,
        &context(),
    );
    assert_eq!(errors(&found).len(), 1, "{:?}", texts(&found));
    one_error(
        &found,
        |c| matches!(c.id(), "core/document_member_count"),
        "",
    );
    assert!(
        errors(&found)[0]
            .code
            .to_string()
            .starts_with("A Minecraft Document must have exactly two members"),
        "{:?}",
        texts(&found)
    );
}

/// `description` and `components` are required, and `identifier` in the description.
#[test]
fn the_description_its_identifier_and_the_components_are_required() {
    for payload in [
        r#"{"components": {}}"#,
        r#"{"description": {"identifier": "a:b"}}"#,
        r#"{"description": {}, "components": {}}"#,
    ] {
        let found = rejected(&document("1.21.130", payload), &context());
        assert_eq!(
            count(&found, |c| matches!(c.id(), "core/missing_required_field")),
            1,
            "{payload}: {:?}",
            texts(&found)
        );
    }
}

/// Below 1.21.130 both root members are required of the one struct.
#[test]
fn a_legacy_document_without_its_payload_is_refused() {
    let found = rejected(r#"{"format_version": "1.21.40"}"#, &context());
    assert_eq!(
        count(&found, |c| matches!(c.id(), "core/missing_required_field")),
        1
    );
}

/// An empty file and a `null` document are not loaded.
#[test]
fn an_empty_or_null_document_is_refused() {
    for text in ["", "  // nothing\n", "null"] {
        let found = rejected(text, &context());
        assert_eq!(
            count(&found, |c| matches!(c.id(), "core/empty_document")),
            1,
            "{text:?}: {:?}",
            texts(&found)
        );
    }
}

#[test]
fn a_text_that_is_no_utf_8_is_refused() {
    let bytes = [0xff, 0xfe, 0x00];
    let refused = BiomeClient::parse(&path(), &bytes, &context()).expect_err("refused");
    one_error(
        &refused.diagnostics,
        |c| matches!(c.id(), "core/syntax"),
        "",
    );
}

#[test]
fn a_byte_order_mark_is_skipped() {
    let mut marked = vec![0xef, 0xbb, 0xbf];
    marked.extend(biome("1.21.130", "myns:glade", "").into_bytes());
    assert!(BiomeClient::parse(&path(), &marked, &context()).is_ok());
}

/// A text that is no JSON and has no `"format_version"` the raw scan could find gets the syntax
/// finding, with the document reader's text. The game differs: its version scan and its
/// fallback parse both find nothing, so it says "no valid version passed by the caller or found
/// in the input" and never names the syntax error; we keep the finding that says what is wrong.
#[test]
fn a_text_that_is_no_json_is_refused_with_its_syntax_finding() {
    for text in ["{ not json", r#"{"minecraft:client_biome" {}}"#, "[1, 2"] {
        let found = rejected(text, &context());
        let errors = errors(&found);
        assert_eq!(errors.len(), 1, "{text}: {:?}", texts(&found));
        assert!(
            matches!(errors[0].code.id(), "core/document_json"),
            "{text}"
        );
        assert_eq!(errors[0].severity, Severity::Error);
        assert_eq!(errors[0].location.json_path.to_string(), "");
        assert!(
            errors[0]
                .code
                .to_string()
                .starts_with("Failed to parse the Minecraft Document JSON: "),
            "{text}: {}",
            errors[0].code
        );
        assert_eq!(count(&found, |c| c.kind() == Kind::FormatVersion), 0);
    }
}

/// A document of `version` with a syntax error (no comma after the version).
fn broken(version: &str) -> String {
    format!(
        r#"{{"format_version": "{version}" "minecraft:client_biome": {{"description": {{"identifier": "a:b"}}, "components": {{}}}}}}"#
    )
}

/// Below 1.21.130 a syntax error is told in the legacy parser's words.
#[test]
fn a_syntax_error_below_1_21_130_has_the_legacy_parser_s_text() {
    let found = rejected(&broken("1.21.40"), &context());
    let error = errors(&found)[0];
    assert!(matches!(error.code.id(), "biome_client/legacy_syntax"));
    assert!(
        error
            .code
            .to_string()
            .starts_with("failed to parse file into a json document: "),
        "{}",
        error.code
    );
    assert!(error.code.to_string().len() > "failed to parse file into a json document: ".len());
    let last = rejected(&broken("1.21.129"), &context());
    assert!(matches!(
        errors(&last)[0].code.id(),
        "biome_client/legacy_syntax"
    ));
    assert!(
        errors(&last)[0]
            .code
            .to_string()
            .starts_with("failed to parse file into a json")
    );
}

/// From 1.21.130 a syntax error is told in the Minecraft document reader's words.
#[test]
fn a_syntax_error_from_1_21_130_has_the_document_reader_s_text() {
    let modern = rejected(&broken("1.21.130"), &context());
    assert!(matches!(errors(&modern)[0].code.id(), "core/document_json"));
    assert!(
        errors(&modern)[0]
            .code
            .to_string()
            .starts_with("Failed to parse the Minecraft Document JSON: "),
        "{}",
        errors(&modern)[0].code
    );
}

#[test]
fn a_legacy_document_may_have_comments() {
    let text = r#"// a line comment
    {"format_version": "1.21.40", /* a block comment */
     "minecraft:client_biome": {"description": {"identifier": "plains"}, "components": {}}}"#;
    let loaded = loads(text, &context());
    assert_eq!(loaded.description.identifier.as_str(), "minecraft:plains");
}

#[test]
fn a_legacy_root_that_is_no_object_is_refused() {
    let text = format!("[{}]", biome("1.21.40", "plains", ""));
    let found = rejected(&text, &context());
    assert!(
        crate::common::has(
            &found,
            |c| matches!(c.id(), "biome_client/legacy_root"),
            Severity::Error,
            &format!(
                "failed to parse client biome file {PATH} into a json document, root value needs to be a json object"
            ),
        ),
        "{:?}",
        texts(&found)
    );
}

/// Every client-biome slice reads the game's document input with a JSON reader that has no
/// null test for a member (the strict reader; the legacy loaders' reader is the same code), so
/// a member written `null`, an optional one included, fails its type and refuses the document,
/// in the legacy slice, the 1.21.130 slice and the beta slice.
#[test]
fn a_null_member_is_a_type_error_in_every_slice() {
    let at = "/minecraft:client_biome/components";
    for version in ["1.21.40", "1.21.90", "1.21.130"] {
        let found = match load(
            &biome(
                version,
                "myns:glade",
                r##""minecraft:water_appearance": {"surface_color": "#14A2C5", "surface_opacity": null}"##,
            ),
            &context(),
        ) {
            Ok(document) => panic!(
                "{version} opacity: loaded, {:?}",
                texts(document.diagnostics())
            ),
            Err(refused) => refused.diagnostics,
        };
        assert!(
            has_at(
                &found,
                |c| matches!(c.id(), "core/invalid_type"),
                Severity::Error,
                &format!("{at}/minecraft:water_appearance/surface_opacity")
            ),
            "{version}: {:?}",
            texts(&found)
        );
        let found = match load(
            &biome(version, "myns:glade", r#""minecraft:sky_color": null"#),
            &context(),
        ) {
            Ok(document) => panic!("{version} sky: loaded, {:?}", texts(document.diagnostics())),
            Err(refused) => refused.diagnostics,
        };
        assert!(
            has_at(
                &found,
                |c| matches!(c.id(), "core/invalid_type"),
                Severity::Error,
                &format!("{at}/minecraft:sky_color")
            ),
            "{version}: {:?}",
            texts(&found)
        );
    }
    let beta = load_beta(
        &biome(
            "beta",
            "myns:glade",
            r##""minecraft:water_appearance": {"surface_color": "#14A2C5", "surface_opacity": null}"##,
        ),
        &base_game(),
    )
    .expect_err("refused");
    assert!(
        has_at(
            &beta.diagnostics,
            |c| matches!(c.id(), "core/invalid_type"),
            Severity::Error,
            &format!("{at}/minecraft:water_appearance/surface_opacity")
        ),
        "{:?}",
        texts(&beta.diagnostics)
    );
}

/// Of a member written twice the last stands, whole, as everywhere.
#[test]
fn the_last_of_a_doubled_member_stands() {
    let loaded = loads(
        &biome(
            "1.21.130",
            "myns:glade",
            r##""minecraft:sky_color": {"sky_color": "#111111"}, "minecraft:sky_color": {"sky_color": "#222222"}"##,
        ),
        &context(),
    );
    assert_eq!(
        component(&loaded, "minecraft:sky_color"),
        Some(json(r##"{"sky_color": "#222222"}"##))
    );
}

/// The finding of an unknown member carries the file's pack and path, loaded or refused as the
/// family grades an unknown member.
#[test]
fn an_unknown_member_finding_carries_the_file_and_pack() {
    let (_, findings) = read(
        r#"{"format_version": "1.21.130", "minecraft:client_biome": {"description": {"identifier": "demo:a"}, "components": {}}, "extra": 1}"#,
    );
    assert_located(&findings, PATH);
}

/// The findings of a text that is no JSON carry the file's pack and path.
#[test]
fn a_refusal_finding_carries_the_file_and_pack() {
    let (loaded, findings) = read("{");
    assert!(!loaded);
    assert_located(&findings, PATH);
}
