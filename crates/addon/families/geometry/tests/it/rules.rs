//! The findings of a geometry file read on its own, as the content log prints them: where they
//! are, the identifier rules, the item display transform ranges, `uv_rotation`, the poly mesh
//! counts and indices, the bones and their parents, and the values read in another form than
//! written.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_geometry::CubeUv;

use bedrock_addon_test_support::assert_located;

use crate::common::{
    DID_NOT_VALIDATE, base_game, clean, count, expect, expect_at, geometry, load, load_at, loaded,
    north_rotation, north_rotation_file, poly_index_findings, rejected, rp, transforms, with_bone,
};

const PATH: &str = "models/entity/x.json";

#[test]
fn every_finding_of_a_file_read_alone_carries_its_file_and_pack() {
    let document = loaded(load(&with_bone("1.12.0", r#", "unknown_member": 1"#)));
    assert_located(document.diagnostics().iter(), PATH);
    assert_located(rejected(load("{")).iter(), PATH);
}

#[test]
fn a_namespaced_identifier_fails_the_file_with_the_text_of_its_pack_and_place() {
    let text = r#"{"format_version": "1.21.0", "minecraft:geometry": [
        {"description": {"identifier": "geometry.ok"}},
        {"description": {"identifier": "demo:geometry.x"}},
        {"description": {"identifier": "geometry.after"}}]}"#;
    let d = rejected(load(text));
    expect_at(
        &d,
        "geometry/no_namespace_custom",
        Severity::Error,
        "minecraft:geometry/1/description/identifier",
        "Error: namespaces are not supported for custom geometry: identifier: demo:geometry.x",
    );
    assert_eq!(d.len(), 1, "the file validated: no \"didn't validate\"");
    // A base-game pack's entity geometry gets the other text; `models/mobs.json` too.
    for path in ["models/entity/x.json", "models/mobs.json"] {
        let d = rejected(load_at(path, text, &base_game()));
        expect(
            &d,
            "geometry/no_namespace_internal",
            Severity::Error,
            "Error: namespaces are not supported for internal entity geometry: identifier: demo:geometry.x",
        );
    }
    // A custom pack's block geometry is custom geometry.
    let d = rejected(load_at("models/blocks/x.json", text, &rp()));
    expect(
        &d,
        "geometry/no_namespace_custom",
        Severity::Error,
        "Error: namespaces are not supported for custom geometry: identifier: demo:geometry.x",
    );
}

#[test]
fn a_base_game_block_geometry_below_1_19_30_fails_the_file() {
    let file = |version: &str| geometry(version, "minecraft:geometry.x", "");
    let d = rejected(load_at(
        "models/blocks/x.json",
        &file("1.16.0"),
        &base_game(),
    ));
    expect_at(
        &d,
        "geometry/internal_blocks_floor",
        Severity::Error,
        "format_version",
        "Internal blocks are required to use geometry version >= 1.19.30",
    );
    assert_eq!(d.len(), 1);
    expect_at(
        &rejected(load_at(
            "models/blocks/x.json",
            &file("1.19.29"),
            &base_game(),
        )),
        "geometry/internal_blocks_floor",
        Severity::Error,
        "format_version",
        "Internal blocks are required to use geometry version >= 1.19.30",
    );
    loaded(load_at(
        "models/blocks/x.json",
        &file("1.19.30"),
        &base_game(),
    ));
    // Neither a custom pack's blocks nor the base game's entities have the floor.
    loaded(load_at(
        "models/blocks/x.json",
        &geometry("1.16.0", "geometry.x", ""),
        &rp(),
    ));
    loaded(load_at(
        "models/entity/x.json",
        &geometry("1.16.0", "geometry.x", ""),
        &base_game(),
    ));
    loaded(load_at(
        "models/blocks/sub/x.json",
        &file("1.21.0"),
        &base_game(),
    ));
}

#[test]
fn a_base_game_block_geometry_needs_the_minecraft_namespace() {
    let at = "models/blocks/x.json";
    for identifier in ["geometry.x", "demo:geometry.x", "minecraft:pig"] {
        let d = rejected(load_at(
            at,
            &geometry("1.21.0", identifier, ""),
            &base_game(),
        ));
        if identifier == "minecraft:pig" {
            // The schema's validator refuses it first: no geometry name in it.
            expect_at(
                &d,
                "core/invalid_value",
                Severity::Error,
                "minecraft:geometry/0/description/identifier",
                "invalid value",
            );
            expect(
                &d,
                "geometry/did_not_validate",
                Severity::Error,
                DID_NOT_VALIDATE,
            );
            continue;
        }
        expect(
            &d,
            "geometry/needs_minecraft_namespace",
            Severity::Error,
            &format!(
                "Error: Internal block geometries required the minecraft namespace: {identifier}"
            ),
        );
    }
    let document = loaded(load_at(
        at,
        &geometry("1.21.0", "minecraft:geometry.x", ""),
        &base_game(),
    ));
    clean(document.diagnostics());
}

#[test]
fn a_transform_vector_out_of_its_range_is_an_error_and_not_applied() {
    let document = loaded(load(&transforms(
        "1.21.0",
        r#"{"gui": {"scale": [5, 1, 1], "translation": [0, 90, 0], "rotation_pivot": [0, 0, 100], "rotation": [10, 20, 30]},
            "head": {"scale_pivot": [-81, 0, 0], "rotation": [0, 0, 361]}}"#,
    )));
    let d = document.diagnostics();
    let at = "minecraft:geometry/0/item_display_transforms";
    for (member, text) in [
        (
            "gui/scale",
            "\"item_display_transform\" - scale (5.000000, 1.000000, 1.000000) is out of bounds. Allowed range: (0, 0, 0) to (4, 4, 4).",
        ),
        (
            "gui/translation",
            "\"item_display_transform\" - translation (0.000000, 90.000000, 0.000000) is out of bounds. Allowed range: (-80, -80, -80) to (80, 80, 80).",
        ),
        (
            "gui/rotation_pivot",
            "\"item_display_transform\" - pivot (0.000000, 0.000000, 100.000000) is out of bounds. Allowed range: (-80, -80, -80) to (80, 80, 80).",
        ),
        (
            "head/scale_pivot",
            "\"item_display_transform\" - pivot (-81.000000, 0.000000, 0.000000) is out of bounds. Allowed range: (-80, -80, -80) to (80, 80, 80).",
        ),
        (
            "head/rotation",
            "\"item_display_transform\" - rotation (0.000000, 0.000000, 361.000000) is out of bounds. Allowed range: (-360, -360, -360) to (360, 360, 360).",
        ),
    ] {
        expect_at(
            d,
            "geometry/transform_out_of_bounds",
            Severity::Error,
            &format!("{at}/{member}"),
            text,
        );
    }
    assert_eq!(
        count(d, "geometry/transform_out_of_bounds", Severity::Error),
        5
    );
    let t = document.value().geometries[0]
        .item_display_transforms
        .clone()
        .unwrap();
    let gui = t.gui.unwrap();
    assert_eq!(
        (gui.scale, gui.translation, gui.rotation_pivot),
        (None, None, None)
    );
    assert_eq!(gui.rotation, Some([10.0, 20.0, 30.0]));
}

