//! Writing a geometry file back: round trips, the shape and version a file is written in, the
//! members a shape cannot hold, the written text pinned in `it/written.pins` (what
//! `to_json` writes for every fixture that loads and for probes of each member of the newest
//! shape and of the two older ones, `bedrock_addon_test_support::written_pins`), and generated
//! legacy files checked against a property.

use bedrock_addon_core::document::{Content, Placed};
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_geometry::history::GeometryHistory;
use bedrock_addon_family_geometry::{Bone, Cube, Geometry, GeometryFile, Locator, TextureMesh};
use bedrock_addon_json::{EncodeError, Unrepresentable};
use bedrock_addon_test_support::json::strict as json;
use bedrock_addon_test_support::written_pins::{
    assert_as_pinned, fixtures_below, parse, render, written,
};

use crate::common::{
    EVERY_NEWEST_MEMBER, base_game, clean, count, cubes, load, load_at, loaded, loaded_and_written,
    poly_index_findings, round_trip, rp, vanilla_current_files, vanilla_files, with_bone,
};
use crate::generate::{Random, legacy_file};

const PATH: &str = "models/entity/x.json";

/// Files that reach each member: a geometry of every newest member, floats whole, real and
/// signed zero, the legacy side-cars, and the two shapes older than 1.12.0.
const PROBES: &[&str] = &[
    r#"{"format_version": "1.21.0", "debug": true, "minecraft:geometry": [{"description": {"identifier": "geometry.a", "visible_bounds_width": 2, "visible_bounds_height": 1.5, "visible_bounds_offset": [0, 0.25, -0.0], "texture_width": 64, "texture_height": 32}, "cape": "geometry.cape", "item_display_transforms": {"gui": {"translation": [1, 2, 3], "rotation": [0, 90, 0], "scale": [0.5, 0.5, 0.5], "rotation_pivot": [0, 0, 0], "scale_pivot": [1, 1, 1], "fit_to_frame": true}}, "bones": [{"name": "body", "parent": "root", "pivot": [0, 24, 0], "rotation": [0.1, 0, 0], "mirror": true, "inflate": 0.5, "debug": false, "render_group_id": 1, "binding": "q.item_slot_to_bone_name('main_hand')", "cubes": [{"origin": [-4, 12, -2], "size": [8, 12, 4], "rotation": [0, 0, 1], "pivot": [0, 0, 0], "inflate": 0.25, "mirror": false, "uv": [16, 16]}, {"origin": [0, 0, 0], "size": [1, 1, 1], "uv": {"north": {"uv": [0, 0], "uv_size": [1, 1], "uv_rotation": 90, "material_instance": "m"}, "down": {"uv": [1.5, 2]}}}], "locators": {"a": [0, 1, 2], "b": {"offset": [1, 2, 3], "rotation": [0, 0, 0], "ignore_inherited_scale": true}}, "poly_mesh": {"normalized_uvs": true, "positions": [[0, 0, 0]], "normals": [[0, 1, 0]], "uvs": [[0, 1]], "polys": [[[0, 0, 0], [0, 0, 0], [0, 0, 0]]]}, "texture_meshes": [{"texture": "t", "position": [0, 0, 0], "local_pivot": [1, 1, 1], "rotation": [0, 0, 0], "scale": [1, 1, 1], "use_pixel_depth": true}]}]}]}"#,
    r#"{"format_version": "1.12.0", "minecraft:geometry": [{"description": {"identifier": "geometry.b"}, "bones": [{"name": "b", "poly_mesh": {"polys": "quad_list"}}]}]}"#,
    r#"{"format_version": "1.8.0", "geometry.old": {"texturewidth": 64, "textureheight": 64, "visible_bounds_width": 1, "bones": [{"name": "body", "reset": true, "neverRender": false, "pivot": [0, 24, 0], "bind_pose_rotation": [0, 0, 0], "cubes": [{"origin": [0, 0, 0], "size": [1, 2, 3], "uv": [0, 0], "inflate": 0.5}], "locators": {"l": [1, 2, 3]}}]}}"#,
    r#"{"format_version": "1.6.0", "geometry.older:geometry.parent": {"texturewidth": 16, "bones": [{"name": "a", "mirror": "yes", "cubes": [null, {"origin": [0, 0, 0], "size": [1, 1, 1]}]}]}}"#,
];

#[test]
fn the_geometry_file_is_written_as_pinned() {
    let mut cases: Vec<(String, String)> = Vec::new();
    // The family's fixtures, with its pack fragment of `bedrock_addon`'s determinism stack.
    for (name, text) in fixtures_below(env!("CARGO_MANIFEST_DIR"), "", ".json") {
        if parse::<GeometryFile>(PATH, &text).is_ok() {
            cases.push((name, written::<GeometryFile>(PATH, &text)));
        }
    }
    for probe in PROBES {
        cases.push(((*probe).to_owned(), written::<GeometryFile>(PATH, probe)));
    }
    assert_as_pinned(
        env!("CARGO_MANIFEST_DIR"),
        "it/written.pins",
        &render(&cases),
    );
}

