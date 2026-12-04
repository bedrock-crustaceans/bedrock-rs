//! Reading a whole shape: the documents that load, the envelope, every member required and of
//! its type, unknown members, and the "Failed to load voxel shape file" line that closes a file
//! the schema loader rejects.

use bedrock_addon_core::document::Content;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_voxel_shape::{ShapeBox, VoxelShape};

use crate::common::*;

const V1_21_110: FormatVersion = FormatVersion::new(1, 21, 110);

#[test]
fn the_vanilla_anvil_loads_from_a_base_game_pack() {
    // The vanilla 1.26.50 `behavior_pack/shapes/anvil.json`, unchanged.
    let text = fixture("vanilla/anvil.json");
    let anvil = loads_in(&text, &base_game());
    assert_eq!(anvil.description.identifier.as_str(), "minecraft:anvil");
    assert_eq!(anvil.shape.boxes.len(), 7);
    assert_eq!(
        anvil.shape.boxes[0],
        ShapeBox::new([2.0, 0.0, 2.0], [14.0, 4.0, 14.0])
    );
    assert_eq!(
        anvil.shape.boxes[6],
        ShapeBox::new([10.0, 10.0, 4.0], [13.0, 16.0, 12.0])
    );
    assert_eq!(anvil.source_format_version, V1_21_110);
}

#[test]
fn the_docs_slab_loads_from_a_user_pack() {
    let slab = loads(&slab());
    assert_eq!(slab.description.identifier.as_str(), "mypack:slab_bottom");
    assert_eq!(
        slab.shape.boxes,
        [ShapeBox::new([0.0, 0.0, 0.0], [16.0, 8.0, 16.0])]
    );
    assert_eq!(slab.source_format_version, V1_21_110);
    let version = slab.version();
    assert_eq!(version.written, Some(V1_21_110));
    assert_eq!(version.parsed_as, V1_21_110);
    assert!(!version.upgraded && !version.beta);
    assert_eq!(slab.origin().path.as_str(), "shapes/test.json");
}

