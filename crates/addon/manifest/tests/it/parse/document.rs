//! Members of the document as a whole: unknown members, `null` members, and the members of
//! `metadata`.

use bedrock_addon_core::diagnostic::Severity;

use crate::common::{format_0, format_2, format_3, has, loads, parse_str, rejected};

#[test]
fn an_unknown_header_member_of_a_format_3_manifest_is_refused() {
    let unknown = rejected(&format_3(",\n    \"author\": \"me\"", ""));
    assert!(has(
        &unknown,
        Severity::Error,
        "header/author",
        |c| matches!(c.id(), "core/unrecognized_field")
    ));
}

// A manifest member whose key holds `/` or `~` is one step of the
// finding's path, as in every other family.
#[test]
fn an_unknown_manifest_member_whose_key_holds_a_slash_is_one_step_of_the_path() {
    for (key, written) in [("a/b", "header/a~1b"), ("a~b", "header/a~0b")] {
        let unknown = rejected(&format_3(&format!(",\n    \"{key}\": \"me\""), ""));
        assert!(
            has(&unknown, Severity::Error, written, |c| matches!(
                c.id(),
                "core/unrecognized_field"
            )),
            "{key:?}: {unknown:#?}"
        );
    }
}

/// The format-3 manifest is read by the game's strict schema reader (through a
/// `MinecraftDocumentInput`), where an optional member written as `null` is present and
/// fails its type (`0x8`), an error under 0xfffc: the manifest is refused.
#[test]
fn a_null_member_of_a_format_3_manifest_is_a_type_error() {
    let mut not_refused = Vec::new();
    for (header_extra, root_extra, path) in [
        (",\n    \"description\": null", "", "header/description"),
        (",\n    \"pack_scope\": null", "", "header/pack_scope"),
        (
            ",\n    \"base_game_version\": null",
            "",
            "header/base_game_version",
        ),
        (
            ",\n    \"platform_locked\": null",
            "",
            "header/platform_locked",
        ),
        (
            ",\n    \"lock_template_options\": null",
            "",
            "header/lock_template_options",
        ),
        ("", ",\n  \"metadata\": null", "metadata"),
        (
            "",
            ",\n  \"metadata\": { \"authors\": null }",
            "metadata/authors",
        ),
        ("", ",\n  \"metadata\": { \"url\": null }", "metadata/url"),
        (
            "",
            ",\n  \"metadata\": { \"license\": null }",
            "metadata/license",
        ),
        (
            "",
            ",\n  \"metadata\": { \"generated_with\": null }",
            "metadata/generated_with",
        ),
        ("", ",\n  \"dependencies\": null", "dependencies"),
        ("", ",\n  \"capabilities\": null", "capabilities"),
        ("", ",\n  \"settings\": null", "settings"),
        ("", ",\n  \"subpacks\": null", "subpacks"),
        (
            "",
            ",\n  \"has_education_metadata\": null",
            "has_education_metadata",
        ),
    ] {
        let refused = match parse_str(&format_3(header_extra, root_extra)) {
            Ok(_) => false,
            Err(rejected) => has(&rejected.diagnostics, Severity::Error, path, |c| {
                matches!(c.id(), "core/invalid_type")
            }),
        };
        if !refused {
            not_refused.push(path);
        }
    }
    assert!(
        not_refused.is_empty(),
        "not refused as a type error: {not_refused:?}"
    );
}

/// The legacy reader keeps jsoncpp's reading: a `null` metadata member is absent.
#[test]
fn a_null_metadata_member_of_a_legacy_manifest_stays_absent() {
    let document = loads(&format_2("", ",\n  \"metadata\": null"));
    assert!(
        document
            .diagnostics()
            .iter()
            .all(|d| d.severity < Severity::Warning),
        "{:#?}",
        document.diagnostics()
    );
    assert_eq!(document.metadata, None);
    let document = loads(&format_2(
        "",
        ",\n  \"metadata\": { \"authors\": null, \"url\": null, \"generated_with\": null }",
    ));
    assert!(
        document
            .diagnostics()
            .iter()
            .all(|d| d.severity < Severity::Warning),
        "{:#?}",
        document.diagnostics()
    );
    let metadata = document.metadata.as_ref().expect("the metadata object");
    assert_eq!(
        (&metadata.authors, &metadata.url, &metadata.generated_with),
        (&None, &None, &None)
    );
}

/// A legacy manifest keeps the unknown members of its root, its header and its modules; its
/// `metadata` has no place for one, and the game reads none of them. The load says so at the
/// member (ours: the game is silent).
#[test]
fn an_unknown_member_of_a_legacy_metadata_is_told_as_not_kept() {
    let text = format_2(
        "",
        r#", "metadata": {"authors": ["a"], "x_meta": 1, "license": "MIT"}"#,
    );
    let document = loads(&text);
    let told: Vec<String> = document
        .diagnostics()
        .iter()
        .map(|f| {
            format!(
                "{} {:?} at {}",
                f.code.id(),
                f.severity,
                f.location.json_path
            )
        })
        .collect();
    assert_eq!(told, ["core/member_not_kept Info at metadata/x_meta"]);
    // Without the member nothing is told.
    let known = loads(&format_2("", r#", "metadata": {"authors": ["a"]}"#));
    assert!(known.diagnostics().is_empty(), "{:?}", known.diagnostics());
}

/// Format 0 reads its metadata inside the header: an unknown member of it is told there.
#[test]
fn an_unknown_member_of_a_format_0_metadata_is_told_in_the_header() {
    let v0 = loads(&format_0(r#", "metadata": {"x_meta": 1}"#));
    assert!(
        v0.diagnostics()
            .iter()
            .any(|f| f.code.id() == "core/member_not_kept"
                && f.location.json_path.to_string() == "header/metadata/x_meta"),
        "{:?}",
        v0.diagnostics()
    );
}
