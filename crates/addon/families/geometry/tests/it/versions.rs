//! `format_version` handling: the struct each version selects, a missing or unreadable version,
//! the ceilings, the lenient schema below 1.19.30 and the strict one from it, and the members
//! each version declares.

use bedrock_addon_core::diagnostic::{Kind, Severity};
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::Versioned;
use bedrock_addon_family_geometry::history::{
    self, GeometryHistory, VERSIONS, v0_0_0, v1_8_0, v1_12_0, v1_14_0, v1_16_0, v1_19_30, v1_21_0,
};
use bedrock_addon_family_geometry::{FitToFrame, GeometryFile, Locator, load_keyed_file};

use crate::common::{
    DID_NOT_VALIDATE, KEYED_PIECE, clean, count, engine, expect, expect_at, fails_schema, first,
    geometry, load, load_at, loaded, north_rotation, north_rotation_file, piece_path, rejected, rp,
    transforms, with_bone,
};

#[test]
fn the_chain_has_eight_versions_from_0_0_0_to_1_26_40() {
    let v = FormatVersion::new;
    assert_eq!(
        VERSIONS,
        [
            v(0, 0, 0),
            v(1, 8, 0),
            v(1, 12, 0),
            v(1, 14, 0),
            v(1, 16, 0),
            v(1, 19, 30),
            v(1, 21, 0),
            v(1, 26, 40)
        ]
    );
    assert_eq!(<v0_0_0::GeometryFile as Versioned>::VERSION, VERSIONS[0]);
    assert_eq!(<v1_8_0::GeometryFile as Versioned>::VERSION, VERSIONS[1]);
    assert_eq!(<v1_12_0::GeometryFile as Versioned>::VERSION, VERSIONS[2]);
    assert_eq!(<v1_14_0::GeometryFile as Versioned>::VERSION, VERSIONS[3]);
    assert_eq!(<v1_16_0::GeometryFile as Versioned>::VERSION, VERSIONS[4]);
    assert_eq!(<v1_19_30::GeometryFile as Versioned>::VERSION, VERSIONS[5]);
    assert_eq!(<v1_21_0::GeometryFile as Versioned>::VERSION, VERSIONS[6]);
    assert_eq!(<GeometryFile as Versioned>::VERSION, VERSIONS[7]);
    assert_eq!(
        <history::v1_26_40::GeometryFile as Versioned>::VERSION,
        VERSIONS[7]
    );
    assert_eq!(history::STRICT_FROM, v(1, 19, 30));
}