/// A file of every member of the newest schema is written as it was read: nothing added,
/// nothing lost.
#[test]
fn every_member_of_the_newest_schema_round_trips_as_written() {
    let document = loaded(load(EVERY_NEWEST_MEMBER));
    let written = round_trip(&document);
    assert_eq!(
        json(&written),
        json(EVERY_NEWEST_MEMBER),
        "nothing added, nothing lost"
    );
}

/// Every vanilla file of the fixtures writes text that reads back from the base-game pack to the
/// same geometries without a finding, and writes it again unchanged.
#[test]
fn the_vanilla_files_round_trip() {
    for file in vanilla_files().into_iter().chain(vanilla_current_files()) {
        let name = file.name;
        let document = loaded(load_at(file.path, &file.text, &base_game()));
        let written = document.to_json().unwrap();
        let again = loaded(load_at(file.path, &written, &base_game()));
        clean(again.diagnostics());
        assert_eq!(
            again.value().geometries,
            document.value().geometries,
            "{name}"
        );
        assert_eq!(again.to_json().unwrap(), written, "{name}");
    }
}

/// A file parsed as written is the struct of its version and writes that version's shape.
#[test]
fn a_file_parsed_as_written_writes_the_shape_of_its_version() {
    let text = r#"{"format_version": "1.8.0", "geometry.pig:geometry.quadruped": {"texturewidth": 64, "bones": [{"name": "body", "neverRender": true}]}}"#;
    let document = loaded(GeometryFile::parse_as_written(
        &PackPath::from_static("models/entity/x.json"),
        text.as_bytes(),
        &rp(),
    ));
    assert!(matches!(document.value(), GeometryHistory::V1_8_0(_)));
    assert_eq!(
        json(&document.to_json().unwrap()),
        json(text),
        "the 1.8 shape is written back"
    );
}

#[test]
fn an_upgraded_file_without_legacy_members_round_trips_through_the_newest_shape() {
    let old = r#"{"format_version": "1.8.0", "geometry.pig": {"texturewidth": 64, "textureheight": 32,
        "bones": [{"name": "Body", "pivot": [0, 13, 2], "cubes": [{"origin": [-5, 7, -5], "size": [10, 16, 8], "uv": [28, 8]}], "locators": {"lead": [0, 14, -6]}}]}}"#;
    let document = loaded(load(old));
    clean(document.diagnostics());
    let written = round_trip(&document);
    assert_eq!(
        json(&written),
        json(
            r#"{"format_version": "1.26.40", "minecraft:geometry": [{"description": {"identifier": "geometry.pig", "texture_width": 64, "texture_height": 32},
                "bones": [{"name": "body", "pivot": [0, 13, 2], "cubes": [{"origin": [-5, 7, -5], "size": [10, 16, 8], "pivot": [0, 15, -1], "uv": [28, 8]}], "locators": {"lead": [0, 14, -6]}}]}]}"#
        )
    );
}

/// A file whose geometries carry legacy members is written in
/// the shape and at the version it was read in, and reads back equal.
#[test]
fn a_file_with_legacy_members_is_written_in_the_shape_it_was_read_in() {
    let cases = [
        // Older than 1.8: `preserve_model_pose`, a legacy parent, `neverRender`, `reset`, an
        // object locator.
        r#"{"format_version": "1.1.0", "debug": true,
            "geometry.humanoid": {"texturewidth": 64, "textureheight": 32, "visible_bounds_width": 2, "bones": [{"name": "body", "pivot": [0, 24, 0], "cubes": [{"origin": [-4, 12, -2], "size": [8, 12, 4], "uv": [16, 16], "inflate": 0.5, "mirror": true}]}]},
            "geometry.zombie:geometry.humanoid": {"preserve_model_pose": true,
                "bones": [{"name": "head", "neverRender": true, "reset": true, "mirror": true, "inflate": 1, "debug": false, "render_group_id": 2, "rotation": [0, 90, 0],
                           "locators": {"lead": {"offset": [0, 1, 0], "ignore_inherited_scale": true}, "hand": [1, 2, 3]}}]}}"#,
        // 1.8: the geometry `debug`, `bind_pose_rotation`, a bone parent, a poly mesh, a texture
        // mesh.
        r#"{"format_version": "1.8.0",
            "geometry.npc:geometry.villager": {"debug": true, "visible_bounds_height": 3, "visible_bounds_offset": [0, 1, 0],
                "bones": [{"name": "head", "reset": false, "neverRender": false, "parent": "body", "bind_pose_rotation": [0, 90, 0], "cubes": [{}, {"size": [1, 1, 1]}],
                           "locators": {"lead": [0, 1, 2]}, "poly_mesh": {"polys": "tri_list"}, "texture_meshes": [{"texture": "t"}]},
                          {"name": "body"}]},
            "geometry.villager": {"bones": [{"name": "body"}]}}"#,
    ];
    for text in cases {
        let document = loaded(load(text));
        let written = document.to_json().unwrap();
        assert_eq!(json(&written), json(text), "the shape and version as read");
        let again = loaded(load(&written));
        assert_eq!(again.value(), document.value(), "{written}");
        assert_eq!(again.to_json().unwrap(), written);
        clean(again.diagnostics());
    }
}