#[test]
fn a_transform_vector_on_the_edge_of_its_range_is_applied() {
    let edges = r#"{"gui": {"translation": [-80, 80, 0], "rotation": [-360, 360, 0], "scale": [0, 4, 2], "rotation_pivot": [-80, 80, 0], "scale_pivot": [80, -80, 0]}}"#;
    let document = loaded(load(&transforms("1.21.0", edges)));
    clean(document.diagnostics());
    for (member, vector) in [
        ("translation", "[-80.001, 0, 0]"),
        ("translation", "[0, 80.001, 0]"),
        ("rotation", "[-360.001, 0, 0]"),
        ("rotation", "[0, 0, 360.001]"),
        ("scale", "[-0.001, 1, 1]"),
        ("scale", "[1, 4.001, 1]"),
        ("rotation_pivot", "[0, 0, -80.001]"),
        ("scale_pivot", "[80.001, 0, 0]"),
    ] {
        let text = transforms("1.21.0", &format!(r#"{{"gui": {{"{member}": {vector}}}}}"#));
        let document = loaded(load(&text));
        assert_eq!(
            count(
                document.diagnostics(),
                "geometry/transform_out_of_bounds",
                Severity::Error
            ),
            1,
            "{member} {vector}"
        );
    }
}

/// A `uv_rotation` other than 0, 90, 180 or 270 is refused with vanilla's text and not read;
/// those four are read, and a zero written with a sign is the zero it is (the JSON library
/// reads `-0` as the int 0).
#[test]
fn a_uv_rotation_other_than_a_quarter_turn_is_an_error() {
    for (rotation, shown) in [
        ("45", "45"),
        ("90.5", "90.5"),
        ("\"90\"", "\"90\""),
        ("-90", "-90"),
        ("360", "360"),
    ] {
        let (read, d) = north_rotation(&north_rotation_file("1.21.0", rotation));
        assert_eq!(read, None, "{rotation}");
        expect_at(
            &d,
            "geometry/invalid_uv_rotation",
            Severity::Error,
            "minecraft:geometry/0/bones/0/cubes/0/uv/north/uv_rotation",
            &format!("Invalid uv rotation value '{shown}', valid values are 0, 90, 180 and 270"),
        );
    }
    for turn in [0_i32, 90, 180, 270] {
        let (read, d) = north_rotation(&north_rotation_file("1.21.0", &turn.to_string()));
        assert_eq!(read, Some(turn));
        clean(&d);
    }
    let (read, d) = north_rotation(&north_rotation_file("1.21.0", "-0"));
    assert_eq!(read, Some(0_i32));
    clean(&d);
}

#[test]
fn a_poly_mesh_whose_counts_do_not_fit_its_polys_is_an_error() {
    const AT: &str = "minecraft:geometry/0/bones/0/poly_mesh";

    let mesh = |positions: usize, normals: usize, uvs: usize, polys: &str| {
        let list = |n: usize, item: &str| vec![item; n].join(", ");
        with_bone(
            "1.16.0",
            &format!(
                r#", "poly_mesh": {{"positions": [{}], "normals": [{}], "uvs": [{}], "polys": "{polys}"}}"#,
                list(positions, "[0, 0, 0]"),
                list(normals, "[0, 1, 0]"),
                list(uvs, "[0, 0]")
            ),
        )
    };
    let warnings = |text: &str| {
        let document = loaded(load(text));
        document
            .diagnostics()
            .at_least(Severity::Warning)
            .map(|f| {
                format!(
                    "{:?} {} {} {}",
                    f.severity,
                    f.code.id(),
                    f.location.json_path,
                    f.code
                )
            })
            .collect::<Vec<_>>()
    };
    // The game's content-log errors at the mesh, kept as errors.
    assert_eq!(
        warnings(&mesh(4, 4, 4, "tri_list")),
        [format!(
            "Error geometry/not_triangles {AT} \"polys\" specifies \"tri_list\" but positions[] isn't a multiple of three?"
        )]
    );
    assert_eq!(
        warnings(&mesh(6, 6, 6, "quad_list")),
        [format!(
            "Error geometry/not_quads {AT} \"polys\" specifies \"quad_list\" but positions[] isn't a multiple of four?"
        )]
    );
    assert_eq!(
        warnings(&mesh(3, 2, 3, "tri_list")),
        [format!(
            "Error geometry/no_polys_section {AT} No 'polys' section, and the number of positions, normals, and UVs aren't equal (3, 2, 3 resp)"
        )]
    );
    assert_eq!(
        warnings(&mesh(4, 4, 3, "quad_list")),
        [format!(
            "Error geometry/no_polys_section {AT} No 'polys' section, and the number of positions, normals, and UVs aren't equal (4, 4, 3 resp)"
        )]
    );
    assert!(warnings(&mesh(3, 3, 3, "tri_list")).is_empty());
    assert!(warnings(&mesh(8, 8, 8, "quad_list")).is_empty());
    // An indexed mesh has no count rule.
    let indexed = with_bone(
        "1.16.0",
        r#", "poly_mesh": {"positions": [[0, 0, 0]], "polys": [[[0, 0, 0], [0, 0, 0], [0, 0, 0]]]}"#,
    );
    assert!(warnings(&indexed).is_empty());
}

/// An index of a `poly_mesh` polygon is read as
/// vanilla's unsigned conversion reads a float and written as that integer. A fraction that goes is noted (the
/// game's own reading); an index below zero or beyond 32 bits, bounded by this library, is
/// noted too. Both are informations at the element. A whole index says nothing.
#[test]
fn a_poly_mesh_index_that_is_not_written_as_given_is_noted_at_the_element() {
    let told = |text: &str| -> Vec<String> {
        loaded(load(text))
            .diagnostics()
            .iter()
            .filter(|f| f.location.json_path.to_string().contains("/polys/"))
            .map(|f| {
                let at = f.location.json_path.to_string();
                let at = at
                    .rsplit_once("/polys/")
                    .map_or("", |(_, at)| at)
                    .to_owned();
                format!("{} {:?} {at}", f.code.id(), f.severity)
            })
            .collect()
    };
    let mesh = |polys: &str| {
        format!(
            r#", "poly_mesh": {{"positions": [[0, 0, 0], [1, 0, 0], [0, 1, 0]], "polys": {polys}}}"#
        )
    };
    assert_eq!(
        told(&with_bone(
            "1.12.0",
            &mesh("[[[0, 0, 0], [1.5, -2, 4294967296000], [2, 0, 0]]]")
        )),
        [
            "geometry/index_not_whole Info 0/1/0",
            "geometry/index_not_whole Info 0/1/1",
            "geometry/index_not_whole Info 0/1/2",
        ],
        "an index that is not written as given is not told"
    );
    assert_eq!(
        told(&format!(
            r#"{{"format_version": "1.8.0", "geometry.x": {{"bones": [{{"name": "b"{}}}]}}}}"#,
            mesh("[[[0, 0, 0], [1.5, 1, 0], [2, 0, 0]]]")
        )),
        ["geometry/index_not_whole Info 0/1/0"]
    );
    assert!(
        told(&with_bone(
            "1.12.0",
            &mesh("[[[0, 0, 0], [1, 0, 0], [2.0, 0, 0]]]")
        ))
        .is_empty()
    );
}

/// A number beyond `f32` as an index is told once at
/// its element, not by the float read and again by the index.
#[test]
fn a_poly_mesh_index_beyond_f32_is_noted_once() {
    let (told, _) = poly_index_findings("[[[0, 0, 0], [1, 0, 0], [2, 0, 1e39]]]");
    assert_eq!(told, ["geometry/index_not_whole Info 0/2/2"]);
}

#[test]
fn bones_whose_names_differ_in_case_are_one_bone_and_the_later_wins() {
    let text = r#"{"format_version": "1.16.0", "minecraft:geometry": [{"description": {"identifier": "geometry.x"}, "bones": [
        {"name": "Head", "inflate": 1}, {"name": "Tail", "parent": "HEAD"}, {"name": "head", "inflate": 2}]}]}"#;
    let document = loaded(load(text));
    let d = document.diagnostics();
    expect_at(
        d,
        "core/duplicate_bone",
        Severity::Info,
        "minecraft:geometry/0/bones/2",
        "two bones collide after lower-casing",
    );
    // The game merges silently; we note it as an information: nothing reaches the warning
    // channel.
    assert_eq!(d.at_least(Severity::Warning).count(), 0);
    let geometry = &document.value().geometries[0];
    let names: Vec<&str> = geometry.bones().iter().map(|b| b.name.as_str()).collect();
    assert_eq!(
        names,
        ["head", "tail"],
        "one bone, at the first one's place"
    );
    assert_eq!(
        geometry.bone("HEAD").unwrap().inflate,
        Some(2.0),
        "the later one wins"
    );
    assert_eq!(
        geometry.bone("tail").unwrap().parent.as_deref(),
        Some("head")
    );
}

