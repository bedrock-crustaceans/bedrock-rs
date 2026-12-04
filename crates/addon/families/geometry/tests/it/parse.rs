//! Reading a geometry file into the typed value: the shapes a file is accepted in, its members
//! and their defaults, and the input that is refused.

use bedrock_addon_core::diagnostic::{Kind, Severity};
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_geometry::{Locator, load_file, load_keyed_file};

use crate::common::{
    DID_NOT_VALIDATE, EVERY_NEWEST_MEMBER, KEYED_PIECE, base_game, clean, count, cubes, expect,
    expect_at, fails_schema, first, geometry, load, load_at, loaded, piece_path, rejected, rp,
    transforms, vanilla_current_files, vanilla_files, with_bone,
};

/// Every vanilla file of the fixtures loads from the base-game pack without a finding, with its
/// one geometry.
#[test]
fn the_vanilla_files_load_clean() {
    for file in vanilla_files().into_iter().chain(vanilla_current_files()) {
        let document = loaded(load_at(file.path, &file.text, &base_game()));
        clean(document.diagnostics());
        assert_eq!(document.value().geometries.len(), 1, "{}", file.name);
    }
}

/// A file of every member of the newest schema reads each of them.
#[test]
fn every_member_of_the_newest_schema_is_read() {
    let document = loaded(load(EVERY_NEWEST_MEMBER));
    clean(document.diagnostics());
    let file = document.value();
    assert_eq!(file.format_version, FormatVersion::new(1, 26, 40));
    assert_eq!(file.debug, Some(true));
    assert_eq!(file.geometry("GEOMETRY.bare").unwrap().bones, None);
    assert!(file.geometry("geometry.none").is_none());
    let full = file.geometry("geometry.full").unwrap();
    let names: Vec<&str> = full
        .item_display_transforms
        .as_ref()
        .unwrap()
        .iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(
        names,
        bedrock_addon_family_geometry::ItemDisplayTransforms::NAMES
    );
    // Empty members keep their presence.
    let empty = full.bone("empty").unwrap();
    assert_eq!(empty.cubes.as_ref().map(Vec::len), Some(0));
    assert_eq!(
        empty.locators.as_ref().map(indexmap::map::IndexMap::len),
        Some(0)
    );
}

#[test]
fn a_file_that_is_not_an_object_is_refused() {
    for text in ["[]", "5", "\"geometry\"", "true"] {
        let d = rejected(load(text));
        expect(
            &d,
            "geometry/not_an_object",
            Severity::Error,
            "geometry file could not be loaded: expected the contents to be inside a JSON object - The file has to start with an \"{\" and end with a \"}\"",
        );
        assert_eq!(d.len(), 1, "{text}");
    }
}

#[test]
fn a_file_of_broken_json_is_a_parse_error() {
    let d = rejected(load(
        r#"{"format_version": "1.12.0", "minecraft:geometry": ["#,
    ));
    assert_eq!(d.len(), 1);
    let finding = d.iter().next().unwrap();
    assert_eq!(finding.code.id(), "core/parse_error");
    assert_eq!(finding.severity, Severity::Error);
    assert!(
        finding.code.to_string().starts_with("parse error:\n"),
        "{}",
        finding.code
    );
}

#[test]
fn a_file_nested_too_deep_is_a_parse_error() {
    let text = format!("{}{}", "[".repeat(100_000), "]".repeat(100_000));
    let d = rejected(load(&text));
    expect(
        &d,
        "core/parse_error",
        Severity::Error,
        "parse error:\nnesting too deep",
    );
}

#[test]
fn an_empty_or_null_file_is_skipped_with_an_information() {
    for text in ["", "   \n", "null", "\u{feff}", " null "] {
        let d = rejected(load(text));
        assert_eq!(d.len(), 1, "{text:?}");
        let finding = d.iter().next().unwrap();
        assert_eq!(finding.code.id(), "core/empty_document");
        assert_eq!(
            finding.severity,
            Severity::Info,
            "skipped, which is no failure"
        );
    }
}

#[test]
fn a_geometry_without_an_identifier_fails_the_file() {
    let text = r#"{"format_version": "1.12.0", "minecraft:geometry": [{"description": {}}]}"#;
    fails_schema(
        load(text),
        "core/required_child",
        "minecraft:geometry/0/description",
        "Required child identifier not found",
    );
}

