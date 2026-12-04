//! The header: the pack's name, UUID, version, identity and scope.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::pack_identity::PackScope;
use bedrock_addon_core::version::SemVersion;
use uuid::Uuid;

use crate::common::{
    HEADER, fixture, format_2, format_3, has, loads, parse, rejected, told, with_engine,
};

#[test]
fn the_version_fixtures_coerce_reals_booleans_null_and_a_string() {
    let version = |file: &str| parse(&with_engine(file)).unwrap().header.version.clone();
    assert_eq!(version("version_float.json"), SemVersion::new(1, 2, 0));
    assert_eq!(version("version_bool_elem.json"), SemVersion::new(1, 0, 1));
    assert_eq!(version("version_null_elem.json"), SemVersion::new(0, 1, 0));
    assert_eq!(version("version_as_string.json"), SemVersion::new(1, 2, 3));
}

#[test]
fn a_version_array_truncates_reals_and_tells_each() {
    let document = loads(
        &format_2("", "").replace("\"version\": [1, 0, 0],", "\"version\": [1.9, 2.5, 0.99],"),
    );
    assert_eq!(document.header.version, SemVersion::new(1, 2, 0));
    // Ours: each truncated element is told, since the manifest is written with the
    // version read.
    for index in 0..3 {
        assert!(
            has(
                document.diagnostics(),
                Severity::Info,
                &format!("header/version/{index}"),
                |c| c.is(&core_codes::INVALID_VALUE)
            ),
            "{index}: {:?}",
            document.diagnostics()
        );
    }
}

/// The game takes every element convertible to an unsigned integer: a `null`
/// is 0 and a bool 0 or 1. Ours tells each at the element; a whole number written as
/// a real (`2.0`) is the number it spells and is not told.
#[test]
fn a_version_array_element_read_as_another_value_is_told_at_the_element() {
    let document = loads(
        &format_2("", "").replace("\"version\": [1, 0, 0],", "\"version\": [true, null, 2.0],"),
    );
    assert_eq!(document.header.version, SemVersion::new(1, 0, 2));
    for index in 0..2 {
        assert!(
            has(
                document.diagnostics(),
                Severity::Info,
                &format!("header/version/{index}"),
                |c| c.is(&core_codes::INVALID_TYPE)
            ),
            "{index}: {:?}",
            document.diagnostics()
        );
    }
    assert!(
        document
            .diagnostics()
            .iter()
            .all(|f| f.location.json_path.to_string() != "header/version/2"),
        "{:?}",
        document.diagnostics()
    );
    // An array of plain integers says nothing.
    let plain = loads(&format_2("", ""));
    assert!(
        plain.diagnostics().iter().all(|f| !f
            .location
            .json_path
            .to_string()
            .starts_with("header/version")),
        "{:?}",
        plain.diagnostics()
    );
}

#[test]
fn version_array_elements_above_0xffff_are_refused() {
    let max =
        loads(&format_2("", "").replace("\"version\": [1, 0, 0],", "\"version\": [65535, 0, 0],"));
    assert_eq!(max.header.version, SemVersion::new(65535, 0, 0));
    let diagnostics = rejected(
        &format_2("", "").replace("\"version\": [1, 0, 0],", "\"version\": [65536, 0, 0],"),
    );
    assert!(has(
        &diagnostics,
        Severity::Error,
        "header/version",
        |c| matches!(c.id(), "core/manifest_wrong_type")
    ));
}

#[test]
fn an_array_version_in_a_format_3_header_is_refused() {
    let array = rejected(&format_3("", "").replace(
        "\"version\": \"1.0.0\",\n    \"min",
        "\"version\": [1, 0, 0],\n    \"min",
    ));
    assert!(has(
        &array,
        Severity::Error,
        "header/version",
        |c| matches!(c.id(), "core/invalid_type")
    ));
}

#[test]
fn an_empty_format_0_name_is_the_uuid() {
    let document = parse(&fixture("malformed/name_empty_fv0.json")).unwrap();
    assert_eq!(document.header.name, "33333333-3333-3333-3333-333333333333");
}

/// Format 1 reads like format 2 for an empty name. The header parser takes the
/// legacy branch only for format 0; an empty name takes the UUID branch with
/// its warning type 11 there, and `manifestvalidation.noname`
/// without a report entry otherwise.
#[test]
fn an_empty_format_1_name_is_the_noname_placeholder_without_a_finding() {
    let text = format_2("", "").replacen("\"Ruby\"", "\"\"", 1).replacen(
        "\"format_version\": 2",
        "\"format_version\": 1",
        1,
    );
    let document = parse(text.as_bytes()).unwrap();
    // kept empty (reports show `manifestvalidation.noname`), not the UUID of format 0
    assert_eq!(document.header.name, "");
    let at_name: Vec<_> = told(&text)
        .into_iter()
        .filter(|(_, _, path)| path == "header/name")
        .collect();
    assert!(at_name.is_empty(), "{at_name:?}");
}