/// Two bones of one name are one bone, noted at the later one. The game merges them without a
/// word.
#[test]
fn two_bones_of_one_name_are_noted() {
    let document = loaded(load(
        r#"{"format_version": "1.12.0", "minecraft:geometry": [{"description": {"identifier": "geometry.x"}, "bones": [{"name": "a"}, {"name": "A"}]}]}"#,
    ));
    assert_eq!(
        count(
            document.diagnostics(),
            "core/duplicate_bone",
            Severity::Info
        ),
        1
    );
    assert_eq!(document.value().geometries[0].bones().len(), 1);
    // The finding is at the later bone and has the code's own text: `DuplicateBone` carries
    // no text of the family, so the game's "bone '%s' is defined more than once in geometry
    // '%s'" is not what is printed.
    expect_at(
        document.diagnostics(),
        "core/duplicate_bone",
        Severity::Info,
        "minecraft:geometry/0/bones/1",
        "two bones collide after lower-casing",
    );
    // The bone that is replaced is noted where it is, so that what it held is known to be
    // gone (INFO, the game merges without a word).
    expect_at(
        document.diagnostics(),
        "core/dropped_field",
        Severity::Info,
        "minecraft:geometry/0/bones/0",
        "field dropped",
    );
}

/// A one-geometry 1.16.0 file of the bones `bones` (JSON array elements).
fn with_bones(bones: &str) -> String {
    format!(
        r#"{{"format_version": "1.16.0", "minecraft:geometry": [{{"description": {{"identifier": "geometry.x"}}, "bones": [{bones}]}}]}}"#
    )
}