fn written(version: &str) -> bedrock_addon_core::document::Document<GeometryHistory> {
    let legacy = FormatVersion::new(1, 12, 0)
        > bedrock_addon_core::version::SemVersion::parse(version)
            .unwrap()
            .format_version();
    let text = if legacy {
        format!(r#"{{"format_version": "{version}", "geometry.x": {{}}}}"#)
    } else {
        format!(
            r#"{{"format_version": "{version}", "minecraft:geometry": [{{"description": {{"identifier": "geometry.x"}}}}]}}"#
        )
    };
    loaded(GeometryFile::parse_as_written(
        &PackPath::from_static("models/entity/x.json"),
        text.as_bytes(),
        &rp(),
    ))
}

/// Selection is `VERSIONS[i] <= version < VERSIONS[i + 1]`, both ends of every range.
#[test]
fn a_version_selects_the_struct_whose_range_holds_it() {
    let cases = [
        ("0.0.1", 0),
        ("1.7.99", 0),
        ("1.8.0", 1),
        ("1.11.0", 1),
        ("1.12.0", 2),
        ("1.13.99", 2),
        ("1.14.0", 3),
        ("1.15.99", 3),
        ("1.16.0", 4),
        ("1.19.29", 4),
        ("1.19.30", 5),
        ("1.20.99", 5),
        ("1.21.0", 6),
        ("1.26.39", 6),
        ("1.26.40", 7),
        ("1.26.50", 7),
    ];
    for (version, index) in cases {
        let document = written(version);
        assert_eq!(
            document.value().parsed_version(),
            VERSIONS[index],
            "{version}"
        );
        assert_eq!(document.version().parsed_as, VERSIONS[index], "{version}");
        assert!(!document.version().upgraded, "not upgraded yet");
    }
}

#[test]
fn the_newest_struct_is_not_marked_upgraded() {
    let text = r#"{"format_version": "1.26.40", "minecraft:geometry": [{"description": {"identifier": "geometry.x"}}]}"#;
    let document = loaded(load(text));
    assert!(!document.version().upgraded);
    assert_eq!(document.version().parsed_as, VERSIONS[7]);
    let older = loaded(load(&text.replace("1.26.40", "1.26.39")));
    assert!(older.version().upgraded);
}

/// A 1.8.0 file is loaded as the 1.8.0 struct, upgraded, with the version it was written at.
#[test]
fn a_1_8_0_file_is_loaded_upgraded_from_the_version_it_was_written_at() {
    let text = r#"{"format_version": "1.8.0", "geometry.pig:geometry.quadruped": {"texturewidth": 64, "bones": [{"name": "body", "neverRender": true}]}}"#;
    let direct = loaded(load(text));
    assert!(direct.version().upgraded);
    assert_eq!(direct.version().written, Some(FormatVersion::new(1, 8, 0)));
    assert_eq!(direct.version().parsed_as, VERSIONS[1]);
}

#[test]
fn a_missing_format_version_is_an_information_and_the_file_is_1_0_0() {
    let document = loaded(load(r#"{"geometry.x": {}}"#));
    let d = document.diagnostics();
    assert_eq!(d.len(), 1);
    expect(
        d,
        "core/missing_format_version",
        Severity::Info,
        "no format_version",
    );
    assert_eq!(document.version().written, None);
    assert_eq!(document.version().effective, FormatVersion::new(1, 0, 0));
    assert_eq!(document.version().parsed_as, FormatVersion::new(0, 0, 0));
    assert_eq!(document.value().format_version, FormatVersion::new(1, 0, 0));
}

#[test]
fn an_unreadable_format_version_is_an_information_and_the_file_is_1_0_0() {
    for (written, shown) in [
        ("\"beta\"", "beta"),
        ("\"one\"", "one"),
        ("5", "5"),
        ("[1, 8, 0]", "[1, 8, 0]"),
        ("\"*\"", "*"),
    ] {
        let text = format!(r#"{{"format_version": {written}, "geometry.x": {{}}}}"#);
        let document = loaded(load(&text));
        let d = document.diagnostics();
        assert_eq!(d.len(), 1, "{written}");
        expect_at(
            d,
            "geometry/version_not_valid",
            Severity::Info,
            "format_version",
            &format!("format_version '{shown}' is not a valid version; treated as 1.0.0"),
        );
        assert_eq!(document.version().effective, FormatVersion::new(1, 0, 0));
    }
    // The file is then of the oldest shape: a modern payload does not validate.
    let d = rejected(load(
        r#"{"format_version": "beta", "minecraft:geometry": [{"description": {"identifier": "geometry.x"}}]}"#,
    ));
    expect(
        &d,
        "core/required_child",
        Severity::Error,
        r"Required child geometry\.[a-zA-Z0-9_.'-:]+ not found",
    );
}

#[test]
fn a_keyed_file_above_1_11_0_fails_the_file() {
    let file = |version: &str| format!(r#"{{"format_version": "{version}", "geometry.x": {{}}}}"#);
    fails_schema(
        load(&file("1.11.1")),
        "geometry/above_max_version",
        "format_version",
        "Version 1.11.1 greater than max allowed version (1.11.0)",
    );
    fails_schema(
        load(&file("1.11.99")),
        "geometry/above_max_version",
        "format_version",
        "Version 1.11.99 greater than max allowed version (1.11.0)",
    );
    for version in ["1.11.0", "1.10.0", "1.8.0"] {
        clean(loaded(load(&file(version))).diagnostics());
    }
}

#[test]
fn a_file_newer_than_the_game_is_refused() {
    let d = rejected(load(&geometry("9.0.0", "geometry.x", "")));
    expect_at(
        &d,
        "geometry/exceeds_game_version",
        Severity::Error,
        "format_version",
        "Error: geometry file format version: 9.0.0 exceeds game version: 1.26.60. Skipping.",
    );
    assert_eq!(d.len(), 1, "nothing else is read");
    // The engine version itself loads; the patch above it does not.
    loaded(load(&geometry("1.26.60", "geometry.x", "")));
    expect_at(
        &rejected(load(&geometry("1.26.61", "geometry.x", ""))),
        "geometry/exceeds_game_version",
        Severity::Error,
        "format_version",
        "Error: geometry file format version: 1.26.61 exceeds game version: 1.26.60. Skipping.",
    );
    let d = rejected(load_at(
        "models/entity/x.json",
        &geometry("1.26.40", "geometry.x", ""),
        &engine(1, 26, 20),
    ));
    expect(
        &d,
        "geometry/exceeds_game_version",
        Severity::Error,
        "Error: geometry file format version: 1.26.40 exceeds game version: 1.26.20. Skipping.",
    );
}

/// The keyed reader reads a keyed file of 1.12.0 by the keyed layout's rules and keeps the
/// version the file states.
#[test]
fn the_keyed_reader_reads_a_keyed_file_of_1_12_0_with_the_version_it_states() {
    let document = loaded(load_keyed_file(
        &piece_path(),
        KEYED_PIECE.as_bytes(),
        &rp(),
    ));
    let file = document.value();
    assert_eq!(file.format_version, FormatVersion::new(1, 12, 0));
    assert_eq!(
        document.version().written,
        Some(FormatVersion::new(1, 12, 0))
    );
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 8, 0));
    assert_eq!(file.geometries.len(), 1);
    assert_eq!(
        file.geometries[0].description.identifier.as_str(),
        "geometry.hat"
    );
    let bone = &file.geometries[0].bones.as_ref().unwrap()[1];
    assert_eq!(bone.parent.as_deref(), Some("waist"));
    assert!(bone.poly_mesh.is_some());
    assert_eq!(
        document.diagnostics().at_least(Severity::Warning).count(),
        0,
        "{:?}",
        document.diagnostics()
    );
}

/// The game's ceiling holds for the version a keyed file states.
#[test]
fn the_keyed_reader_holds_the_game_s_ceiling_for_the_version_the_file_states() {
    let d = rejected(load_keyed_file(
        &piece_path(),
        KEYED_PIECE.as_bytes(),
        &engine(1, 11, 0),
    ));
    assert_eq!(
        count(&d, "geometry/exceeds_game_version", Severity::Error),
        1,
        "{d:?}"
    );
}

#[test]
fn an_unknown_member_fails_the_file_from_1_19_30() {
    let bone = r#", "neverRender": true"#;
    fails_schema(
        load(&with_bone("1.19.30", bone)),
        "core/child_not_valid",
        "minecraft:geometry/0/bones/0/neverRender",
        "child 'neverRender' not valid here.",
    );
    let document = loaded(load(&with_bone("1.19.20", bone)));
    expect(
        document.diagnostics(),
        "core/unrecognized_field_worded",
        Severity::Info,
        "child 'neverRender' not valid here (removed; format_version < 1.19.30)",
    );
    loaded(load(&with_bone("1.19.29", bone)));
}

#[test]
fn an_unknown_member_of_a_1_12_0_file_is_removed_with_an_information() {
    let document = loaded(load(&with_bone("1.12.0", r#", "neverRender": true"#)));
    expect_at(
        document.diagnostics(),
        "core/unrecognized_field_worded",
        Severity::Info,
        "minecraft:geometry/0/bones/0/neverRender",
        "child 'neverRender' not valid here (removed; format_version < 1.19.30)",
    );
    assert!(!document.diagnostics().has_errors());
    let bone = &document.value().geometries[0].bones()[0];
    assert_eq!(bone.name, "body");
    assert!(bone.legacy.is_empty(), "a native 1.12 file has no side-car");
}

/// Below 1.19.30 an unknown member is dropped with an information, its only finding. The game
/// removes it silently during the lenient validation of the upgrade.
#[test]
fn an_unknown_member_below_1_19_30_is_its_only_finding() {
    let document = loaded(load(&with_bone("1.19.29", r#", "glow": 1"#)));
    let d = document.diagnostics();
    assert_eq!(d.len(), 1);
    expect_at(
        d,
        "core/unrecognized_field_worded",
        Severity::Info,
        "minecraft:geometry/0/bones/0/glow",
        "child 'glow' not valid here (removed; format_version < 1.19.30)",
    );
}

#[test]
fn an_unknown_member_of_a_1_21_0_file_fails_it() {
    let text = r#"{"format_version": "1.21.0", "minecraft:geometry": [
        {"description": {"identifier": "geometry.a"}, "bones": [{"name": "body", "neverRender": true}]},
        {"description": {"identifier": "geometry.b"}}]}"#;
    let d = rejected(load(text));
    expect_at(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "minecraft:geometry/0/bones/0/neverRender",
        "child 'neverRender' not valid here.",
    );
    expect(
        &d,
        "geometry/did_not_validate",
        Severity::Error,
        DID_NOT_VALIDATE,
    );
}

#[test]
fn an_unknown_member_is_judged_at_every_level_of_the_file() {
    // Root, geometry, description, cube, face: removed below 1.19.30, fatal from it.
    let file = |version: &str| {
        format!(
            r#"{{"format_version": "{version}", "extra_root": 1, "minecraft:geometry": [{{"extra_geometry": 1,
                "description": {{"identifier": "geometry.x", "debug": true}},
                "bones": [{{"name": "body", "cubes": [{{"extra_cube": 1, "uv": {{"north": {{"uv": [0, 0], "extra_face": 1}}, "top": {{}}}}}}]}}]}}]}}"#
        )
    };
    let document = loaded(load(&file("1.19.29")));
    let d = document.diagnostics();
    assert_eq!(
        count(d, "core/unrecognized_field_worded", Severity::Info),
        6
    );
    for at in [
        "extra_root",
        "minecraft:geometry/0/extra_geometry",
        "minecraft:geometry/0/description/debug",
        "minecraft:geometry/0/bones/0/cubes/0/extra_cube",
        "minecraft:geometry/0/bones/0/cubes/0/uv/north/extra_face",
        "minecraft:geometry/0/bones/0/cubes/0/uv/top",
    ] {
        assert!(
            d.iter()
                .any(|f| f.code.id() == "core/unrecognized_field_worded"
                    && f.location.json_path.to_string() == at),
            "{at}"
        );
    }
    let d = rejected(load(&file("1.19.30")));
    assert_eq!(count(&d, "core/child_not_valid", Severity::Error), 6);
    expect(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'debug' not valid here.",
    );
}

#[test]
fn a_member_of_the_wrong_type_is_removed_below_1_19_30_and_fatal_from_it() {
    let bone = r#", "pivot": "centre", "inflate": "1", "mirror": 1, "cubes": {}"#;
    let document = loaded(load(&with_bone("1.19.29", bone)));
    let d = document.diagnostics();
    assert_eq!(count(d, "core/unknown_child_option", Severity::Info), 4);
    expect_at(
        d,
        "core/unknown_child_option",
        Severity::Info,
        "minecraft:geometry/0/bones/0/pivot",
        "unknown child schema option type.  Allowed types: array",
    );
    expect_at(
        d,
        "core/unknown_child_option",
        Severity::Info,
        "minecraft:geometry/0/bones/0/mirror",
        "unknown child schema option type.  Allowed types: bool",
    );
    let body = &document.value().geometries[0].bones()[0];
    assert_eq!((body.pivot, body.inflate, body.mirror), (None, None, None));
    assert!(body.cubes.is_none());
    let d = rejected(load(&with_bone("1.19.30", bone)));
    assert_eq!(count(&d, "core/unknown_child_option", Severity::Error), 4);
    expect(
        &d,
        "geometry/did_not_validate",
        Severity::Error,
        DID_NOT_VALIDATE,
    );
}

/// From 1.19.30 an element of `minecraft:geometry` that is no geometry refuses the file.
#[test]
fn an_element_of_the_geometry_list_that_is_no_object_fails_a_file_from_1_19_30() {
    fails_schema(
        load(r#"{"format_version": "1.21.0", "minecraft:geometry": [7]}"#),
        "core/unknown_child_option",
        "minecraft:geometry/0",
        "unknown child schema option type.  Allowed types: object",
    );
}

#[test]
fn a_namespaced_identifier_fails_the_schema_below_1_19_30_and_the_identifier_rule_from_it() {
    let file = |version: &str| {
        format!(
            r#"{{"format_version": "{version}", "minecraft:geometry": [
                {{"description": {{"identifier": "geometry.ok"}}}},
                {{"description": {{"identifier": "geometry.a:geometry.b"}}}}]}}"#
        )
    };
    for version in ["1.12.0", "1.16.0", "1.19.29"] {
        let d = rejected(load(&file(version)));
        expect_at(
            &d,
            "geometry/no_namespace_custom",
            Severity::Error,
            "minecraft:geometry/1/description/identifier",
            "Error: namespaces are not supported for custom geometry: identifier: geometry.a:geometry.b",
        );
        expect(
            &d,
            "geometry/did_not_validate",
            Severity::Error,
            DID_NOT_VALIDATE,
        );
    }
    // From 1.19.30 the schema lets the `:` pass and the identifier loop refuses it: no
    // "didn't validate".
    let d = rejected(load(&file("1.19.30")));
    assert_eq!(
        count(&d, "geometry/no_namespace_custom", Severity::Error),
        1
    );
}