/// A file without a `format_version` was read as 1.0.0 and is written as that.
#[test]
fn a_file_without_a_format_version_is_written_at_1_0_0() {
    let document = loaded(load(r#"{"geometry.a:geometry.b": {}}"#));
    let written = document.to_json().unwrap();
    assert_eq!(
        json(&written),
        json(r#"{"format_version": "1.0.0", "geometry.a:geometry.b": {}}"#)
    );
    assert_eq!(loaded(load(&written)).value(), document.value());
}

/// An upgraded file is written at the newest version.
#[test]
fn an_upgraded_file_is_written_at_the_newest_version() {
    let old = loaded(load(&cubes("1.16.0", r#"{"size": [1, 1, 1]}"#)));
    assert_eq!(old.value().format_version, FormatVersion::new(1, 16, 0));
    assert!(
        old.to_json()
            .unwrap()
            .contains(r#""format_version": "1.26.40""#)
    );
}

/// A file newer than the newest version is written at its own version.
#[test]
fn a_file_newer_than_the_newest_version_is_written_at_its_own() {
    let new = loaded(load(&cubes("1.26.50", r#"{"size": [1, 1, 1]}"#)));
    assert!(
        new.to_json()
            .unwrap()
            .contains(r#""format_version": "1.26.50""#)
    );
}

type Change = Box<dyn Fn(&mut GeometryFile)>;

const OLD_SHAPE: &str = r#"{"format_version": "1.1.0", "geometry.b:geometry.a": {"preserve_model_pose": true, "bones": [{"name": "x", "cubes": [{"size": [2, 2, 2]}]}]}, "geometry.a": {}}"#;

const V18_SHAPE: &str = r#"{"format_version": "1.8.0", "geometry.b:geometry.a": {"bones": [{"name": "x", "neverRender": true, "cubes": [{"size": [2, 2, 2]}]}]}, "geometry.a": {}}"#;

/// The path `to_json` refuses at once `change` is applied to the file `text` loads as.
fn refusal(text: &str, change: &dyn Fn(&mut GeometryFile)) -> String {
    let mut file = loaded(load(text)).into_value();
    file.to_json().expect("unchanged, it is written");
    change(&mut file);
    match file.to_json() {
        Err(EncodeError::NotRepresentable { at, what }) => {
            assert_eq!(what, Unrepresentable::Unsupported);
            at.to_string()
        }
        other => panic!("{other:?}"),
    }
}

/// What neither shape holds: each change, with the member the refusal names.
fn changes_both_shapes() -> Vec<(&'static str, Change)> {
    use bedrock_addon_core::molang::Molang;
    use bedrock_addon_family_geometry::{CubeUv, ItemDisplayTransforms};

    vec![
        (
            "bones/0/binding",
            Box::new(|f| {
                f.geometries[1].bones.as_mut().unwrap()[0].binding = Some(Molang::Const(1.0));
            }),
        ),
        (
            "item_display_transforms",
            Box::new(|f| {
                f.geometries[1].item_display_transforms = Some(ItemDisplayTransforms::default());
            }),
        ),
        (
            "cape",
            Box::new(|f| f.geometries[1].cape = Some("c".to_owned())),
        ),
        (
            "bones/0/cubes/0/rotation",
            Box::new(|f| {
                f.geometries[1].bones.as_mut().unwrap()[0]
                    .cubes
                    .as_mut()
                    .unwrap()[0]
                    .rotation = Some([0.0, 0.0, 45.0]);
            }),
        ),
        (
            "bones/0/cubes/0/pivot",
            Box::new(|f| {
                f.geometries[1].bones.as_mut().unwrap()[0]
                    .cubes
                    .as_mut()
                    .unwrap()[0]
                    .pivot = Some([9.0, 9.0, 9.0]);
            }),
        ),
        (
            "bones/0/cubes/0/uv",
            Box::new(|f| {
                f.geometries[1].bones.as_mut().unwrap()[0]
                    .cubes
                    .as_mut()
                    .unwrap()[0]
                    .uv = Some(CubeUv::Faces(Box::default()));
            }),
        ),
        (
            "description/identifier",
            Box::new(|f| f.geometries[1].description.identifier = String::from("geometry.0")),
        ),
        (
            "description/identifier",
            Box::new(|f| f.geometries[1].description.identifier = String::from("demo:geometry.b")),
        ),
        (
            "__legacy/parent",
            Box::new(|f| f.geometries[1].legacy.parent = Some("demo:geometry.a".to_owned())),
        ),
        // The key of the geometry before it, a second time.
        (
            "description/identifier",
            Box::new(|f| {
                f.geometries[1].description.identifier = String::from("geometry.a");
                f.geometries[1].legacy.parent = None;
            }),
        ),
        (
            "__legacy",
            Box::new(|f| f.format_version = FormatVersion::new(1, 12, 0)),
        ),
        (
            "__legacy",
            Box::new(|f| f.format_version = FormatVersion::new(1, 26, 40)),
        ),
    ]
}

/// What only the shape older than 1.8 lacks.
fn changes_only_old_shape() -> Vec<(&'static str, Change)> {
    vec![
        (
            "bones/0/parent",
            Box::new(|f| f.geometries[1].bones.as_mut().unwrap()[0].parent = Some("y".to_owned())),
        ),
        (
            "bones/0/__legacy/reset",
            Box::new(|f| f.geometries[1].bones.as_mut().unwrap()[0].legacy.reset = Some(false)),
        ),
        (
            "bones/0/__legacy/bind_pose_rotation",
            Box::new(|f| {
                f.geometries[1].bones.as_mut().unwrap()[0]
                    .legacy
                    .bind_pose_rotation = Some([0.0; 3]);
            }),
        ),
        (
            "bones/0/poly_mesh",
            Box::new(|f| {
                f.geometries[1].bones.as_mut().unwrap()[0].poly_mesh =
                    Some(bedrock_addon_family_geometry::PolyMesh {
                        normalized_uvs: None,
                        positions: None,
                        normals: None,
                        uvs: None,
                        polys: bedrock_addon_family_geometry::Polys::List("tri_list".to_owned()),
                    });
            }),
        ),
        (
            "bones/0/texture_meshes",
            Box::new(|f| {
                f.geometries[1].bones.as_mut().unwrap()[0].texture_meshes = Some(Vec::new());
            }),
        ),
        (
            "bones/0/cubes/0",
            Box::new(|f| {
                f.geometries[1].bones.as_mut().unwrap()[0]
                    .cubes
                    .as_mut()
                    .unwrap()[0] = Cube::default();
            }),
        ),
        (
            "__legacy/debug",
            Box::new(|f| f.geometries[1].legacy.debug = Some(true)),
        ),
    ]
}

/// What only the 1.8 shape lacks.
fn changes_only_v18_shape() -> Vec<(&'static str, Change)> {
    use bedrock_addon_family_geometry::Locator;

    vec![
        (
            "__legacy/preserve_model_pose",
            Box::new(|f| f.geometries[1].legacy.preserve_model_pose = Some(true)),
        ),
        (
            "bones/0/locators/lead",
            Box::new(|f| {
                f.geometries[1].bones.as_mut().unwrap()[0].locators = Some(
                    [(
                        "lead".to_owned(),
                        Locator::Placed {
                            offset: [0.0; 3],
                            rotation: None,
                            ignore_inherited_scale: None,
                        },
                    )]
                    .into_iter()
                    .collect(),
                );
            }),
        ),
    ]
}

/// `to_json` never gives text neither this loader nor vanilla reads. A legacy file the
/// caller gave members its shape cannot hold is refused, at the member.
#[test]
fn a_legacy_file_changed_beyond_its_shape_is_refused_at_the_member() {
    // The geometries are in key order: `geometry.a` is 0, `geometry.b` is 1.
    let g = "minecraft:geometry/1";
    for text in [OLD_SHAPE, V18_SHAPE] {
        for (at, change) in &changes_both_shapes() {
            assert_eq!(refusal(text, change), format!("{g}/{at}"), "{text}");
        }
    }
    for (at, change) in &changes_only_old_shape() {
        assert_eq!(refusal(OLD_SHAPE, change), format!("{g}/{at}"));
        // The 1.8 shape holds each of them.
        let mut file = loaded(load(V18_SHAPE)).into_value();
        change(&mut file);
        let written = file.to_json().unwrap();
        let again = loaded(load(&written));
        assert_eq!(again.to_json().unwrap(), written, "{at}");
    }
    for (at, change) in &changes_only_v18_shape() {
        assert_eq!(refusal(V18_SHAPE, change), format!("{g}/{at}"));
    }
}

#[test]
fn a_file_of_1_12_or_later_given_a_side_car_has_no_shape_that_holds_it() {
    // A file of 1.12 or later given a side-car has no shape that holds it.
    let mut file = loaded(load(r#"{"format_version": "1.16.0", "minecraft:geometry": [{"description": {"identifier": "geometry.x"}, "bones": [{"name": "a"}]}]}"#)).into_value();
    file.geometries[0].bones.as_mut().unwrap()[0]
        .legacy
        .never_render = Some(true);
    assert!(matches!(
        file.to_json(),
        Err(EncodeError::NotRepresentable { at, .. }) if at.to_string() == "minecraft:geometry/0/bones/0/__legacy"
    ));
}

/// An object locator without `rotation` exists only in the shape older
/// than 1.8, so a file that holds one is written in that shape, side-car or not; in a file of
/// another version it is refused at the member.
#[test]
fn a_locator_object_without_rotation_is_written_in_the_shape_that_holds_it() {
    use bedrock_addon_json::EncodeError;
    for version in ["1.1.0", "1.7.0"] {
        let text = format!(
            r#"{{"format_version": "{version}", "geometry.x": {{"bones": [{{"name": "a", "locators": {{"k": {{"offset": [0, 1, 0]}}}}}}]}}}}"#
        );
        let document = loaded(load(&text));
        let written = document.to_json().unwrap();
        assert_eq!(json(&written), json(&text));
        let again = loaded(load(&written));
        assert_eq!(again.value(), document.value());
        // In another version no shape holds it.
        for other in [(1, 8, 0), (1, 12, 0), (1, 26, 40)] {
            let mut file = document.value().clone();
            file.format_version = FormatVersion::new(other.0, other.1, other.2);
            assert!(
                matches!(
                    file.to_json(),
                    Err(EncodeError::NotRepresentable { at, .. })
                        if at.to_string() == "minecraft:geometry/0/bones/0/locators/k/rotation"
                ),
                "{other:?}: {:?}",
                file.to_json()
            );
        }
    }
    // With a rotation the newest shape holds it.
    let document = loaded(load(
        r#"{"format_version": "1.1.0", "geometry.x": {"bones": [{"name": "a", "locators": {"k": {"offset": [0, 1, 0], "rotation": [0, 0, 0]}}}]}}"#,
    ));
    assert!(document.to_json().unwrap().contains("minecraft:geometry"));
    round_trip(&document);
}

/// A refusal inside the description of a legacy-shape file names the
/// `description` it is in.
#[test]
fn a_refusal_in_a_legacy_shape_description_names_the_description() {
    let mut file = loaded(load(
        r#"{"format_version": "1.8.0", "geometry.a": {}, "geometry.b:geometry.a": {"visible_bounds_width": 2}}"#,
    ))
    .into_value();
    file.geometries[1].description.visible_bounds_width = Some(f32::NAN);
    assert!(matches!(
        file.to_json(),
        Err(EncodeError::NotRepresentable { at, what: Unrepresentable::NaN })
            if at.to_string() == "minecraft:geometry/1/description/visible_bounds_width"
    ));
    file.geometries[1].description.visible_bounds_width = None;
    file.geometries[1].description.visible_bounds_offset = Some([0.0, f32::INFINITY, 0.0]);
    assert!(matches!(
        file.to_json(),
        Err(EncodeError::NotRepresentable { at, .. })
            if at.to_string() == "minecraft:geometry/1/description/visible_bounds_offset/1"
    ));
}

/// In a file older than 1.8 a cube's `mirror`
/// that is a string other than "true" is dropped by the reader (an info); a cube that had no
/// other member is then a cube without members. Such a file is written in the newest shape,
/// where the cube has the `pivot` the upgrade gave it, unless it must keep its own shape
/// (here: a locator object without `rotation`), which has no `pivot` member: the cube would
/// be `{}`, which the oldest step removes. It is written with the member it had, as the
/// empty string, which the reader does not read either (a file refused or an `origin` the author had not written would be wrong), and the text is stable. A "true" or
/// `true` mirror is kept and the file is written.
#[test]
fn a_loaded_legacy_cube_whose_only_member_is_an_unread_mirror_is_written_with_that_member() {
    let file = |version: &str, locator: &str, mirror: &str| {
        format!(
            r#"{{{version}"geometry.a": {{"bones": [{{"name": "b", "locators": {{"l0": {locator}}}, "cubes": [{{"origin": [0, 0, 0]}}, {{"mirror": {mirror}}}]}}]}}}}"#
        )
    };
    let without_rotation = r#"{"offset": [0, 1, 0]}"#;
    for version in [
        "",
        r#""format_version": "1.0.0", "#,
        r#""format_version": "1.7.0", "#,
    ] {
        let document = loaded(load(&file(version, without_rotation, r#""maybe""#)));
        // The reader said what it dropped, and where.
        let dropped: Vec<String> = document
            .diagnostics()
            .iter()
            .filter(|f| f.code.id() == "core/dropped_field")
            .map(|f| f.location.json_path.to_string())
            .collect();
        assert_eq!(dropped, ["geometry.a/bones/0/cubes/1/mirror"], "{version}");
        let cube = &document.value().geometries[0].bones()[0]
            .cubes
            .as_ref()
            .unwrap()[1];
        assert_eq!(cube.mirror, None, "{version}");
        let written = document.to_json().expect("the file as loaded is written");
        assert!(!written.contains("minecraft:geometry"), "{version}");
        let again = loaded(load(&written));
        let cubes = again.value().geometries[0].bones()[0]
            .cubes
            .clone()
            .unwrap();
        assert_eq!(cubes.len(), 2, "{version}: the cube is still a cube");
        assert_eq!(cubes[1], *cube, "{version}: value for value");
        assert!(written.contains(r#""mirror": """#), "{version}: {written}");
        assert_eq!(cubes[1].pivot, cube.pivot, "{version}");
        assert_eq!(again.to_json().unwrap(), written, "{version}");
        // A mirror the reader keeps leaves the cube a member: the file is written in its
        // own shape and reads back equal.
        for kept in [r#""true""#, "true"] {
            let document = loaded(load(&file(version, without_rotation, kept)));
            let written = document.to_json().unwrap();
            assert!(!written.contains("minecraft:geometry"), "{version} {kept}");
            let again = loaded(load(&written));
            assert_eq!(again.value().geometries, document.value().geometries);
        }
        // Without the locator nothing holds the file to its shape: it is written in the
        // newest one, where the cube has its pivot.
        let free = loaded(load(&file(version, "[0, 1, 0]", r#""maybe""#)));
        let written = free.to_json().unwrap();
        assert!(written.contains("minecraft:geometry"), "{version}");
        loaded(load(&written));
    }
}

/// A cube of a geometry below 1.8 that is left without a member (its `mirror` was a string
/// the reader does not read) is still a cube; in the shape of its era, which the file keeps
/// for a `reset` bone, it is written with the member it had, as the empty string, which is
/// not read either: the oldest step removes a cube without members, and the text adds no
/// member the author did not write and loads to the same cube.
#[test]
fn a_cube_older_than_1_8_left_without_members_is_written_with_the_mirror_it_had() {
    let document = loaded(load(
        r#"{"format_version": "1.0", "geometry.x": {"bones": [
            {"name": "a", "cubes": [{"mirror": "no"}]}, {"name": "b", "reset": true}]}}"#,
    ));
    let text = document.to_json().unwrap();
    let again = loaded(load(&text));
    assert_eq!(again.to_json().unwrap(), text, "the written text is stable");
    assert_eq!(
        again.value(),
        document.value(),
        "the same file, value for value"
    );
    let written = text.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        written.contains(r#""cubes": [ { "mirror": "" } ]"#),
        "{written}"
    );
    let cube = &document.value().geometries[0].bones()[0].cubes()[0];
    assert_eq!((cube.origin, cube.mirror), (None, None));
}

/// A file left without a geometry by its dropped elements is written at its own version with
/// one element that is no geometry, `null`, and that text loads to the same file.
#[test]
fn a_file_left_without_a_geometry_is_written_with_a_null_element() {
    let document = loaded(load(
        r#"{"format_version": "1.12.0", "minecraft:geometry": [7, "x"]}"#,
    ));
    let text = document.to_json().unwrap();
    let written = text.split_whitespace().collect::<Vec<_>>().join(" ");
    assert_eq!(
        written,
        r#"{ "format_version": "1.12.0", "minecraft:geometry": [ null ] }"#
    );
    let again = loaded(load(&text));
    assert_eq!(again.value(), document.value());
    assert_eq!(again.to_json().unwrap(), text, "the written text is stable");
    assert_eq!(
        count(
            again.diagnostics(),
            "core/unknown_child_option",
            bedrock_addon_core::diagnostic::Severity::Info
        ),
        1
    );
}

/// A number beyond `f32`, read as the largest finite float of its sign, is written and reads
/// back to the same value without a finding.
#[test]
fn a_number_read_as_the_largest_finite_float_is_written_and_reads_back_without_a_finding() {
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
        let written = document.to_json().unwrap();
        let again = loaded(load(&written));
        assert_eq!(again.value().geometries, document.value().geometries);
        assert_eq!(
            count(
                again.diagnostics(),
                "core/invalid_value",
                bedrock_addon_core::diagnostic::Severity::Info
            ),
            0,
            "{version}"
        );
    }
}

/// An integer index that fits 32 bits is carried as
/// it was given, not through an `f32`, so `16777217` is not written `16777216`; and an index
/// written as given says nothing, the largest 32-bit one included.
#[test]
fn a_poly_mesh_index_of_a_whole_number_of_32_bits_is_written_exactly() {
    let (told, written) =
        poly_index_findings("[[[16777217, 0, 0], [4294967295, 1, 0], [2, 0, 0]]]");
    assert!(
        told.is_empty(),
        "an index written as given is told: {told:?}"
    );
    assert!(
        written.contains("16777217") && written.contains("4294967295"),
        "an index is not written as given: {written}"
    );
}

/// A geometry whose bone has an empty name round trips.
#[test]
fn a_bone_with_an_empty_name_round_trips() {
    let document = loaded(load(
        r#"{"format_version": "1.16.0", "minecraft:geometry": [{"description": {"identifier": "geometry.x"}, "bones": [
            {"name": "", "inflate": 1}, {"name": "limb", "parent": ""}]}]}"#,
    ));
    round_trip(&document);
}

#[test]
fn a_built_file_writes_the_newest_format_and_loads_again() {
    let mut body = Bone::new("Body");
    body.cubes = Some(vec![Cube::new([0.0, 0.0, 0.0], [16.0, 16.0, 16.0])]);
    body.texture_meshes = Some(vec![TextureMesh::new("default")]);
    let mut geometry = Geometry::new("geometry.ruby_lamp");
    geometry.bones = Some(vec![body]);
    let file = GeometryFile::new(vec![geometry]);
    assert_eq!(file.format_version, FormatVersion::new(1, 26, 40));
    let text = file.to_json().unwrap();
    assert_eq!(
        json(&text),
        json(
            r#"{"format_version": "1.26.40", "minecraft:geometry": [{"description": {"identifier": "geometry.ruby_lamp"},
                "bones": [{"name": "body", "cubes": [{"origin": [0, 0, 0], "size": [16, 16, 16]}], "texture_meshes": [{"texture": "default"}]}]}]}"#
        )
    );
    let again = loaded(load(&text));
    clean(again.diagnostics());
    assert_eq!(*again.value(), file);
    let mut bytes = Vec::new();
    file.write_json(&mut bytes, bedrock_addon_json::WriteStyle::default())
        .unwrap();
    assert_eq!(String::from_utf8(bytes).unwrap(), text);
}

/// The refusal names the JSON path of the value.
#[test]
fn a_number_that_is_not_finite_is_refused_by_the_writer_at_its_path() {
    let refusal = |file: &GeometryFile| match file.to_json() {
        Err(EncodeError::NotRepresentable { at, what }) => (at.to_string(), what),
        other => panic!("{other:?}"),
    };
    let mut geometry = Geometry::new("geometry.x");
    geometry.description.visible_bounds_width = Some(f32::NAN);
    assert_eq!(
        refusal(&GeometryFile::new(vec![
            Geometry::new("geometry.ok"),
            geometry
        ])),
        (
            "minecraft:geometry/1/description/visible_bounds_width".to_owned(),
            Unrepresentable::NaN
        )
    );
    let mut bone = Bone::new("body");
    bone.cubes = Some(vec![
        Cube::new([0.0; 3], [1.0; 3]),
        Cube::new([0.0, 0.0, f32::INFINITY], [1.0; 3]),
    ]);
    let mut geometry = Geometry::new("geometry.x");
    geometry.bones = Some(vec![Bone::new("head"), bone]);
    assert_eq!(
        refusal(&GeometryFile::new(vec![geometry])),
        (
            "minecraft:geometry/0/bones/1/cubes/1/origin/2".to_owned(),
            Unrepresentable::Infinity
        )
    );
    let mut bone = Bone::new("body");
    bone.locators = Some(
        [(
            "lead".to_owned(),
            bedrock_addon_family_geometry::Locator::Placed {
                offset: [0.0; 3],
                rotation: Some([0.0, f32::NEG_INFINITY, 0.0]),
                ignore_inherited_scale: None,
            },
        )]
        .into_iter()
        .collect(),
    );
    let mut geometry = Geometry::new("geometry.x");
    geometry.bones = Some(vec![bone]);
    assert_eq!(
        refusal(&GeometryFile::new(vec![geometry])),
        (
            "minecraft:geometry/0/bones/0/locators/lead/rotation/1".to_owned(),
            Unrepresentable::NegativeInfinity
        )
    );
}

/// A geometry file is named after its first geometry and written under `models/entity/`
/// (block geometry belongs in `models/blocks/`, a path the content does not give).
#[test]
fn the_default_path_is_named_after_the_first_geometry_under_models_entity() {
    let file = GeometryFile::new(vec![
        Geometry::new("geometry.ruby_lamp"),
        Geometry::new("geometry.second"),
    ]);
    assert_eq!(
        file.default_path().as_str(),
        "models/entity/geometry.ruby_lamp.json"
    );
    assert_eq!(
        GeometryFile::new(Vec::new()).default_path().as_str(),
        "models/entity/geometry.json"
    );
    // A base-game block geometry: the namespace is a folder, as for every namespaced key.
    let block = GeometryFile::new(vec![Geometry::new("minecraft:geometry.full_block")]);
    assert!(block.default_path().as_str().starts_with("models/entity/"));
    let loaded_block = loaded(load_at(
        "models/blocks/x.json",
        r#"{"format_version": "1.21.0", "minecraft:geometry": [{"description": {"identifier": "minecraft:geometry.full_block"}}]}"#,
        &base_game(),
    ));
    assert_eq!(
        loaded_block.value().default_path(),
        block.default_path(),
        "the path it was read from is not in the content"
    );
}

/// The file with each cube's missing `pivot` filled with the cube's centre: what the reader's
/// 1.12 → 1.14 step gives a cube written without one.
fn with_pivots_filled(mut file: GeometryFile) -> GeometryFile {
    for geometry in &mut file.geometries {
        for bone in geometry.bones.iter_mut().flatten() {
            for cube in bone.cubes.iter_mut().flatten() {
                cube.pivot = Some(cube.pivot());
            }
        }
    }
    file
}

/// For every generated file that loads, `to_json` is either a refusal
/// that names a member, or text that loads again to an equal value. Every fourth file is first
/// changed as a caller would (a cube's `pivot` cleared), and is then equal once the reader has
/// filled the centre back in.
#[test]
fn a_generated_legacy_file_is_written_to_text_that_reads_back_equal_or_is_refused_at_a_member() {
    let mut r = Random(0x9E37_79B9_7F4A_7C15);
    let (mut read_back, mut refused, mut not_loaded) = (0, 0, 0);
    let (mut legacy_shape, mut object_locators) = (0, 0);
    for n in 0..4000 {
        let text = legacy_file(&mut r);
        let Ok(document) = load(&text) else {
            not_loaded += 1;
            continue;
        };
        let mut file = document.into_value();
        if n % 4 == 0 {
            let cube = file
                .geometries
                .iter_mut()
                .flat_map(|g| g.bones.iter_mut().flatten())
                .flat_map(|b| b.cubes.iter_mut().flatten())
                .next();
            if let Some(cube) = cube {
                cube.pivot = None;
            }
        }
        object_locators += usize::from(file.geometries.iter().any(|g| {
            g.bones().iter().any(|b| {
                b.locators
                    .iter()
                    .flatten()
                    .any(|(_, l)| matches!(l, Locator::Placed { rotation: None, .. }))
            })
        }));
        match file.to_json() {
            Err(EncodeError::NotRepresentable { at, .. }) => {
                assert!(!at.is_empty(), "a refusal without a member: {text}");
                refused += 1;
            }
            Err(other) => panic!("{other:?}: {text}"),
            Ok(written) => {
                let again =
                    load(&written).unwrap_or_else(|e| panic!("{text}\nwritten as\n{written}\n{e}"));
                // The legacy shapes have no `pivot` member: the reader's 1.12 -> 1.14 step
                // gives the cleared one back as the cube's centre. The newest shape writes
                // none and reads none.
                let legacy = !written.contains("minecraft:geometry");
                let expected = if legacy {
                    with_pivots_filled(file)
                } else {
                    file
                };
                assert_eq!(
                    again.value().geometries,
                    expected.geometries,
                    "{text}\n{written}"
                );
                assert_eq!(again.value().debug, expected.debug, "{text}");
                assert_eq!(again.to_json().unwrap(), written, "{text}");
                legacy_shape += usize::from(!written.contains("minecraft:geometry"));
                read_back += 1;
            }
        }
    }
    eprintln!(
        "generated legacy files: {read_back} read back ({legacy_shape} in their legacy shape), {refused} refused, {not_loaded} not loaded, {object_locators} with a locator object without rotation"
    );
    // The grid is exercised on every side. The one class of refusal of a file
    // nobody changed (a cube the reader left without a member) is written, so no
    // generated file is refused.
    assert!(read_back > 2000 && legacy_shape > 300 && object_locators > 300);
    assert_eq!(refused, 0);
}

/// The game holds a geometry's numbers as 32-bit floats. A number a float does not hold
/// exactly as written is written as the float: noted at the member. A number a float holds
/// says nothing.
#[test]
fn a_geometry_number_a_float_does_not_hold_as_written_is_noted_at_the_member() {
    let file = |pivot: &str, inflate: &str| {
        loaded_and_written(&format!(
            r#"{{"format_version":"1.12.0","minecraft:geometry":[{{"description":{{"identifier":"geometry.x","texture_width":64,"texture_height":64}},"bones":[{{"name":"b","pivot":[{pivot},0,0],"inflate":{inflate}}}]}}]}}"#
        ))
    };
    let (found, written) = file("16777217", "0.123456789012");
    assert_eq!(
        found,
        [
            "core/lossy_conversion Info at minecraft:geometry/0/bones/0/pivot/0",
            "core/lossy_conversion Info at minecraft:geometry/0/bones/0/inflate",
        ]
    );
    assert!(
        written.contains("16777216") && written.contains("0.12345679"),
        "{written}"
    );
    let (found, _) = file("16777216", "0.1");
    assert_eq!(found, [] as [&str; 0]);
}

/// A 1.26.40 geometry of one bone with this `pivot` and `rotation` (the first and second
/// number of each), loaded and written.
fn bone(pivot: &str, rotation: &str) -> (Vec<String>, String) {
    loaded_and_written(&format!(
        r#"{{"format_version":"1.26.40","minecraft:geometry":[{{"description":{{"identifier":"geometry.x","texture_width":64,"texture_height":64}},"bones":[{{"name":"b","pivot":[{pivot},1,0],"rotation":[0,{rotation},0]}}]}}]}}"#
    ))
}

/// A float written `-0.0` is held with its sign, and written with it: the text of a written
/// file has the number the file had (the corpus smoke: six development geometries have `-0.0`
/// in `pivot` and `rotation`).
#[test]
fn a_negative_zero_is_written_with_its_sign() {
    let (found, written) = bone("-0.0", "-0.0");
    assert_eq!(found, [] as [&str; 0]);
    assert!(written.matches("-0.0").count() >= 2, "{written}");
    assert!(written.contains(r#""pivot": [ -0.0, 1, 0 ]"#), "{written}");
}

/// The integer token `-0` is the integer zero: an integer has no sign, a float member takes it
/// as it takes `1`, and it is written `0`.
#[test]
fn an_integer_negative_zero_is_written_as_zero() {
    let (found, written) = bone("-0", "-0");
    assert_eq!(found, [] as [&str; 0]);
    assert!(
        written.contains(r#""pivot": [ 0, 1, 0 ]"#)
            && written.contains(r#""rotation": [ 0, 0, 0 ]"#),
        "{written}"
    );
}

/// The real tokens `-0.0` and `-0e0` are the negative zero and are written `-0.0`.
#[test]
fn a_real_negative_zero_in_either_spelling_is_written_with_its_sign() {
    let (found, written) = bone("-0.0", "-0e0");
    assert_eq!(found, [] as [&str; 0]);
    assert!(
        written.contains(r#""pivot": [ -0.0, 1, 0 ]"#)
            && written.contains(r#""rotation": [ 0, -0.0, 0 ]"#),
        "{written}"
    );
}
