//! The text of a manifest: comments, trailing commas, syntax errors, the byte-order mark and an
//! empty file.

use bedrock_addon_core::diagnostic::{Kind, Severity};
use bedrock_addon_manifest::{Capability, ManifestFormat};

use crate::common::{
    findings, fixture, format_2, format_3, has, loads, parse, rejected, with_engine,
};

#[test]
fn comments_are_accepted() {
    let text = format_2("", "").replacen(
        "\"header\": {",
        "// a line comment\n  \"header\": { /* a block comment */",
        1,
    );
    assert!(loads(&text).diagnostics().is_empty());
}

#[test]
fn trailing_commas_are_accepted_in_a_legacy_manifest() {
    // The game's jsoncpp refuses them in a legacy manifest; we accept them silently. In
    // format 3 the game accepts them too (below).
    let text = format_2(
        ",\n    \"description\": \"d\",",
        ",\n  \"capabilities\": [\"pbr\",],",
    );
    let document = loads(&text);
    assert_eq!(document.header.description.as_deref(), Some("d"));
    assert_eq!(document.capabilities, [Capability::Pbr]);
}

/// The engine's own format-3 manifest (`ScriptPackSettingsTests`) has a
/// trailing comma in each of its two `dependencies` objects and its test loads the packs, so
/// accepting them in format 3 is vanilla's behaviour.
#[test]
fn trailing_commas_in_a_format_3_manifest_are_accepted_as_vanilla_accepts_them() {
    let text = format_3(
        ",\n    \"description\": \"d\",",
        ",\n  \"dependencies\": [{ \"module_name\": \"@minecraft/server\", \"version\": \"1.0.0\", }],",
    );
    let document = loads(&text);
    assert_eq!(document.format, ManifestFormat::V3);
    assert_eq!(document.header.description.as_deref(), Some("d"));
    assert_eq!(document.dependencies.len(), 1);
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
}

/// The game rejects a trailing comma in a legacy manifest; the crate accepts it, and the
/// fixture then fails only for the member it lacks.
#[test]
fn a_trailing_comma_is_no_syntax_error_in_a_legacy_manifest() {
    let result = parse(&fixture("malformed/malformed_trailing_comma.json"));
    assert!(
        !findings(&result)
            .iter()
            .any(|d| d.code.kind() == Kind::Syntax)
    );
    assert!(parse(&with_engine("malformed_trailing_comma.json")).is_ok());
}

#[test]
fn a_syntax_error_keeps_its_file_offset() {
    // the stray `@` sits at byte 11 of the text, 14 of the file after the byte-order mark
    let text = "{\"header\": @}";
    for (bytes, offset) in [
        (text.as_bytes().to_vec(), 11),
        ([b"\xEF\xBB\xBF".as_slice(), text.as_bytes()].concat(), 14),
    ] {
        let result = parse(&bytes);
        let finding = findings(&result)
            .iter()
            .find(|d| matches!(d.code.id(), "core/syntax"))
            .expect("a syntax error");
        let span = finding.location.span.expect("the syntax error's span");
        assert_eq!(span.offset, offset, "{finding:?}");
    }
}

#[test]
fn an_empty_file_is_rejected() {
    assert!(has(&rejected("  \n"), Severity::Error, "", |c| matches!(
        c.id(),
        "core/empty_document"
    )));
}

/// The byte-order mark is skipped: what is refused is the empty object after it, not the text.
#[test]
fn an_empty_object_after_a_byte_order_mark_is_refused_for_its_members() {
    let diagnostics = rejected("\u{feff}{}");
    assert!(
        diagnostics.iter().all(|d| d.code.kind() != Kind::Syntax),
        "{diagnostics:#?}"
    );
    assert!(
        has(&diagnostics, Severity::Error, "header", |c| matches!(
            c.id(),
            "core/missing_property"
        )),
        "{diagnostics:#?}"
    );
}