#[test]
fn a_third_root_member_is_an_envelope_error() {
    let text = slab().replacen('{', r#"{"extra": 1, "#, 1);
    assert_eq!(
        errors(&rejects(&text)),
        [
            error(
                "core/document_member_count",
                "A Minecraft Document must have exactly two members: \"format_version\" and a payload member",
                ""
            ),
            failed()
        ]
    );
}

#[test]
fn a_payload_under_another_name_is_missing() {
    // Vanilla hands the second member to the schema whatever its name (the name check is a
    // development-build assert); ours wants the payload under its key.
    let text = slab().replace("minecraft:voxel_shape", "minecraft:voxel_shapes");
    assert_eq!(
        kinds(&rejects(&text)),
        [
            kind("core/payload_under_other_key", ""),
            kind("voxel_shape/failed_to_load", "")
        ]
    );
}

const PAYLOAD: &str = "minecraft:voxel_shape";

#[test]
fn the_failed_to_load_line_names_the_file_s_path_in_the_pack() {
    let rejected = VoxelShape::parse(
        &PackPath::from_static("shapes/sub/too_many_boxes.json"),
        slab().replace("1.21.110", "1.21.100").as_bytes(),
        &user_pack(),
    )
    .unwrap_err();
    let closing = with_code(&rejected.diagnostics, "voxel_shape/failed_to_load");
    assert_eq!(closing.len(), 1);
    assert_eq!(
        closing[0].code.to_string(),
        "Failed to load voxel shape file shapes/sub/too_many_boxes.json"
    );
    assert_eq!(
        closing[0].location.path.as_ref().map(PackPath::as_str),
        Some("shapes/sub/too_many_boxes.json")
    );
}

#[test]
fn every_member_is_required() {
    let slab = slab();
    let cases = [
        (
            r#""description": {"identifier": "mypack:slab_bottom"}, "#,
            "",
            "description",
        ),
        (
            r#""identifier": "mypack:slab_bottom""#,
            "",
            "description/identifier",
        ),
        (
            r#", "shape": {"boxes": [{"min": [0, 0, 0], "max": [16, 8, 16]}]}"#,
            "",
            "shape",
        ),
        (
            r#""boxes": [{"min": [0, 0, 0], "max": [16, 8, 16]}]"#,
            "",
            "shape/boxes",
        ),
        (r#""min": [0, 0, 0], "#, "", "shape/boxes/0/min"),
        (r#", "max": [16, 8, 16]"#, "", "shape/boxes/0/max"),
    ];
    for (member, without, path) in cases {
        assert!(slab.contains(member), "{member}");
        let text = slab.replace(member, without);
        assert_eq!(
            kinds(&rejects(&text)),
            [
                kind("core/missing_required_field", &format!("{PAYLOAD}/{path}")),
                kind("voxel_shape/failed_to_load", ""),
            ],
            "{text}"
        );
    }
}

#[test]
fn a_member_of_the_wrong_type_fails_the_file() {
    let slab = slab();
    let cases = [
        (
            r#"{"identifier": "mypack:slab_bottom"}"#,
            "[]",
            "description",
        ),
        (r#""mypack:slab_bottom""#, "5", "description/identifier"),
        (r#""mypack:slab_bottom""#, "null", "description/identifier"),
        (
            r#"{"boxes": [{"min": [0, 0, 0], "max": [16, 8, 16]}]}"#,
            "[]",
            "shape",
        ),
        (
            r#"[{"min": [0, 0, 0], "max": [16, 8, 16]}]"#,
            "{}",
            "shape/boxes",
        ),
        (
            r#"{"min": [0, 0, 0], "max": [16, 8, 16]}"#,
            "7",
            "shape/boxes/0",
        ),
    ];
    for (member, instead, path) in cases {
        assert!(slab.contains(member), "{member}");
        let text = slab.replace(member, instead);
        assert_eq!(
            kinds(&rejects(&text)),
            [
                kind("core/invalid_type", &format!("{PAYLOAD}/{path}")),
                kind("voxel_shape/failed_to_load", ""),
            ],
            "{text}"
        );
    }
}

#[test]
fn a_payload_that_is_no_object_fails_the_file() {
    // The typed reader names no member for the payload itself, so the code is the reader's.
    let text = r#"{"format_version": "1.21.110", "minecraft:voxel_shape": 5}"#;
    assert_eq!(
        kinds(&rejects(text)),
        [
            kind("core/syntax", PAYLOAD),
            kind("voxel_shape/failed_to_load", "")
        ]
    );
}

#[test]
fn an_unreadable_file_fails_with_the_failed_to_load_line() {
    // Not JSON, at a version the envelope is checked for.
    let d = rejects(r#"{"format_version": "1.21.110", "minecraft:voxel_shape": "#);
    assert_eq!(
        kinds(&d),
        [
            kind("core/document_json", ""),
            kind("voxel_shape/failed_to_load", "")
        ]
    );
    assert!(
        d.iter()
            .next()
            .unwrap()
            .code
            .to_string()
            .starts_with("Failed to parse the Minecraft Document JSON: ")
    );
    // An empty file.
    assert_eq!(
        kinds(&rejects("")),
        [
            kind("core/empty_document", ""),
            kind("voxel_shape/failed_to_load", "")
        ]
    );
    // Not UTF-8.
    let rejected = VoxelShape::parse(
        &PackPath::from_static("shapes/test.json"),
        b"\xff\xfe{}",
        &user_pack(),
    )
    .unwrap_err();
    assert_eq!(
        kinds(&rejected.diagnostics),
        [
            kind("core/syntax", ""),
            kind("voxel_shape/failed_to_load", "")
        ]
    );
}

/// Vanilla's text of a member no schema type binds.
const NOT_IN_SCHEMA: &str = "this member was found in the input, but is not present in the Schema";

/// The finding of the unknown member at `path` of the payload.
fn unknown(path: &str) -> (&'static str, String, String) {
    error(
        "core/member_not_in_schema",
        NOT_IN_SCHEMA,
        &format!("{PAYLOAD}/{path}"),
    )
}

#[test]
fn an_unknown_member_of_the_shape_object_fails_the_file() {
    let text = slab().replace(r#""shape": {"#, r#""shape": {"origin": [0, 0, 0], "#);
    assert_eq!(errors(&rejects(&text)), [unknown("shape/origin"), failed()]);
}

#[test]
fn an_unknown_member_fails_the_file_at_every_level() {
    let slab = slab();
    let in_payload = slab.replace(r#""description": {"#, r#""extra": 1, "description": {"#);
    let in_description = slab.replace(r#""identifier":"#, r#""name": "x", "identifier":"#);
    let in_box = slab.replace(
        r#""min": [0, 0, 0]"#,
        r#""min": [0, 0, 0], "mid": [8, 4, 8]"#,
    );
    assert_eq!(errors(&rejects(&in_payload)), [unknown("extra"), failed()]);
    assert_eq!(
        errors(&rejects(&in_description)),
        [unknown("description/name"), failed()]
    );
    assert_eq!(
        errors(&rejects(&in_box)),
        [unknown("shape/boxes/0/mid"), failed()]
    );
    // Every one of them is reported, in document order.
    let everywhere = slab
        .replace(r#""description": {"#, r#""extra": 1, "description": {"#)
        .replace(r#""identifier":"#, r#""name": "x", "identifier":"#)
        .replace(r#""shape": {"#, r#""shape": {"origin": [0, 0, 0], "#)
        .replace(
            r#""min": [0, 0, 0]"#,
            r#""min": [0, 0, 0], "mid": [8, 4, 8]"#,
        );
    assert_eq!(
        errors(&rejects(&everywhere)),
        [
            unknown("extra"),
            unknown("description/name"),
            unknown("shape/origin"),
            unknown("shape/boxes/0/mid"),
            failed()
        ]
    );
}