/// Bone `parent` is not part of the schema below 1.8, so the lenient validation removes it
/// (the game silently; we with the information of every removed member); the bone
/// reaches the newest shape without a parent, and from 1.8.0 the member is read.
#[test]
fn a_bone_parent_below_1_8_is_removed_by_the_lenient_validation() {
    let file = |version: &str| {
        format!(
            r#"{{{version}"geometry.pig": {{"bones": [{{"name": "body"}}, {{"name": "leg", "parent": "body"}}]}}}}"#
        )
    };
    for version in [
        "",
        r#""format_version": "1.0.0", "#,
        r#""format_version": "1.7.0", "#,
    ] {
        let document = loaded(load(&file(version)));
        expect_at(
            document.diagnostics(),
            "core/unrecognized_field_worded",
            Severity::Info,
            "geometry.pig/bones/1/parent",
            "child 'parent' not valid here (removed; format_version < 1.19.30)",
        );
        assert_eq!(
            count(
                document.diagnostics(),
                "core/unrecognized_field_worded",
                Severity::Info
            ),
            1,
            "{version}"
        );
        assert_eq!(
            document
                .diagnostics()
                .iter()
                .filter(
                    |f| f.code.kind() == Kind::UnresolvedReference && f.severity == Severity::Info
                )
                .count(),
            0,
            "{version}"
        );
        let geometry = &document.value().geometries[0];
        let leg = geometry.bone("leg").expect("the bone is kept");
        assert_eq!(leg.parent, None, "{version}");
        // The written text has no `parent` either.
        assert!(!document.to_json().unwrap().contains("parent"), "{version}");
    }
    let document = loaded(load(&file(r#""format_version": "1.8.0", "#)));
    clean(document.diagnostics());
    let geometry = &document.value().geometries[0];
    assert_eq!(
        geometry.bone("leg").and_then(|b| b.parent.as_deref()),
        Some("body")
    );
}

#[test]
fn preserve_model_pose_is_read_below_1_8_and_removed_from_it() {
    let geometry =
        first(r#"{"format_version": "1.1", "geometry.x": {"preserve_model_pose": true}}"#);
    assert_eq!(geometry.legacy.preserve_model_pose, Some(true));
    assert!(!geometry.legacy.is_empty());
    // From 1.8 the member is undeclared.
    let document = loaded(load(
        r#"{"format_version": "1.8.0", "geometry.x": {"preserve_model_pose": true}}"#,
    ));
    assert!(document.value().geometries[0].legacy.is_empty());
    expect(
        document.diagnostics(),
        "core/unrecognized_field_worded",
        Severity::Info,
        "child 'preserve_model_pose' not valid here (removed; format_version < 1.19.30)",
    );
}

#[test]
fn a_locator_object_is_read_below_1_8_and_removed_in_1_8() {
    let text = |version: &str| {
        format!(
            r#"{{"format_version": "{version}", "geometry.x": {{"bones": [{{"name": "body", "locators": {{"lead": {{"offset": [0, 1, 0]}}, "hand": [1, 2, 3]}}}}]}}}}"#
        )
    };
    let document = loaded(load(&text("1.7.0")));
    clean(document.diagnostics());
    let locators = document.value().geometries[0].bones()[0]
        .locators
        .clone()
        .unwrap();
    assert_eq!(
        locators["lead"],
        Locator::Placed {
            offset: [0.0, 1.0, 0.0],
            rotation: None,
            ignore_inherited_scale: None
        }
    );
    assert_eq!(locators["hand"], Locator::Position([1.0, 2.0, 3.0]));
    // 1.8 declares the vector only: the object is a wrong type, removed.
    let document = loaded(load(&text("1.8.0")));
    expect_at(
        document.diagnostics(),
        "core/unknown_child_option",
        Severity::Info,
        "geometry.x/bones/0/locators/lead",
        "unknown child schema option type.  Allowed types: array",
    );
    let locators = document.value().geometries[0].bones()[0]
        .locators
        .clone()
        .unwrap();
    assert_eq!(locators.len(), 1);
    assert!(locators.contains_key("hand"));
}

const BINDING: &str = r#", "binding": "q.item_slot_to_bone_name(c.item_slot)""#;

#[test]
fn a_binding_below_1_16_is_removed_with_an_information() {
    for version in ["1.14.0", "1.15.99", "1.12.0"] {
        let document = loaded(load(&crate::common::with_bone(version, BINDING)));
        assert!(document.value().geometries[0].bones()[0].binding.is_none());
        expect_at(
            document.diagnostics(),
            "core/unrecognized_field_worded",
            Severity::Info,
            "minecraft:geometry/0/bones/0/binding",
            "child 'binding' not valid here (removed; format_version < 1.19.30)",
        );
    }
}

#[test]
fn a_binding_from_1_16_is_read() {
    for version in ["1.16.0", "1.19.30", "1.21.0", "1.26.40"] {
        let document = loaded(load(&crate::common::with_bone(version, BINDING)));
        clean(document.diagnostics());
        let binding = document.value().geometries[0].bones()[0].binding.clone();
        assert_eq!(
            binding
                .as_ref()
                .and_then(|m| m.source())
                .map(bedrock_addon_core::molang::MolangSource::as_str),
            Some("q.item_slot_to_bone_name(c.item_slot)"),
            "{version}"
        );
    }
}

/// `uv_rotation` is undeclared below 1.21: removed leniently below 1.19.30, fatal from it.
#[test]
fn a_uv_rotation_below_1_21_is_removed_below_1_19_30_and_fatal_from_it() {
    let (read, d) = north_rotation(&north_rotation_file("1.16.0", "90"));
    assert_eq!(read, None);
    expect(
        &d,
        "core/unrecognized_field_worded",
        Severity::Info,
        "child 'uv_rotation' not valid here (removed; format_version < 1.19.30)",
    );
    fails_schema(
        load(&north_rotation_file("1.19.30", "90")),
        "core/child_not_valid",
        "minecraft:geometry/0/bones/0/cubes/0/uv/north/uv_rotation",
        "child 'uv_rotation' not valid here.",
    );
    fails_schema(
        load(&north_rotation_file("1.20.99", "90")),
        "core/child_not_valid",
        "minecraft:geometry/0/bones/0/cubes/0/uv/north/uv_rotation",
        "child 'uv_rotation' not valid here.",
    );
}

/// `item_display_transforms` is undeclared below 1.21: fatal from 1.19.30, removed below it.
#[test]
fn item_display_transforms_below_1_21_are_removed_below_1_19_30_and_fatal_from_it() {
    fails_schema(
        load(&transforms("1.20.80", "{}")),
        "core/child_not_valid",
        "minecraft:geometry/0/item_display_transforms",
        "child 'item_display_transforms' not valid here.",
    );
    let document = loaded(load(&transforms("1.16.0", "{}")));
    assert!(
        document.value().geometries[0]
            .item_display_transforms
            .is_none()
    );
}

#[test]
fn an_embedded_transform_below_1_21_110_is_an_error_and_not_read() {
    let both = r#"{"embedded": {"scale": [1, 1, 1]}, "gui": {"scale": [2, 2, 2]}}"#;
    let document = loaded(load(&transforms("1.21.100", both)));
    expect_at(
        document.diagnostics(),
        "geometry/embedded_too_old",
        Severity::Error,
        "minecraft:geometry/0/item_display_transforms/embedded",
        "\"item_display_transform\" for \"geometry.x\" is invalid - \"embedded\" can only be used in a file versioned 1.21.110 or higher",
    );
    let t = document.value().geometries[0]
        .item_display_transforms
        .clone()
        .unwrap();
    assert_eq!(t.embedded, None);
    assert_eq!(t.gui.unwrap().scale, Some([2.0, 2.0, 2.0]));
    for (version, read) in [("1.21.109", false), ("1.21.110", true)] {
        let geometry = first(&transforms(version, both));
        let t = geometry.item_display_transforms.unwrap();
        assert_eq!(t.embedded.is_some(), read, "{version}");
    }
    clean(loaded(load(&transforms("1.21.110", both))).diagnostics());
}

#[test]
fn the_fit_to_frame_mode_follows_the_file_version() {
    let mode = |version: &str, gui: &str| {
        let document = loaded(load(&transforms(version, &format!(r#"{{"gui": {gui}}}"#))));
        clean(document.diagnostics());
        let file = document.value();
        file.geometries[0]
            .item_display_transforms
            .clone()
            .unwrap()
            .gui
            .unwrap()
            .fit_to_frame(file.format_version)
    };
    let off = r#"{"fit_to_frame": false}"#;
    assert_eq!(mode("1.21.120", off), FitToFrame::Legacy);
    assert_eq!(mode("1.21.129", off), FitToFrame::Legacy);
    assert_eq!(mode("1.21.130", off), FitToFrame::Unscaled);
    assert_eq!(
        mode("1.21.120", r#"{"fit_to_frame": true}"#),
        FitToFrame::Fit
    );
    assert_eq!(mode("1.21.130", "{}"), FitToFrame::Fit);
}

/// A game older than 1.26.40 does not know `shelf` at all.
#[test]
fn a_shelf_transform_is_no_member_for_a_game_below_1_26_40() {
    for game in [engine(1, 26, 20), engine(1, 26, 39)] {
        let text = transforms("1.21.0", r#"{"shelf": {}}"#);
        let found = load_at("models/entity/x.json", &text, &game);
        assert_eq!(
            found.as_ref().map_err(|r| r.diagnostics.len()).err(),
            Some(2),
            "the schema's refusal and its closing line alone"
        );
        fails_schema(
            found,
            "core/child_not_valid",
            "minecraft:geometry/0/item_display_transforms/shelf",
            "child 'shelf' not valid here.",
        );
    }
}

#[test]
fn a_shelf_in_a_file_below_1_26_40_is_refused_by_a_game_from_1_26_40() {
    for engine_version in [engine(1, 26, 40), engine(1, 26, 45), rp()] {
        let d = rejected(load_at(
            "models/entity/x.json",
            &transforms("1.21.0", r#"{"shelf": {"scale": [1, 1, 1]}, "gui": {}}"#),
            &engine_version,
        ));
        expect_at(
            &d,
            "geometry/shelf_too_old",
            Severity::Error,
            "minecraft:geometry/0/item_display_transforms/shelf",
            "\"item_display_transform\" for \"geometry.x\" is invalid - \"shelf\" can only be used in a file version 1.26.40 or higher",
        );
        assert_eq!(d.len(), 1, "the step's message alone");
    }
    expect_at(
        &rejected(load(&transforms("1.26.39", r#"{"shelf": {}}"#))),
        "geometry/shelf_too_old",
        Severity::Error,
        "minecraft:geometry/0/item_display_transforms/shelf",
        "\"item_display_transform\" for \"geometry.x\" is invalid - \"shelf\" can only be used in a file version 1.26.40 or higher",
    );
    loaded(load(&transforms("1.26.40", r#"{"shelf": {}}"#)));
}
