//! The version window: one struct from 1.21.110 to the engine's version, what is below and
//! above it, a missing or malformed `format_version`, and the forms a version may take.

use bedrock_addon_core::diagnostic::{Kind, Severity};
use bedrock_addon_core::version::{ENGINE_VERSION, FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{Family, Selection, VersionChain, select_versions};
use bedrock_addon_family_voxel_shape::VoxelShapeFamily;

use crate::common::*;

const V1_21_110: FormatVersion = FormatVersion::new(1, 21, 110);

/// The selection over the family's own chain, floor and range model.
#[test]
fn the_one_struct_covers_1_21_110_to_the_engine() {
    let versions =
        <<VoxelShapeFamily as Family>::History as VersionChain<VoxelShapeFamily>>::VERSIONS;
    let select = |version, prerelease| {
        select_versions(
            versions,
            VoxelShapeFamily::FLOOR,
            VoxelShapeFamily::RANGE_MODEL,
            None,
            &FormatVersionInput {
                version: Some(version),
                beta_literal: false,
                prerelease,
            },
        )
    };
    assert_eq!(select(V1_21_110, false), Selection::Struct(0));
    assert_eq!(select(ENGINE_VERSION, false), Selection::Struct(0));
    assert_eq!(
        select(FormatVersion::new(1, 21, 109), false),
        Selection::BelowFloor
    );
    assert_eq!(select(V1_21_110, true), Selection::BelowFloor);
    let above = FormatVersion::new(
        ENGINE_VERSION.major,
        ENGINE_VERSION.minor,
        ENGINE_VERSION.patch + 1,
    );
    assert_eq!(select(above, false), Selection::Unsupported);
}

const NO_PARSER_1_21_100: &str = "unsupported version: no parser available for version 1.21.100";

#[test]
fn a_version_below_1_21_110_has_no_parser() {
    let text = slab().replace("1.21.110", "1.21.100");
    assert_eq!(
        errors(&rejects(&text)),
        [
            error(
                "core/no_parser_for_version",
                NO_PARSER_1_21_100,
                "format_version"
            ),
            failed()
        ]
    );
}

#[test]
fn a_pre_release_of_the_floor_is_below_it_and_named_as_written() {
    let text = slab().replace("1.21.110", "1.21.110-beta.2");
    let d = rejects(&text);
    let found = with_code(&d, "core/no_parser_for_version");
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(
        found[0].code.to_string(),
        "unsupported version: no parser available for version 1.21.110-beta.2"
    );
}

#[test]
fn an_array_version_below_the_floor_is_named_in_dotted_form() {
    let text = slab().replace(r#""1.21.110""#, "[1, 21, 100]");
    let d = rejects(&text);
    let found = with_code(&d, "core/no_parser_for_version");
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(found[0].code.to_string(), NO_PARSER_1_21_100);
}

#[test]
fn below_the_floor_the_member_count_is_not_checked() {
    // Vanilla counts the root members only for a document at or above the loader's minimum.
    let text = slab()
        .replace("1.21.110", "1.21.100")
        .replacen('{', r#"{"extra": 1, "#, 1);
    let d = rejects(&text);
    assert!(d.iter().all(|f| f.code.kind() != Kind::Syntax), "{d:#?}");
    let found = with_code(&d, "core/no_parser_for_version");
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(found[0].code.to_string(), NO_PARSER_1_21_100);
}

#[test]
fn a_version_above_the_engine_has_no_parser() {
    let above = FormatVersion::new(
        ENGINE_VERSION.major,
        ENGINE_VERSION.minor,
        ENGINE_VERSION.patch + 10,
    );
    let text = slab().replace("1.21.110", &above.to_string());
    assert_eq!(
        errors(&rejects(&text)),
        [
            error(
                "core/no_parser_for_version",
                &format!("unsupported version: no parser available for version {above}"),
                "format_version"
            ),
            failed()
        ]
    );
}

#[test]
fn the_engine_version_is_the_last_one_read() {
    let text = slab().replace("1.21.110", &ENGINE_VERSION.to_string());
    let slab = loads(&text);
    assert_eq!(slab.source_format_version, ENGINE_VERSION);
    assert_eq!(slab.version().parsed_as, V1_21_110);
    assert!(!slab.version().upgraded);
}

#[test]
fn a_pre_release_above_the_floor_loads_with_an_info_and_no_closing_line() {
    // A parse finding below error level must not end the file with
    // "Failed to load".
    let text = slab().replace("1.21.110", "1.21.120-beta.3");
    let shape = load(&text, &user_pack()).unwrap();
    let found: Vec<_> = shape
        .diagnostics()
        .iter()
        .map(|f| (f.code.id(), f.severity))
        .collect();
    assert_eq!(found, [("core/prerelease_format_version", Severity::Info)]);
}

/// The one finding of a document without a version, whatever else it holds.
#[track_caller]
fn no_valid_version(text: &str) {
    let d = rejects(text);
    let found = with_code(&d, "core/no_valid_version");
    assert_eq!(found.len(), 1, "{text}: {d:#?}");
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!(
        found[0].code.to_string(),
        "no valid version passed by the caller or found in the input"
    );
    let others: Vec<_> = d
        .iter()
        .filter(|f| {
            !matches!(
                f.code.id(),
                "core/no_valid_version" | "voxel_shape/failed_to_load"
            )
        })
        .collect();
    assert!(others.is_empty(), "{text}: {others:#?}");
}

#[test]
fn a_missing_format_version_is_an_error() {
    assert_eq!(
        errors(&rejects(
            &slab().replace(r#""format_version": "1.21.110", "#, "")
        )),
        [
            error(
                "core/no_valid_version",
                "no valid version passed by the caller or found in the input",
                ""
            ),
            failed()
        ]
    );
}

#[test]
fn a_missing_format_version_is_reported_before_anything_else_is_read() {
    // Without a version vanilla keeps the text as it is: no member count, no payload lookup.
    no_valid_version("{}");
    no_valid_version(r#"{"minecraft:voxel_shape": 5, "more": 1, "members": 2}"#);
}

#[test]
fn a_format_version_that_is_no_version_is_malformed() {
    // A number is a version on the document input (`1.21` is 1.21.0: `envelope.rs`).
    let unreadable = [
        r#""abc""#,
        "true",
        "null",
        r#"{"major": 1}"#,
        "[1, 21]",
        "[1, 21, 110, 0]",
        "[1, -21, 110]",
        r#"["1", 21, 110]"#,
    ];
    for version in unreadable {
        let text = slab().replace(r#""1.21.110""#, version);
        assert_eq!(
            errors(&rejects(&text)),
            [
                error(
                    "core/malformed_format_version",
                    "Malformed format version",
                    "format_version"
                ),
                failed()
            ],
            "{version}"
        );
    }
}

#[test]
fn an_array_of_three_integers_is_a_version() {
    let text = slab().replace(r#""1.21.110""#, "[1, 21, 110]");
    let slab = loads(&text);
    assert_eq!(slab.version().written, Some(V1_21_110));
    assert_eq!(slab.source_format_version, V1_21_110);
}

/// The game's voxel shape loader builds a `MinecraftDocumentInput`:
/// `initAsJson` reads a number as its text, so `1.22` is 1.22.0 and loads,
/// and `1.21` is 1.21.0, below the slice, with the version named as written.
#[test]
fn a_number_format_version_is_read_as_its_text() {
    let text = slab().replace(r#""1.21.110""#, "1.22");
    let loaded = loads(&text);
    assert_eq!(
        loaded.version().written,
        Some(bedrock_addon_core::version::FormatVersion::new(1, 22, 0))
    );
    let text = slab().replace(r#""1.21.110""#, "1.21");
    assert_eq!(
        errors(&rejects(&text)),
        [
            error(
                "core/no_parser_for_version",
                "unsupported version: no parser available for version 1.21.0",
                "format_version"
            ),
            failed()
        ]
    );
}

#[test]
fn a_beta_document_has_no_parser() {
    // The family has no beta struct: with the Beta APIs toggle the literal selects nothing.
    let text = slab().replace("1.21.110", "beta");
    let mut cx = user_pack();
    cx.beta_apis = true;
    assert_eq!(
        errors(&rejects_in(&text, &cx)),
        [
            error(
                "core/no_parser_for_version",
                "unsupported version: no parser available for version beta",
                "format_version"
            ),
            failed()
        ]
    );
    assert_eq!(
        kinds(&rejects(&text)),
        [
            // Without the toggle too: the slice is selected first.
            kind("core/no_parser_for_version", "format_version"),
            kind("voxel_shape/failed_to_load", "")
        ]
    );
}