#[test]
fn every_required_member_is_required_in_the_lenient_mode_too() {
    let cases = [
        (
            r#"{"format_version": "1.12.0"}"#.to_owned(),
            "Required child minecraft:geometry not found",
            "",
        ),
        (
            r#"{"format_version": "1.12.0", "minecraft:geometry": [{}]}"#.to_owned(),
            "Required child description not found",
            "minecraft:geometry/0",
        ),
        (
            r#"{"format_version": "1.12.0", "minecraft:geometry": [{"description": {"identifier": "geometry.x"}, "bones": [{}]}]}"#.to_owned(),
            "Required child name not found",
            "minecraft:geometry/0/bones/0",
        ),
        (
            cubes("1.12.0", r#"{"uv": {"north": {}}}"#),
            "Required child uv not found",
            "minecraft:geometry/0/bones/0/cubes/0/uv/north",
        ),
        (
            with_bone("1.12.0", r#", "poly_mesh": {}"#),
            "Required child polys not found",
            "minecraft:geometry/0/bones/0/poly_mesh",
        ),
        (
            with_bone("1.12.0", r#", "texture_meshes": [{}]"#),
            "Required child texture not found",
            "minecraft:geometry/0/bones/0/texture_meshes/0",
        ),
        (
            with_bone("1.12.0", r#", "locators": {"a": {"rotation": [0, 0, 0]}}"#),
            "Required child offset not found",
            "minecraft:geometry/0/bones/0/locators/a",
        ),
        (
            r#"{"format_version": "1.8.0"}"#.to_owned(),
            r"Required child geometry\.[a-zA-Z0-9_.'-:]+ not found",
            "",
        ),
        (
            r#"{"format_version": "1.8.0", "geometry.x": {"bones": [{}]}}"#.to_owned(),
            "Required child name not found",
            "geometry.x/bones/0",
        ),
        (
            r#"{"geometry.x": {"bones": [{}]}}"#.to_owned(),
            "Required child name not found",
            "geometry.x/bones/0",
        ),
    ];
    for (text, message, at) in cases {
        fails_schema(load(&text), "core/required_child", at, message);
    }
    // A required member of the wrong type is removed and then missing.
    let document = load(&with_bone("1.12.0", "").replace(r#""name": "body""#, r#""name": 5"#));
    fails_schema(
        document,
        "core/required_child",
        "minecraft:geometry/0/bones/0",
        "Required child name not found",
    );
}

/// The required members are looked for once every member of the object validated: an object
/// that already failed reports its failure alone.
#[test]
fn a_missing_required_member_is_not_reported_beside_another_failure_of_its_object() {
    let text = r#"{"format_version": "1.21.0", "minecraft:geometry": [{"description": {"identifier": "geometry.x"}, "bones": [{"neverRender": true}]}]}"#;
    let d = rejected(load(text));
    assert_eq!(count(&d, "core/child_not_valid", Severity::Error), 1);
    assert_eq!(
        d.iter()
            .filter(|f| f.kind() == Kind::MissingRequired && f.severity == Severity::Error)
            .count(),
        0
    );
}

#[test]
fn an_empty_geometry_list_fails_the_file() {
    for version in ["1.12.0", "1.21.0"] {
        let text = format!(r#"{{"format_version": "{version}", "minecraft:geometry": []}}"#);
        let result = load(&text);
        let d = rejected(result);
        expect_at(
            &d,
            "core/array_too_small",
            Severity::Error,
            "minecraft:geometry",
            "Array too small (0 < 1)",
        );
        expect(
            &d,
            "geometry/did_not_validate",
            Severity::Error,
            DID_NOT_VALIDATE,
        );
    }
}

/// Below 1.19.30 an element of `minecraft:geometry` that is no object is removed with an
/// information; a list left without an element by that still loads, since it held its elements
/// when the minimum of one was checked.
#[test]
fn elements_of_the_geometry_list_that_are_no_object_are_removed_below_1_19_30() {
    let document = loaded(load(
        r#"{"format_version": "1.12.0", "minecraft:geometry": [7, "x"]}"#,
    ));
    assert!(document.value().geometries.is_empty());
    assert_eq!(
        count(
            document.diagnostics(),
            "core/unknown_child_option",
            Severity::Info
        ),
        2
    );
    assert_eq!(
        count(
            document.diagnostics(),
            "core/array_too_small",
            Severity::Error
        ),
        0
    );
    // One element left: the file loads with it.
    let document = loaded(load(
        r#"{"format_version": "1.12.0", "minecraft:geometry": [7, {"description": {"identifier": "geometry.x"}}]}"#,
    ));
    assert_eq!(document.value().geometries.len(), 1);
}

#[test]
fn an_identifier_needs_a_geometry_name_somewhere_in_it() {
    fails_schema(
        load(&geometry("1.12.0", "pig", "")),
        "core/invalid_value",
        "minecraft:geometry/0/description/identifier",
        "invalid value",
    );
    fails_schema(
        load(&geometry("1.21.0", "demo:pig", "")),
        "core/invalid_value",
        "minecraft:geometry/0/description/identifier",
        "invalid value",
    );
    // A search, not a full match.
    loaded(load(&geometry("1.12.0", "foo.geometry.bar", "")));
    loaded(load_at(
        "models/blocks/x.json",
        &geometry("1.21.0", "minecraft:foo.geometry.bar", ""),
        &base_game(),
    ));
}

#[test]
fn the_last_geometry_of_an_identifier_is_the_one_a_file_gives() {
    let text = r#"{"format_version": "1.16.0", "minecraft:geometry": [
        {"description": {"identifier": "geometry.x", "texture_width": 1}},
        {"description": {"identifier": "geometry.y"}},
        {"description": {"identifier": "geometry.x", "texture_width": 2}}]}"#;
    let document = loaded(load(text));
    let file = document.value();
    assert_eq!(file.geometries.len(), 3, "the file keeps what was written");
    assert_eq!(
        file.geometry("geometry.X")
            .unwrap()
            .description
            .texture_width,
        Some(2)
    );
}

/// Of a member written twice the last one stands,
/// whole and at its own place, at the root, in a bone and in a locator map.
#[test]
fn of_a_member_written_twice_the_last_one_stands_at_its_place() {
    let text = r#"{"format_version": "1.21.0",
        "minecraft:geometry": [{"description": {"identifier": "geometry.first"}, "nope": 1}],
        "minecraft:geometry": [{"description": {"identifier": "geometry.last"}, "bones": [
            {"name": "first", "name": "last", "locators": {"a": [1, 1, 1], "b": [2, 2, 2], "a": [9, 9, 9]}}]}]}"#;
    let document = loaded(load(text));
    assert!(
        document.diagnostics().is_empty(),
        "the first copies are not read"
    );
    let file = document.value();
    assert_eq!(file.geometries.len(), 1);
    assert_eq!(file.geometries[0].description.identifier, "geometry.last");
    let bone = &file.geometries[0].bones()[0];
    assert_eq!(bone.name, "last");
    let locators = bone.locators.as_ref().unwrap();
    let order: Vec<&str> = locators.keys().map(String::as_str).collect();
    assert_eq!(
        order,
        ["b", "a"],
        "the repeated locator is where its last copy is"
    );
    assert_eq!(locators["a"], Locator::Position([9.0, 9.0, 9.0]));
    // The legacy shape too: a geometry key written twice.
    let legacy = loaded(load(
        r#"{"format_version": "1.8.0", "geometry.x": {"texturewidth": 1, "bones": [{}]}, "geometry.x": {"texturewidth": 2}}"#,
    ));
    assert_eq!(
        legacy.value().geometries[0].description.texture_width,
        Some(2)
    );
}

#[test]
fn a_legacy_key_outside_the_geometry_pattern_is_an_unknown_member() {
    let document = loaded(load(
        r#"{"format_version": "1.8.0", "geometry.x": {}, "geometry.": {}, "model.pig": {}, "debug": true}"#,
    ));
    assert_eq!(document.value().geometries.len(), 1);
    assert_eq!(document.value().debug, Some(true));
    for key in ["geometry.", "model.pig"] {
        expect_at(
            document.diagnostics(),
            "core/unrecognized_field_worded",
            Severity::Info,
            key,
            &format!("child '{key}' not valid here (removed; format_version < 1.19.30)"),
        );
    }
    assert_eq!(
        count(
            document.diagnostics(),
            "core/unrecognized_field_worded",
            Severity::Info
        ),
        2
    );
}

#[test]
fn a_member_named_extra_is_an_unknown_member_like_any_other() {
    // No field of the family is a skipped `extra`: the member is undeclared, nothing more.
    let text = r#"{"format_version": "1.12.0", "extra": 1, "minecraft:geometry": [{"description": {"identifier": "geometry.x"}, "extra": {}}]}"#;
    let document = loaded(load(text));
    let d = document.diagnostics();
    for (at, name) in [("extra", "extra"), ("minecraft:geometry/0/extra", "extra")] {
        expect_at(
            d,
            "core/unrecognized_field_worded",
            Severity::Info,
            at,
            &format!("child '{name}' not valid here (removed; format_version < 1.19.30)"),
        );
    }
    assert_eq!(d.len(), 2);
}

/// The members of an object are read in the file's order: the findings follow it.
#[test]
fn members_are_read_in_document_order() {
    let d = rejected(load(&with_bone(
        "1.19.30",
        r#", "pivot": "x", "inflate": "y""#,
    )));
    let told: Vec<_> = d
        .iter()
        .filter(|f| f.code.id() == "core/unknown_child_option")
        .map(|f| f.location.json_path.to_string())
        .collect();
    assert_eq!(
        told,
        [
            "minecraft:geometry/0/bones/0/pivot",
            "minecraft:geometry/0/bones/0/inflate"
        ],
        "{:?}",
        crate::common::lines(&d)
    );
}

/// A number a float does not hold is read with a `LossyConversion` information at the
/// number.
#[test]
fn a_float_that_narrows_is_told_as_lossy() {
    let document = loaded(load(&with_bone(
        "1.19.30",
        r#", "inflate": 0.123456789012"#,
    )));
    let told: Vec<_> = document
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() == "core/lossy_conversion")
        .map(|f| (f.severity, f.location.json_path.to_string()))
        .collect();
    assert_eq!(
        told,
        [(
            Severity::Info,
            "minecraft:geometry/0/bones/0/inflate".to_owned()
        )],
        "{:?}",
        crate::common::lines(document.diagnostics())
    );
}

#[test]
fn an_int_member_with_a_fraction_or_beyond_an_i32_is_a_wrong_type() {
    let size = |value: &str| {
        format!(
            r#"{{"format_version": "1.21.0", "minecraft:geometry": [{{"description": {{"identifier": "geometry.x", "texture_width": {value}}}}}]}}"#
        )
    };
    for value in ["64.5", "2147483648", "-2147483649", "\"64\""] {
        fails_schema(
            load(&size(value)),
            "core/unknown_child_option",
            "minecraft:geometry/0/description/texture_width",
            "unknown child schema option type.  Allowed types: int",
        );
    }
}

/// An int member written as a float with no fraction, or at the bounds of an `i32`, is read.
#[test]
fn an_int_member_written_whole_or_at_the_i32_bounds_is_read() {
    let size = |value: &str| {
        format!(
            r#"{{"format_version": "1.21.0", "minecraft:geometry": [{{"description": {{"identifier": "geometry.x", "texture_width": {value}}}}}]}}"#
        )
    };
    for (value, read) in [
        ("64.0", 64),
        ("2147483647", i32::MAX),
        ("-2147483648", i32::MIN),
    ] {
        assert_eq!(first(&size(value)).description.texture_width, Some(read));
    }
}

/// A number beyond `f32` is read as the largest
/// finite float of its sign, with an information, where the game's float conversion gives an
/// infinity the writer has no spelling for.
#[test]
#[expect(clippy::float_cmp, reason = "the reader gives exact values")]
fn a_number_beyond_f32_is_read_as_the_largest_finite_float_with_an_information() {
    use bedrock_addon_core::molang::Molang;
    for version in ["1.12.0", "1.16.0", "1.26.40"] {
        let binding = if version == "1.12.0" {
            ""
        } else {
            r#", "binding": -1e39"#
        };
        let text = with_bone(
            version,
            &format!(r#", "inflate": 1e39, "pivot": [0, -1e39, 1e999]{binding}"#),
        );
        let document = loaded(load(&text));
        let d = document.diagnostics();
        let at = "minecraft:geometry/0/bones/0";
        for member in ["inflate", "pivot/1", "pivot/2"] {
            expect_at(
                d,
                "core/invalid_value",
                Severity::Info,
                &format!("{at}/{member}"),
                "invalid value",
            );
        }
        let bone = &document.value().geometries[0].bones()[0];
        assert_eq!(bone.inflate, Some(f32::MAX));
        assert_eq!(bone.pivot, Some([0.0, f32::MIN, f32::MAX]));
        // the three geometry members are informations; the Molang binding's clamp
        // is core's information too
        let mut infos = 3;
        if version != "1.12.0" {
            infos += 1;
            expect_at(
                d,
                "core/invalid_value",
                Severity::Info,
                &format!("{at}/binding"),
                "invalid value",
            );
            assert!(matches!(bone.binding, Some(Molang::Const(x)) if x == f32::MIN));
        }
        assert_eq!(
            count(d, "core/invalid_value", Severity::Info),
            infos,
            "{version}"
        );
    }
    // The largest float itself is no finding.
    let edge = loaded(load(&with_bone(
        "1.26.40",
        r#", "inflate": 3.4028234663852886e38"#,
    )));
    assert_eq!(
        count(edge.diagnostics(), "core/invalid_value", Severity::Info),
        0
    );
    assert_eq!(
        edge.value().geometries[0].bones()[0].inflate,
        Some(f32::MAX)
    );
}

#[test]
fn a_vector_of_another_length_fails_the_file() {
    fails_schema(
        load(&with_bone("1.16.0", r#", "pivot": [0, 1]"#)),
        "core/array_too_small",
        "minecraft:geometry/0/bones/0/pivot",
        "Array too small (2 < 3)",
    );
    fails_schema(
        load(&with_bone("1.16.0", r#", "pivot": [0, 1, 2, 3]"#)),
        "core/array_too_large",
        "minecraft:geometry/0/bones/0/pivot",
        "Array too large (4 > 3)",
    );
    fails_schema(
        load(&cubes("1.16.0", r#"{"uv": [0, 1, 2]}"#)),
        "core/array_too_large",
        "minecraft:geometry/0/bones/0/cubes/0/uv",
        "Array too large (3 > 2)",
    );
    fails_schema(
        load(&cubes("1.16.0", r#"{"uv": [0]}"#)),
        "core/array_too_small",
        "minecraft:geometry/0/bones/0/cubes/0/uv",
        "Array too small (1 < 2)",
    );
    loaded(load(&with_bone("1.16.0", r#", "pivot": [0, 1, 2]"#)));
}

/// an element of `positions` or `normals` has three
/// numbers and one of `uvs` two; another length fails the file in the lenient era as in the
/// strict one, at the element.
#[test]
fn a_poly_mesh_position_normal_or_uv_of_another_length_fails_the_file() {
    let mesh = |member: &str, element: &str| {
        let v = "[0, 0, 0]";
        format!(r#", "poly_mesh": {{"{member}": [{element}], "polys": [[{v}, {v}, {v}]]}}"#)
    };
    for (member, element, text) in [
        ("positions", "[0, 0]", "Array too small (2 < 3)"),
        ("positions", "[0, 0, 0, 0]", "Array too large (4 > 3)"),
        ("positions", "[]", "Array too small (0 < 3)"),
        ("normals", "[0, 1]", "Array too small (2 < 3)"),
        ("normals", "[0, 1, 0, 0]", "Array too large (4 > 3)"),
        ("uvs", "[0]", "Array too small (1 < 2)"),
        ("uvs", "[0, 0, 0]", "Array too large (3 > 2)"),
    ] {
        for version in ["1.8.0", "1.12.0", "1.16.0", "1.19.30", "1.21.0", "1.26.40"] {
            let (file, at) = if version == "1.8.0" {
                (
                    format!(
                        r#"{{"format_version": "1.8.0", "geometry.x": {{"bones": [{{"name": "body"{}}}]}}}}"#,
                        mesh(member, element)
                    ),
                    format!("geometry.x/bones/0/poly_mesh/{member}/0"),
                )
            } else {
                (
                    with_bone(version, &mesh(member, element)),
                    format!("minecraft:geometry/0/bones/0/poly_mesh/{member}/0"),
                )
            };
            fails_schema(
                load(&file),
                if text.contains("too large") {
                    "core/array_too_large"
                } else {
                    "core/array_too_small"
                },
                &at,
                text,
            );
        }
    }
    // The lengths the schema has load.
    loaded(load(&with_bone(
        "1.16.0",
        r#", "poly_mesh": {"positions": [[0, 0, 0]], "normals": [[0, 1, 0]], "uvs": [[0, 0]], "polys": [[[0, 0, 0], [0, 0, 0], [0, 0, 0]]]}"#,
    )));
}

#[test]
fn a_polygon_has_three_or_four_vertices_of_three_indices() {
    let polys =
        |polys: &str| with_bone("1.16.0", &format!(r#", "poly_mesh": {{"polys": {polys}}}"#));
    let v = "[0, 1, 2]";
    loaded(load(&polys(&format!(
        "[[{v}, {v}, {v}], [{v}, {v}, {v}, {v}]]"
    ))));
    fails_schema(
        load(&polys(&format!("[[{v}, {v}]]"))),
        "core/array_too_small",
        "minecraft:geometry/0/bones/0/poly_mesh/polys/0",
        "Array too small (2 < 3)",
    );
    fails_schema(
        load(&polys(&format!("[[{v}, {v}, {v}, {v}, {v}]]"))),
        "core/array_too_large",
        "minecraft:geometry/0/bones/0/poly_mesh/polys/0",
        "Array too large (5 > 4)",
    );
    fails_schema(
        load(&polys(&format!("[[{v}, {v}, [0, 1]]]"))),
        "core/array_too_small",
        "minecraft:geometry/0/bones/0/poly_mesh/polys/0/2",
        "Array too small (2 < 3)",
    );
}

#[test]
fn a_polys_string_other_than_tri_list_or_quad_list_is_refused() {
    fails_schema(
        load(&with_bone(
            "1.16.0",
            r#", "poly_mesh": {"polys": "fan_list"}"#,
        )),
        "core/not_allowed_regex",
        "minecraft:geometry/0/bones/0/poly_mesh/polys",
        "Value 'fan_list' not allowed.  Must match at least one of the following regex patterns: tri_list, quad_list",
    );
}

/// The valid values of a string `polys` are searched for in the string.
#[test]
fn a_polys_string_is_searched_for_tri_list_or_quad_list() {
    loaded(load(&with_bone(
        "1.16.0",
        r#", "poly_mesh": {"polys": "my_tri_list"}"#,
    )));
    loaded(load(&with_bone(
        "1.16.0",
        r#", "poly_mesh": {"polys": "quad_list"}"#,
    )));
}

/// A `polys` that is neither a list nor a string fails its type.
#[test]
fn a_polys_of_another_json_type_is_refused() {
    fails_schema(
        load(&with_bone("1.21.0", r#", "poly_mesh": {"polys": 5}"#)),
        "core/unknown_child_option",
        "minecraft:geometry/0/bones/0/poly_mesh/polys",
        "unknown child schema option type.  Allowed types: array, string",
    );
}

#[test]
fn a_negative_render_group_id_fails_the_file() {
    for version in ["1.16.0", "1.21.0"] {
        fails_schema(
            load(&with_bone(version, r#", "render_group_id": -1"#)),
            "core/outside_range",
            "minecraft:geometry/0/bones/0/render_group_id",
            "Value '-1' outside valid range [0, 2147483647]",
        );
    }
    fails_schema(
        load(
            r#"{"format_version": "1.8.0", "geometry.x": {"bones": [{"name": "a", "render_group_id": -7}]}}"#,
        ),
        "core/outside_range",
        "geometry.x/bones/0/render_group_id",
        "Value '-7' outside valid range [0, 2147483647]",
    );
    fails_schema(
        load(r#"{"geometry.x": {"bones": [{"name": "a", "render_group_id": -1}]}}"#),
        "core/outside_range",
        "geometry.x/bones/0/render_group_id",
        "Value '-1' outside valid range [0, 2147483647]",
    );
}

/// A `render_group_id` from zero to the largest `i32` is read.
#[test]
fn a_render_group_id_from_zero_to_the_i32_maximum_is_read() {
    let geometry = first(&with_bone("1.16.0", r#", "render_group_id": 0"#));
    assert_eq!(geometry.bones()[0].render_group_id, Some(0));
    let geometry = first(&with_bone("1.16.0", r#", "render_group_id": 2147483647"#));
    assert_eq!(geometry.bones()[0].render_group_id, Some(2_147_483_647));
}

#[test]
fn a_locator_object_without_rotation_fails_a_file_from_1_12_0() {
    let locator = |version: &str, locator: &str| {
        with_bone(version, &format!(r#", "locators": {{"lead": {locator}}}"#))
    };
    for version in ["1.12.0", "1.26.40"] {
        fails_schema(
            load(&locator(version, r#"{"offset": [0, 0, 0]}"#)),
            "core/required_child",
            "minecraft:geometry/0/bones/0/locators/lead",
            "Required child rotation not found",
        );
    }
}

/// An object locator with all its members is read as placed.
#[test]
fn a_locator_object_with_its_rotation_is_read_as_placed() {
    let geometry = first(&with_bone(
        "1.12.0",
        r#", "locators": {"lead": {"offset": [0, 1, 2], "rotation": [3, 4, 5], "ignore_inherited_scale": true}}"#,
    ));
    assert_eq!(
        geometry.bones()[0].locators.as_ref().unwrap()["lead"],
        Locator::Placed {
            offset: [0.0, 1.0, 2.0],
            rotation: Some([3.0, 4.0, 5.0]),
            ignore_inherited_scale: Some(true)
        }
    );
}

/// A locator name outside `[a-zA-Z0-9_.-]+` is no declared member.
#[test]
fn a_locator_name_outside_its_pattern_is_refused() {
    fails_schema(
        load(&with_bone("1.21.0", r#", "locators": {"a b": [0, 0, 0]}"#)),
        "core/child_not_valid",
        "minecraft:geometry/0/bones/0/locators/a b",
        "child 'a b' not valid here.",
    );
}

#[test]
fn a_locator_vector_of_another_length_leaves_the_locator_out_with_an_information() {
    // The game declares the locator arrays without a size; we note a vector of another length
    // and leave the locator out.
    let document = loaded(load(&with_bone(
        "1.16.0",
        r#", "locators": {"short": [0, 1], "long": {"offset": [0, 1, 2, 3], "rotation": [0]}, "bad_rotation": {"offset": [0, 1, 2], "rotation": [0]}, "ok": [0, 1, 2]}"#,
    )));
    let d = document.diagnostics();
    assert!(!d.has_errors());
    for at in [
        "short",
        "long/offset",
        "long/rotation",
        "bad_rotation/rotation",
    ] {
        expect_at(
            d,
            "core/invalid_value",
            Severity::Info,
            &format!("minecraft:geometry/0/bones/0/locators/{at}"),
            "invalid value",
        );
    }
    assert_eq!(count(d, "core/invalid_value", Severity::Info), 4);
    let locators = document.value().geometries[0].bones()[0]
        .locators
        .clone()
        .unwrap();
    assert_eq!(locators.len(), 1);
    assert_eq!(locators["ok"], Locator::Position([0.0, 1.0, 2.0]));
    // Strict mode: still no failure of the file.
    let document = loaded(load(&with_bone(
        "1.21.0",
        r#", "locators": {"long": {"offset": [0, 1, 2, 3], "rotation": [0, 0, 0]}}"#,
    )));
    assert!(!document.diagnostics().has_errors());
}

/// A locator whose `offset` or `rotation` is of another length is left out whole; the note at
/// the vector alone would not say that the locator's other members go with it, so the locator
/// is noted too.
#[test]
fn a_locator_left_out_for_a_vector_of_another_length_is_noted_at_the_locator() {
    const LOCATORS: &str = r#", "locators": {"k": {"offset": [0, 1, 0, 9], "rotation": [0, 0, 5], "ignore_inherited_scale": true}, "l": [1, 2, 3]}"#;
    for version in ["1.1.0", "1.21.0"] {
        let text = if version == "1.1.0" {
            format!(
                r#"{{"format_version": "1.1.0", "geometry.x": {{"bones": [{{"name": "body"{LOCATORS}}}]}}}}"#
            )
        } else {
            with_bone(version, LOCATORS)
        };
        let document = loaded(load(&text));
        let told: Vec<String> = document
            .diagnostics()
            .iter()
            .filter(|f| f.location.json_path.to_string().contains("/locators/k"))
            .map(|f| {
                let at = f.location.json_path.to_string();
                let at = at
                    .rsplit_once("/locators/")
                    .map_or("", |(_, at)| at)
                    .to_owned();
                format!("{} {:?} {at}", f.code.id(), f.severity)
            })
            .collect();
        assert_eq!(
            told,
            [
                "core/invalid_value Info k/offset",
                "core/dropped_field Info k"
            ],
            "{version}"
        );
        let written = document.to_json().expect("the geometry writes");
        assert!(
            !written.contains("\"k\"") && written.contains("\"l\""),
            "{written}"
        );
    }
}

/// A transform of a name the schema does not declare is no member.
#[test]
fn a_transform_of_an_unknown_name_is_refused() {
    fails_schema(
        load(&transforms("1.21.0", r#"{"gui2": {}}"#)),
        "core/child_not_valid",
        "minecraft:geometry/0/item_display_transforms/gui2",
        "child 'gui2' not valid here.",
    );
}

/// A transform, and the transforms, that are not an object fail their type.
#[test]
fn a_transform_that_is_not_an_object_is_refused() {
    fails_schema(
        load(&transforms("1.21.0", r#"{"gui": null}"#)),
        "core/unknown_child_option",
        "minecraft:geometry/0/item_display_transforms/gui",
        "unknown child schema option type.  Allowed types: object",
    );
    fails_schema(
        load(&transforms("1.21.0", "[]")),
        "core/unknown_child_option",
        "minecraft:geometry/0/item_display_transforms",
        "unknown child schema option type.  Allowed types: object",
    );
}

#[test]
fn fit_to_frame_outside_gui_fails_the_file() {
    for name in [
        "fixed",
        "head",
        "ground",
        "shelf",
        "embedded",
        "firstperson_righthand",
    ] {
        fails_schema(
            load(&transforms(
                "1.26.40",
                &format!(r#"{{"{name}": {{"fit_to_frame": false}}}}"#),
            )),
            "core/child_not_valid",
            &format!("minecraft:geometry/0/item_display_transforms/{name}/fit_to_frame"),
            "child 'fit_to_frame' not valid here.",
        );
    }
    // Every type the 1.21.130 schema declares refuses the member there too (`shelf` is not a
    // type of a file below 1.26.40).
    for name in [
        "fixed",
        "head",
        "ground",
        "embedded",
        "firstperson_righthand",
    ] {
        fails_schema(
            load(&transforms(
                "1.21.130",
                &format!(r#"{{"{name}": {{"fit_to_frame": false}}}}"#),
            )),
            "core/child_not_valid",
            &format!("minecraft:geometry/0/item_display_transforms/{name}/fit_to_frame"),
            "child 'fit_to_frame' not valid here.",
        );
    }
    loaded(load(&transforms(
        "1.21.130",
        r#"{"gui": {"fit_to_frame": false}}"#,
    )));
}

/// A 1.26.40 file reads `fixed` and `shelf` as written.
#[test]
fn a_1_26_40_file_reads_fixed_and_shelf_as_written() {
    let document = loaded(load(&transforms(
        "1.26.40",
        r#"{"fixed": {"scale": [0.5, 0.5, 0.5]}, "shelf": {"scale": [2, 2, 2]}}"#,
    )));
    clean(document.diagnostics());
    let t = document.value().geometries[0]
        .item_display_transforms
        .clone()
        .unwrap();
    assert_eq!(t.fixed.unwrap().scale, Some([0.5, 0.5, 0.5]));
    assert_eq!(t.shelf.unwrap().scale, Some([2.0, 2.0, 2.0]));
}

/// The visible bounds and the texture size a geometry has.
fn description(members: &str) -> (bedrock_addon_family_geometry::Description, usize) {
    let text = r#"{"format_version": "1.12.0", "minecraft:geometry": [{"description": {"identifier": "geometry.x"MEMBERS}}]}"#
        .replace("MEMBERS", members);
    let document = loaded(load(&text));
    (
        document.value().geometries[0].description.clone(),
        document.diagnostics().len(),
    )
}

/// Bounds on the edges of their range are kept as written, without a finding.
#[test]
fn bounds_inside_the_range_are_kept() {
    let (d, findings) =
        description(r#", "visible_bounds_width": 0.1, "visible_bounds_height": 50"#);
    assert_eq!(
        (d.visible_bounds_width, d.visible_bounds_height),
        (Some(0.1), Some(50.0))
    );
    assert_eq!(findings, 0);
}

/// Bounds outside their range are clamped to it.
#[test]
fn bounds_outside_the_range_are_clamped() {
    let document = loaded(load(&geometry(
        "1.12.0",
        "geometry.x",
        "",
    ).replace(
        r#""identifier": "geometry.x""#,
        r#""identifier": "geometry.x", "visible_bounds_width": 0.09, "visible_bounds_height": 50.5"#,
    )));
    let d = &document.value().geometries[0].description;
    assert_eq!(
        (d.visible_bounds_width, d.visible_bounds_height),
        (Some(0.1), Some(50.0))
    );
    let found = document.diagnostics();
    for (member, text) in [
        (
            "visible_bounds_width",
            "visible_bounds_width 0.090000 clamped to 0.100000",
        ),
        (
            "visible_bounds_height",
            "visible_bounds_height 50.500000 clamped to 50.000000",
        ),
    ] {
        expect_at(
            found,
            "geometry/bounds_clamped",
            Severity::Info,
            &format!("minecraft:geometry/0/description/{member}"),
            text,
        );
    }
    assert_eq!(found.len(), 2);
}

/// Absent bounds and texture sizes have their defaults; present ones are given back.
#[test]
fn absent_bounds_and_texture_sizes_have_their_defaults() {
    let (d, findings) = description("");
    assert_eq!(findings, 0);
    assert_eq!(
        (d.visible_bounds_width, d.visible_bounds_height),
        (None, None)
    );
    assert_eq!(
        (d.visible_bounds_width(), d.visible_bounds_height()),
        (1.0, 1.0)
    );
    assert_eq!(d.visible_bounds_offset(), [0.0; 3]);
    assert_eq!((d.texture_width(), d.texture_height()), (64, 64));
    let (d, _) = description(
        r#", "texture_width": 128, "texture_height": 32, "visible_bounds_offset": [0, 1, 0]"#,
    );
    assert_eq!((d.texture_width(), d.texture_height()), (128, 32));
    assert_eq!(d.visible_bounds_offset(), [0.0, 1.0, 0.0]);
}

#[test]
fn a_cube_without_a_pivot_turns_about_its_centre() {
    let cube = r#"{"origin": [-4, 0, -2], "size": [8, 12, 4], "rotation": [0, 0, 45]}"#;
    for version in ["1.16.0", "1.21.0", "1.26.40"] {
        let geometry = first(&cubes(version, cube));
        let cube = &geometry.bones()[0].cubes()[0];
        assert_eq!(cube.pivot, None, "{version}: not written into the file");
        assert_eq!(cube.pivot(), [0.0, 6.0, 0.0], "{version}");
    }
    // The 1.12 fill gives the same point.
    let filled = first(&cubes("1.12.0", cube));
    assert_eq!(filled.bones()[0].cubes()[0].pivot(), [0.0, 6.0, 0.0]);
}

#[test]
fn a_cube_takes_inflate_and_mirror_from_its_bone() {
    let geometry = first(&with_bone(
        "1.16.0",
        r#", "inflate": 0.5, "mirror": true, "cubes": [{"size": [1, 1, 1]}, {"size": [1, 1, 1], "inflate": 2, "mirror": false}]"#,
    ));
    let bone = &geometry.bones()[0];
    let cubes = bone.cubes();
    assert_eq!((cubes[0].inflate(bone), cubes[0].mirror(bone)), (0.5, true));
    assert_eq!(
        (cubes[1].inflate(bone), cubes[1].mirror(bone)),
        (2.0, false)
    );
    let plain = first(&with_bone("1.16.0", r#", "cubes": [{}]"#));
    let bone = &plain.bones()[0];
    assert_eq!((bone.inflate(), bone.mirror()), (0.0, false));
    assert_eq!(bone.cubes()[0].pivot(), [0.0; 3]);
}

#[test]
fn the_absent_members_of_a_texture_mesh_have_their_defaults() {
    let geometry = first(&with_bone(
        "1.16.0",
        r#", "texture_meshes": [{"texture": "t"}, {"texture": "u", "position": [1, 2, 3], "local_pivot": [4, 5, 6], "rotation": [7, 8, 9], "scale": [2, 2, 2], "use_pixel_depth": false}]"#,
    ));
    let meshes = geometry.bones()[0].texture_meshes.clone().unwrap();
    let t = &meshes[0];
    assert_eq!(t.texture, "t");
    assert_eq!((t.position, t.scale, t.use_pixel_depth), (None, None, None));
    assert_eq!(t.position(), [0.0; 3]);
    assert_eq!(t.local_pivot(), [0.0; 3]);
    assert_eq!(t.rotation(), [0.0; 3]);
    assert_eq!(t.scale(), [1.0; 3]);
    assert!(t.use_pixel_depth());
    let u = &meshes[1];
    assert_eq!(u.position(), [1.0, 2.0, 3.0]);
    assert_eq!(u.local_pivot(), [4.0, 5.0, 6.0]);
    assert_eq!(u.rotation(), [7.0, 8.0, 9.0]);
    assert_eq!(u.scale(), [2.0; 3]);
    assert!(!u.use_pixel_depth());
}

/// The game gives an empty name no node (inferred); we keep a bone whose name
/// is empty as any other bone, keyed by its name, with no finding; a second one replaces it as
/// two bones of any one name do.
#[test]
fn a_bone_with_an_empty_name_is_kept_and_keyed() {
    let document = loaded(load(
        r#"{"format_version": "1.16.0", "minecraft:geometry": [{"description": {"identifier": "geometry.x"}, "bones": [
            {"name": "", "inflate": 1}, {"name": "limb", "parent": ""}]}]}"#,
    ));
    assert!(
        document.diagnostics().is_empty(),
        "{:?}",
        crate::common::lines(document.diagnostics())
    );
    let geometry = &document.value().geometries[0];
    let names: Vec<&str> = geometry.bones().iter().map(|b| b.name.as_str()).collect();
    assert_eq!(names, ["", "limb"]);
    assert_eq!(geometry.bone("").and_then(|b| b.inflate), Some(1.0));
    assert_eq!(
        geometry.bone("limb").and_then(|b| b.parent.as_deref()),
        Some(""),
        "a parent of that name is a bone of the geometry"
    );
    // Two of them are one bone, the later one's members standing.
    let document = loaded(load(
        r#"{"format_version": "1.16.0", "minecraft:geometry": [{"description": {"identifier": "geometry.x"}, "bones": [
            {"name": "", "inflate": 1}, {"name": "", "inflate": 2}]}]}"#,
    ));
    expect_at(
        document.diagnostics(),
        "core/duplicate_bone",
        Severity::Info,
        "minecraft:geometry/0/bones/1",
        "two bones collide after lower-casing",
    );
    let geometry = &document.value().geometries[0];
    assert_eq!(geometry.bones().len(), 1);
    assert_eq!(geometry.bone("").and_then(|b| b.inflate), Some(2.0));
}

/// The game turns the armor-offset bones of an old mob into `armor_offset.*` locators when it
/// parses the bones. We do not: in every era the bones stay bones and no locator is made.
#[test]
fn the_armor_offset_bones_of_an_old_geometry_stay_bones() {
    let bones = r#"[{"name": "body"},
        {"name": "leftBootArmorOffset", "parent": "body", "pivot": [1, 2, 3]},
        {"name": "rightbootarmoroffset", "parent": "body", "pivot": [4, 5, 6]}]"#;
    let keyed = |version: &str| {
        format!(r#"{{"format_version": "{version}", "geometry.x": {{"bones": {bones}}}}}"#)
    };
    let listed = |version: &str| {
        format!(
            r#"{{"format_version": "{version}", "minecraft:geometry": [{{"description": {{"identifier": "geometry.x"}}, "bones": {bones}}}]}}"#
        )
    };
    for text in [
        keyed("1.8.0"),
        keyed("1.10.0"),
        listed("1.12.0"),
        listed("1.16.0"),
    ] {
        let document = loaded(load(&text));
        assert_eq!(
            document.diagnostics().at_least(Severity::Warning).count(),
            0,
            "{text}"
        );
        let geometry = &document.value().geometries[0];
        let names: Vec<&str> = geometry.bones().iter().map(|b| b.name.as_str()).collect();
        assert_eq!(
            names,
            ["body", "leftbootarmoroffset", "rightbootarmoroffset"],
            "{text}"
        );
        for bone in geometry.bones() {
            assert!(bone.locators.is_none(), "{text}: {bone:?}");
        }
        assert_eq!(
            geometry.bone("leftbootarmoroffset").and_then(|b| b.pivot),
            Some([1.0, 2.0, 3.0]),
            "{text}"
        );
    }
    // Below 1.8 a bone has no `parent` (it is removed); the offset bones stay bones there too.
    let old = r#"{"geometry.x": {"bones": [{"name": "body"}, {"name": "leftbootarmoroffset", "pivot": [1, 2, 3]}]}}"#;
    let document = loaded(load(old));
    let geometry = &document.value().geometries[0];
    assert_eq!(geometry.bones().len(), 2);
    assert!(geometry.bones().iter().all(|b| b.locators.is_none()));
}

/// The file reader refuses a keyed file of 1.12.0, as the game's file schema would.
#[test]
fn the_file_reader_refuses_a_keyed_file_of_1_12_0() {
    fails_schema(
        load_file(&piece_path(), KEYED_PIECE.as_bytes(), &rp()),
        "core/required_child",
        "",
        "Required child minecraft:geometry not found",
    );
}

/// A keyed file below 1.12.0 reads the same through the file reader and the keyed reader.
#[test]
fn a_keyed_file_below_1_12_0_reads_the_same_through_both_readers() {
    let older = KEYED_PIECE.replace("1.12.0", "1.8.0");
    let through_file = loaded(load_file(&piece_path(), older.as_bytes(), &rp()));
    let through_keyed = loaded(load_keyed_file(&piece_path(), older.as_bytes(), &rp()));
    assert_eq!(through_file.value(), through_keyed.value());
}

/// A file of the newest layout has no keyed model: its `minecraft:geometry` is no model of the
/// keyed reader.
#[test]
fn the_keyed_reader_refuses_a_file_of_the_newest_layout() {
    let modern = r#"{ "format_version": "1.12.0", "minecraft:geometry": [ { "description": { "identifier": "geometry.x" } } ] }"#;
    fails_schema(
        load_keyed_file(&piece_path(), modern.as_bytes(), &rp()),
        "core/required_child",
        "",
        r"Required child geometry\.[a-zA-Z0-9_.'-:]+ not found",
    );
}