/// A bone parent that is no bone of the geometry is noted at the parent.
#[test]
fn a_bone_parent_that_is_no_bone_is_noted_at_the_parent() {
    let document = loaded(load(&with_bones(
        r#"{"name": "a", "parent": "ghost"}, {"name": "b", "parent": "a"}, {"name": "c"}"#,
    )));
    let d = document.diagnostics();
    expect_at(
        d,
        "geometry/bone_parent_missing",
        Severity::Info,
        "minecraft:geometry/0/bones/0/parent",
        "bone 'a' has parent 'ghost', which is not a bone of geometry 'geometry.x'",
    );
    assert_eq!(d.len(), 1);
}

/// A bone that is its own parent has vanilla's text.
#[test]
fn a_bone_that_is_its_own_parent_is_noted_with_vanilla_s_text() {
    let document = loaded(load(&with_bones(r#"{"name": "a", "parent": "A"}"#)));
    expect_at(
        document.diagnostics(),
        "geometry/parent_is_self",
        Severity::Info,
        "minecraft:geometry/0/bones/0/parent",
        "Error: parenting model part to itself!",
    );
}

/// The members of a longer cycle of bone parents are noted; a bone hanging on the cycle is not.
#[test]
fn the_bones_of_a_cycle_of_parents_are_noted_and_a_bone_hanging_on_it_is_not() {
    let document = loaded(load(&with_bones(
        r#"{"name": "a", "parent": "c"}, {"name": "b", "parent": "a"}, {"name": "c", "parent": "b"},
           {"name": "leaf", "parent": "a"}, {"name": "root"}, {"name": "child", "parent": "root"}"#,
    )));
    let d = document.diagnostics();
    assert_eq!(count(d, "core/reference_cycle", Severity::Info), 3);
    assert_eq!(d.len(), 3);
    for index in 0..3 {
        assert!(d.iter().any(|f| f.location.json_path.to_string()
            == format!("minecraft:geometry/0/bones/{index}/parent")));
    }
}

/// A bone parent that is no bone is noted and kept. The game says nothing of it.
#[test]
fn a_bone_parent_that_is_no_bone_is_kept() {
    let document = loaded(load(&with_bone("1.12.0", r#", "parent": "ghost""#)));
    assert_eq!(
        count(
            document.diagnostics(),
            "geometry/bone_parent_missing",
            Severity::Info
        ),
        1
    );
    assert_eq!(
        document.value().geometries[0].bones()[0].parent.as_deref(),
        Some("ghost"),
        "the reference is kept"
    );
}

/// A legacy child's bones may hang on a bone of the geometry it inherits from, which only the
/// stack knows: read on its own, the file says nothing of them.
#[test]
fn the_bone_parents_of_a_legacy_child_are_not_judged_by_its_file_alone() {
    let child = r#"{"format_version": "1.8.0", "geometry.witch:geometry.villager": {"bones": [
        {"name": "nose", "parent": "head"}, {"name": "hat", "parent": "nose"}, {"name": "wart", "parent": "chin"}]}}"#;
    let alone = loaded(load(child));
    clean(alone.diagnostics());
}

/// A legacy geometry without a parent is judged by its file.
#[test]
fn the_bone_parents_of_a_legacy_geometry_without_a_parent_are_judged_by_its_file() {
    let orphan = r#"{"format_version": "1.8.0", "geometry.orphan": {"bones": [{"name": "nose", "parent": "head"}]}}"#;
    let alone = loaded(load(orphan));
    assert_eq!(
        count(
            alone.diagnostics(),
            "geometry/bone_parent_missing",
            Severity::Info
        ),
        1
    );
}

/// The game lower-cases a bone's `name` and
/// `parent`, and the geometry is held and written so. A name the file has in another case is
/// noted at the member; a name in lower case says nothing.
#[test]
fn a_bone_name_or_parent_the_lower_casing_changes_is_noted() {
    let noted = |text: &str| -> Vec<String> {
        let document = loaded(load(text));
        let written = document.to_json().expect("the geometry writes");
        assert!(
            written.contains(r#""name": "head""#) && !written.contains("Head"),
            "{written}"
        );
        document
            .diagnostics()
            .iter()
            .filter(|f| f.code.id() == "geometry/bone_lower_cased")
            .map(|f| format!("{:?} {}: {}", f.severity, f.location.json_path, f.code))
            .collect()
    };
    let bones = r#""bones": [{"name": "Body", "pivot": [0, 0, 0]}, {"name": "Head", "parent": "Body", "pivot": [0, 1, 0]}, {"name": "tail", "parent": "body"}]"#;
    assert_eq!(
        noted(&format!(
            r#"{{"format_version": "1.12.0", "minecraft:geometry": [{{"description": {{"identifier": "geometry.x", "texture_width": 64, "texture_height": 64}}, {bones}}}]}}"#
        )),
        [
            "Info minecraft:geometry/0/bones/0/name: bone name 'Body' is read as 'body'",
            "Info minecraft:geometry/0/bones/1/name: bone name 'Head' is read as 'head'",
            "Info minecraft:geometry/0/bones/1/parent: bone parent 'Body' is read as 'body'",
        ],
        "a bone name in another case is not told (1.12.0)"
    );
    assert_eq!(
        noted(&format!(
            r#"{{"format_version": "1.8.0", "geometry.x": {{"texturewidth": 64, "textureheight": 32, {bones}}}}}"#
        )),
        [
            "Info geometry.x/bones/0/name: bone name 'Body' is read as 'body'",
            "Info geometry.x/bones/1/name: bone name 'Head' is read as 'head'",
            "Info geometry.x/bones/1/parent: bone parent 'Body' is read as 'body'",
        ],
        "a bone name in another case is not told (1.8.0)"
    );
    assert!(
        noted(
            r#"{"format_version": "1.12.0", "minecraft:geometry": [{"description": {"identifier": "geometry.x"}, "bones": [{"name": "body"}, {"name": "head", "parent": "body"}]}]}"#
        )
        .is_empty()
    );
}

/// A file below 1.12 has its geometries as members of the root, and what
/// `Geometry::parse` makes of a member is told at the member as the file has it.
#[test]
fn a_value_of_a_keyed_file_read_in_another_form_is_noted_at_its_member() {
    let text = r#"{"format_version": "1.8.0", "geometry.x:geometry.p": {"visible_bounds_width": 80,
        "bones": [{"name": "body", "cubes": [{"origin": [0, 0, 0], "size": [1, 1, 1], "uv": [2, 3.5]}]}]},
        "geometry.a": {"visible_bounds_height": 0, "bones": [{"name": "b"}, {"name": "B"}]}}"#;
    let document = loaded(load(text));
    let d = document.diagnostics();
    expect_at(
        d,
        "geometry/uv_truncated",
        Severity::Info,
        "geometry.x:geometry.p/bones/0/cubes/0/uv/1",
        "box uv 3.5 is read as the whole number 3",
    );
    expect_at(
        d,
        "geometry/bounds_clamped",
        Severity::Info,
        "geometry.x:geometry.p/visible_bounds_width",
        "visible_bounds_width 80.000000 clamped to 50.000000",
    );
    expect_at(
        d,
        "geometry/bounds_clamped",
        Severity::Info,
        "geometry.a/visible_bounds_height",
        "visible_bounds_height 0.000000 clamped to 0.100000",
    );
    // The second bone of a name is noted where the file has it.
    expect_at(
        d,
        "core/duplicate_bone",
        Severity::Info,
        "geometry.a/bones/1",
        "two bones collide after lower-casing",
    );
    // The bone it replaces is noted where the file has it.
    expect_at(
        d,
        "core/dropped_field",
        Severity::Info,
        "geometry.a/bones/0",
        "field dropped",
    );
    // And the name `B` it is one bone with `b` by.
    expect_at(
        d,
        "geometry/bone_lower_cased",
        Severity::Info,
        "geometry.a/bones/1/name",
        "bone name 'B' is read as 'b'",
    );
    assert_eq!(d.len(), 6);
    let x = document
        .value()
        .geometries
        .iter()
        .find(|g| g.description.identifier == "geometry.x")
        .expect("geometry.x");
    assert_eq!(x.description.visible_bounds_width, Some(50.0));
    assert_eq!(x.bones()[0].cubes()[0].uv, Some(CubeUv::Box([2.0, 3.0])));
}

#[test]
fn clamped_bounds_and_truncated_box_uvs_are_noted_at_their_member() {
    let text = r#"{"format_version": "1.21.0", "minecraft:geometry": [{
        "description": {"identifier": "geometry.x", "visible_bounds_width": 0, "visible_bounds_height": 80},
        "bones": [{"name": "body", "cubes": [{"uv": [0.5, 3.7]}, {"uv": [-1.5, 2]}, {"uv": {"north": {"uv": [0.5, 3.7]}}}]}]}]}"#;
    let document = loaded(load(text));
    let d = document.diagnostics();
    expect_at(
        d,
        "geometry/bounds_clamped",
        Severity::Info,
        "minecraft:geometry/0/description/visible_bounds_width",
        "visible_bounds_width 0.000000 clamped to 0.100000",
    );
    expect_at(
        d,
        "geometry/bounds_clamped",
        Severity::Info,
        "minecraft:geometry/0/description/visible_bounds_height",
        "visible_bounds_height 80.000000 clamped to 50.000000",
    );
    // A box `uv` component with a fraction is told where it stands.
    for (at, message) in [
        ("0/uv/0", "box uv 0.5 is read as the whole number 0"),
        ("0/uv/1", "box uv 3.7 is read as the whole number 3"),
        ("1/uv/0", "box uv -1.5 is read as the whole number -1"),
    ] {
        expect_at(
            d,
            "geometry/uv_truncated",
            Severity::Info,
            &format!("minecraft:geometry/0/bones/0/cubes/{at}"),
            message,
        );
    }
    assert_eq!(d.len(), 5);
    let geometry = &document.value().geometries[0];
    assert_eq!(geometry.description.visible_bounds_width, Some(0.1));
    assert_eq!(geometry.description.visible_bounds_height, Some(50.0));
    let cubes = geometry.bones()[0].cubes();
    assert_eq!(cubes[0].uv, Some(CubeUv::Box([0.0, 3.0])));
    assert_eq!(cubes[1].uv, Some(CubeUv::Box([-1.0, 2.0])), "towards zero");
    let Some(CubeUv::Faces(faces)) = &cubes[2].uv else {
        panic!("not the face form");
    };
    assert_eq!(
        faces.north.as_ref().unwrap().uv,
        [0.5, 3.7],
        "a face is read as floats"
    );
}

/// A clamped bound is noted. The game clamps it without a word.
#[test]
fn a_clamped_bound_is_its_only_finding() {
    let document = loaded(load(
        r#"{"format_version": "1.12.0", "minecraft:geometry": [{"description": {"identifier": "geometry.x", "visible_bounds_width": 51}}]}"#,
    ));
    expect_at(
        document.diagnostics(),
        "geometry/bounds_clamped",
        Severity::Info,
        "minecraft:geometry/0/description/visible_bounds_width",
        "visible_bounds_width 51.000000 clamped to 50.000000",
    );
    assert_eq!(document.diagnostics().len(), 1);
}