/// the comprehensive reader has no report site for an empty name, so its finding is
/// the crate's own information.
#[test]
fn an_empty_format_3_name_is_an_information() {
    let text = format_3("", "").replacen("\"Ruby\"", "\"\"", 1);
    let at_name: Vec<_> = told(&text)
        .into_iter()
        .filter(|(_, _, path)| path == "header/name")
        .collect();
    assert_eq!(
        at_name,
        [(
            "core/empty_property".to_owned(),
            Severity::Info,
            "header/name".to_owned()
        )]
    );
}

#[test]
fn an_empty_name_is_shown_as_noname() {
    for text in [format_2("", ""), format_3("", "")] {
        let text = text.replacen("\"name\": \"Ruby\"", "\"name\": \"\"", 1);
        let document = loads(&text);
        assert!(
            document
                .diagnostics()
                .iter()
                .any(|d| d.severity == Severity::Info
                    && d.location.json_path.to_string() == "header/name"),
            "{:#?}",
            document.diagnostics()
        );
        assert_eq!(document.origin().pack.name(), "manifestvalidation.noname");
    }
}

#[test]
fn a_malformed_uuid_is_replaced_by_the_same_hash_every_time() {
    let first = parse(&fixture("malformed/uuid_malformed_fv0.json")).unwrap();
    let second = parse(&fixture("malformed/uuid_malformed_fv0.json")).unwrap();
    assert_eq!(first.header.uuid, second.header.uuid);
    assert_eq!(first.header.uuid.get_version_num(), 3);
}

#[test]
fn uuids_compare_without_ascii_case() {
    let upper = loads(&format_2("", "").replace(HEADER, "AAAAAAAA-1111-1111-1111-111111111111"));
    let lower = loads(&format_2("", "").replace(HEADER, "aaaaaaaa-1111-1111-1111-111111111111"));
    assert_eq!(upper.header.uuid, lower.header.uuid);
}

#[test]
fn a_uuid_with_a_non_ascii_look_alike_is_malformed() {
    let fullwidth = format_2("", "").replace(HEADER, "ＡAAAAAAA-1111-1111-1111-111111111111");
    let diagnostics = rejected(&fullwidth);
    assert!(has(
        &diagnostics,
        Severity::Error,
        "header/uuid",
        |c| matches!(c.id(), "core/malformed_property_uuid")
    ));
}

#[test]
fn the_identity_is_the_uuid_and_the_version() {
    let behavior = loads(&format_2("", ""));
    let resource =
        loads(&format_2("", "").replace("\"type\": \"data\"", "\"type\": \"resources\""));
    assert_ne!(behavior.identity().pack_type, resource.identity().pack_type);
    assert_eq!(behavior.identity(), resource.identity());
    let newer =
        loads(&format_2("", "").replace("\"version\": [1, 0, 0],", "\"version\": [1, 0, 1],"));
    assert_ne!(behavior.identity(), newer.identity());
    assert_eq!(behavior.identity().uuid, Uuid::parse_str(HEADER).unwrap());
}

#[test]
fn a_pack_scope_spelled_in_another_case_is_unknown() {
    for text in [
        format_2(",\n    \"pack_scope\": \"System\"", ""),
        format_3(",\n    \"pack_scope\": \"System\"", ""),
    ] {
        let document = loads(&text);
        assert_eq!(document.header.pack_scope, None);
        assert!(
            document
                .diagnostics()
                .iter()
                .any(|d| d.severity == Severity::Info
                    && d.location.json_path.to_string() == "header/pack_scope"),
            "{:#?}",
            document.diagnostics()
        );
    }
}

#[test]
fn an_unknown_pack_scope_is_an_information() {
    for text in [
        format_2(",\n    \"pack_scope\": \"level\"", ""),
        format_3(",\n    \"pack_scope\": \"level\"", ""),
    ] {
        let document = loads(&text);
        assert!(
            document
                .diagnostics()
                .iter()
                .any(|d| d.severity == Severity::Info
                    && d.location.json_path.to_string() == "header/pack_scope"),
            "{:#?}",
            document.diagnostics()
        );
        assert_eq!(document.header.pack_scope, None);
    }
}

#[test]
fn the_system_pack_scope_reads_as_its_flag() {
    for text in [
        format_2(",\n    \"pack_scope\": \"system\"", ""),
        format_3(",\n    \"pack_scope\": \"system\"", ""),
    ] {
        let document = loads(&text);
        assert!(
            document.diagnostics().is_empty(),
            "{:#?}",
            document.diagnostics()
        );
        assert_eq!(document.header.pack_scope, Some(PackScope::System));
        assert_eq!(PackScope::System.bits(), 8);
    }
}
