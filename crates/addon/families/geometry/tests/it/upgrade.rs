//! An older geometry file upgraded step by step to the newest shape: what each step of the
//! chain does on its own (the callbacks of the steps run one at a time), and what a file of
//! each older version reaches.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::versioning::testing::{Checks, Run, step_output};
use bedrock_addon_core::versioning::{Upgrade, VersionStruct};
use bedrock_addon_family_geometry::history::{self, v0_0_0, v1_8_0, v1_12_0, v1_21_0};
use bedrock_addon_family_geometry::{CubeUv, GeometryFile};
use bedrock_addon_test_support::json::strict as json;

use crate::common::{
    base_game, clean, count, cubes, engine, expect_at, first, load, load_at, loaded,
    loaded_and_written, rp, transforms, vanilla_current_files,
};

/// The checks every step of the chain runs under: a resource pack at the newest engine.
fn checks() -> Checks<'static> {
    Checks {
        load: rp(),
        ..Checks::default()
    }
}

/// Runs the step `S` on `input` and requires the output `expected`.
#[track_caller]
fn gives<S>(input: &str, expected: &str)
where
    S: Upgrade + VersionStruct,
    S::Next: VersionStruct,
{
    let out = step_output::<S>(&json(input), Run::default(), &checks())
        .unwrap_or_else(|_| panic!("the input did not upgrade"));
    assert_eq!(
        out.payload,
        json(expected),
        "the output differs: {}",
        bedrock_addon_json::to_text(&out.payload).unwrap_or_default()
    );
}

#[test]
fn the_oldest_step_turns_mirror_strings_into_bools() {
    gives::<v0_0_0::GeometryFile>(
        r#"{"format_version": "0.0.0", "geometry.x": {"bones": [
            {"name": "a", "mirror": "true", "cubes": [{"size": [1, 1, 1], "mirror": "false"}]},
            {"name": "b", "mirror": false, "cubes": [{"size": [1, 1, 1], "mirror": true}]}]}}"#,
        r#"{"format_version": "0.0.0", "geometry.x": {"bones": [
            {"name": "a", "mirror": true, "cubes": [{"size": [1, 1, 1], "mirror": false}]},
            {"name": "b", "mirror": false, "cubes": [{"size": [1, 1, 1], "mirror": true}]}]}}"#,
    );
}

#[test]
fn the_oldest_step_keeps_reset_only_when_true() {
    gives::<v0_0_0::GeometryFile>(
        r#"{"format_version": "0.0.0", "geometry.x": {"bones": [
            {"name": "a", "reset": true}, {"name": "b", "reset": "true"},
            {"name": "c", "reset": "false"}, {"name": "d", "reset": "yes"}]}}"#,
        r#"{"format_version": "0.0.0", "geometry.x": {"bones": [
            {"name": "a", "reset": true}, {"name": "b", "reset": true},
            {"name": "c"}, {"name": "d"}]}}"#,
    );
}

/// The removed element is replaced by the last one, which is examined next.
#[test]
fn the_oldest_step_swap_removes_empty_cubes() {
    gives::<v0_0_0::GeometryFile>(
        r#"{"format_version": "0.0.0", "geometry.x": {"bones": [{"name": "a", "cubes": [
            {}, {"size": [1, 1, 1]}, {"size": [2, 2, 2]}, {}, {"size": [3, 3, 3]}, {}]}]}}"#,
        r#"{"format_version": "0.0.0", "geometry.x": {"bones": [{"name": "a", "cubes": [
            {"size": [3, 3, 3]}, {"size": [1, 1, 1]}, {"size": [2, 2, 2]}]}]}}"#,
    );
}

#[test]
fn the_1_8_0_step_makes_the_key_the_identifier() {
    gives::<v1_8_0::GeometryFile>(
        r#"{"format_version": "1.8.0", "geometry.pig": {}}"#,
        r#"{"format_version": "1.8.0", "minecraft:geometry": [{"description": {"identifier": "geometry.pig"}}]}"#,
    );
}

#[test]
fn the_1_8_0_step_splits_the_key_at_its_last_colon() {
    gives::<v1_8_0::GeometryFile>(
        r#"{"format_version": "1.8.0", "geometry.a:geometry.b:geometry.c": {}}"#,
        r#"{"format_version": "1.8.0", "minecraft:geometry": [{"description": {"identifier": "geometry.a:geometry.b"}, "__legacy": {"parent": "geometry.c"}}]}"#,
    );
}

#[test]
fn the_1_8_0_step_puts_the_geometries_in_key_order() {
    gives::<v1_8_0::GeometryFile>(
        r#"{"format_version": "1.8.0", "geometry.b": {}, "geometry.c": {}, "geometry.a": {}}"#,
        r#"{"format_version": "1.8.0", "minecraft:geometry": [
            {"description": {"identifier": "geometry.a"}},
            {"description": {"identifier": "geometry.b"}},
            {"description": {"identifier": "geometry.c"}}]}"#,
    );
}

const CUBE_HEAD: &str = r#"{"format_version": "1.12.0", "minecraft:geometry": [{"description": {"identifier": "geometry.x"}, "bones": [{"name": "body", "cubes": ["#;

#[test]
fn the_1_12_0_step_keeps_an_explicit_cube_pivot() {
    let cube = r#"{"origin": [-4, 0, -2], "size": [8, 12, 4], "pivot": [1, 2, 3]}"#;
    let file = format!("{CUBE_HEAD}{cube}]}}]}}]}}");
    gives::<v1_12_0::GeometryFile>(&file, &file);
}

#[test]
fn the_1_12_0_step_counts_a_missing_origin_as_zero() {
    gives::<v1_12_0::GeometryFile>(
        &format!(r#"{CUBE_HEAD}{{"size": [8, 12, 5]}}, {{"origin": [1, 2, 3]}}]}}]}}]}}"#),
        &format!(
            r#"{CUBE_HEAD}{{"size": [8, 12, 5], "pivot": [4, 6, 2.5]}}, {{"origin": [1, 2, 3], "pivot": [1, 2, 3]}}]}}]}}]}}"#
        ),
    );
}

const SHELF: &str = r#"{"format_version": "1.21.0", "minecraft:geometry": [
    {"description": {"identifier": "geometry.a"}, "item_display_transforms": {"fixed": {"scale": [1, 1, 1]}}},
    {"description": {"identifier": "geometry.b"}, "item_display_transforms": {"shelf": {}, "fixed": {"scale": [2, 2, 2]}}},
    {"description": {"identifier": "geometry.c"}, "item_display_transforms": {"fixed": {"scale": [3, 3, 3]}}}]}"#;

/// The loop stops at the first geometry with a `shelf`: the one before it has its copy, the one
/// after it is not examined.
#[test]
fn the_1_21_0_step_stops_at_the_first_geometry_with_a_shelf() {
    let out = step_output::<v1_21_0::GeometryFile>(&json(SHELF), Run::default(), &checks())
        .unwrap_or_else(|_| panic!("the input did not upgrade"));
    let text = "\"item_display_transform\" for \"geometry.b\" is invalid - \"shelf\" can only be used in a file version 1.26.40 or higher";
    let errors: Vec<String> = out
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .map(|d| format!("{} {}", d.code.id(), d.code))
        .collect();
    assert_eq!(
        errors,
        [format!("geometry/shelf_too_old {text}")],
        "not the one `geometry/shelf_too_old` error with vanilla's text"
    );
    let shelf = |index: usize| {
        out.payload
            .as_object()
            .and_then(|o| o.get("minecraft:geometry"))
            .and_then(|g| g.as_array()?.get(index))
            .and_then(|g| g.as_object()?.get("item_display_transforms"))
            .and_then(|t| t.as_object()?.get("shelf"))
            .cloned()
    };
    assert_eq!(
        shelf(0),
        Some(json(r#"{"scale": [1, 1, 1]}"#)),
        "the geometry before the offender has no copy"
    );
    assert!(
        shelf(2).is_none(),
        "the geometry after the offender was examined"
    );
}

/// The 1.26.20 game has neither the step nor the transform: `fixed` is not copied.
#[test]
fn the_1_21_0_step_copies_fixed_to_shelf_only_for_a_game_from_1_26_40() {
    let input = json(&transforms("1.21.0", r#"{"fixed": {"scale": [1, 1, 1]}}"#));
    let shelf_of = |load| {
        let checks = Checks {
            load,
            ..Checks::default()
        };
        let out = step_output::<v1_21_0::GeometryFile>(&input, Run::default(), &checks)
            .unwrap_or_else(|_| panic!("the input did not upgrade"));
        out.payload
            .as_object()
            .and_then(|o| o.get("minecraft:geometry"))
            .and_then(|g| g.as_array()?.first())
            .and_then(|g| g.as_object()?.get("item_display_transforms"))
            .and_then(|t| t.as_object()?.get("shelf"))
            .cloned()
    };
    assert!(shelf_of(engine(1, 26, 40)).is_some(), "copied from 1.26.40");
    assert!(shelf_of(engine(1, 26, 39)).is_none(), "not copied below it");
}

/// A file parsed as written and then upgraded is the file the loader gives.
#[test]
fn the_upgrade_of_a_file_parsed_as_written_is_the_file_loaded() {
    let text = r#"{"format_version": "1.8.0", "geometry.pig:geometry.quadruped": {"texturewidth": 64, "bones": [{"name": "body", "neverRender": true}]}}"#;
    let path = PackPath::from_static("models/entity/x.json");
    let document = loaded(GeometryFile::parse_as_written(
        &path,
        text.as_bytes(),
        &rp(),
    ));
    let upgraded = loaded(history::upgrade(document, &rp()));
    let direct = loaded(load(text));
    assert_eq!(upgraded.value(), direct.value());
    assert_eq!(upgraded.version(), direct.version());
}

/// A file without a version is read in the oldest shape and upgraded: a `mirror` string becomes
/// a bool, a `reset` that is not true goes, an empty cube is swap-removed. A number is not a
/// declared type of the oldest `mirror`, so the cube's `mirror: 1` is removed by the lenient
/// validation rather than read as `true`.
#[test]
fn a_file_without_a_version_is_upgraded_from_the_oldest_shape() {
    let text = r#"{"geometry.pig": {"texturewidth": 64, "preserve_model_pose": true, "bones": [
        {"name": "body", "mirror": "true", "reset": "false",
         "cubes": [{}, {"origin": [0, 0, 0], "size": [1, 1, 1], "mirror": 1}, {"size": [2, 2, 2], "mirror": "true"}]}]}}"#;
    let document = loaded(load(text));
    let d = document.diagnostics();
    expect_at(
        d,
        "core/unknown_child_option",
        Severity::Info,
        "geometry.pig/bones/0/cubes/1/mirror",
        "unknown child schema option type.  Allowed types: bool, string",
    );
    expect_at(
        d,
        "core/dropped_field",
        Severity::Info,
        "geometry.pig/bones/0/reset",
        "field dropped",
    );
    let geometry = &document.value().geometries[0];
    assert_eq!(geometry.description.texture_width, Some(64));
    let body = &geometry.bones()[0];
    assert_eq!(body.mirror, Some(true));
    assert_eq!(body.legacy.reset, None);
    // The empty cube is replaced by the last one: the order changes.
    let cubes = body.cubes();
    assert_eq!(cubes.len(), 2);
    assert_eq!(cubes[0].size, Some([2.0, 2.0, 2.0]));
    assert_eq!(cubes[0].mirror, Some(true));
    assert_eq!(cubes[1].size, Some([1.0, 1.0, 1.0]));
    assert_eq!(cubes[1].mirror, None);
}

/// Each `mirror` / `reset` value the 0.0.0 step removes is an info (vanilla is silent).
#[test]
fn a_mirror_or_reset_the_oldest_step_removes_is_noted() {
    let document = loaded(load(
        r#"{"format_version": "1.0", "geometry.x": {"bones": [
            {"name": "a", "mirror": "maybe", "reset": false, "cubes": [{"size": [1, 1, 1], "mirror": "no"}]},
            {"name": "b", "mirror": "true", "reset": "true"}]}}"#,
    ));
    let d = document.diagnostics();
    // The three the step removes, and the two texts of bone `b` it holds as booleans.
    assert_eq!(d.len(), 5);
    for at in ["bones/1/mirror", "bones/1/reset"] {
        expect_at(
            d,
            "core/value_rewritten",
            Severity::Info,
            &format!("geometry.x/{at}"),
            "value held in another form than it is written in",
        );
    }
    for at in ["bones/0/mirror", "bones/0/reset", "bones/0/cubes/0/mirror"] {
        expect_at(
            d,
            "core/dropped_field",
            Severity::Info,
            &format!("geometry.x/{at}"),
            "field dropped",
        );
    }
    let bones = document.value().geometries[0].bones().to_vec();
    assert_eq!((bones[0].mirror, bones[0].legacy.reset), (None, None));
    assert_eq!(
        (bones[1].mirror, bones[1].legacy.reset),
        (Some(true), Some(true))
    );
}

#[test]
fn cubes_that_are_no_object_are_removed_below_1_8() {
    let document = loaded(load(
        r#"{"format_version": "1.0", "geometry.x": {"bones": [{"name": "body", "cubes": [5, {}, {"size": [1, 1, 1]}, null]}]}}"#,
    ));
    let cubes = document.value().geometries[0].bones()[0].cubes().to_vec();
    assert_eq!(cubes.len(), 1);
    assert_eq!(cubes[0].size, Some([1.0, 1.0, 1.0]));
    assert_eq!(
        count(
            document.diagnostics(),
            "core/unknown_child_option",
            Severity::Info
        ),
        2
    );
}

#[test]
fn a_1_8_0_file_reaches_the_newest_shape_with_its_descriptions() {
    let document = loaded(load(
        r#"{"format_version": "1.8.0",
            "geometry.b": {"texturewidth": 64, "textureheight": 32, "visible_bounds_width": 2, "visible_bounds_height": 3, "visible_bounds_offset": [0, 1, 0]},
            "geometry.a": {"texturewidth": 16}}"#,
    ));
    clean(document.diagnostics());
    let geometries = &document.value().geometries;
    assert_eq!(geometries.len(), 2);
    assert_eq!(geometries[0].description.identifier, "geometry.a");
    assert_eq!(geometries[0].description.texture_width, Some(16));
    assert_eq!(geometries[0].description.texture_height, None);
    let b = &geometries[1].description;
    assert_eq!(b.identifier, "geometry.b");
    assert_eq!((b.texture_width, b.texture_height), (Some(64), Some(32)));
    assert_eq!(b.visible_bounds_width, Some(2.0));
    assert_eq!(b.visible_bounds_height, Some(3.0));
    assert_eq!(b.visible_bounds_offset, Some([0.0, 1.0, 0.0]));
    assert!(geometries[1].legacy.is_empty());
}

/// Vanilla: the JSON library's member order, inferred.
#[test]
fn the_geometries_of_a_legacy_file_are_in_identifier_order() {
    let document = loaded(load(
        r#"{"format_version": "1.8.0", "geometry.c": {}, "geometry.a": {}, "geometry.b:geometry.a": {}}"#,
    ));
    let identifiers: Vec<&str> = document
        .value()
        .geometries
        .iter()
        .map(|g| g.description.identifier.as_str())
        .collect();
    assert_eq!(identifiers, ["geometry.a", "geometry.b", "geometry.c"]);
}

#[test]
fn a_1_8_0_key_with_a_parent_gives_the_identifier_and_the_parent() {
    let geometry = first(
        r#"{"format_version": "1.8.0", "geometry.zombie:geometry.humanoid": {"texturewidth": 64}}"#,
    );
    assert_eq!(geometry.description.identifier, "geometry.zombie");
    assert_eq!(geometry.parent(), Some("geometry.humanoid"));
    assert_eq!(geometry.legacy.parent.as_deref(), Some("geometry.humanoid"));
}

#[test]
fn the_legacy_bone_members_of_a_1_8_0_file_are_kept_in_the_side_car() {
    let geometry = first(
        r#"{"format_version": "1.8.0", "geometry.x": {"bones": [
            {"name": "head", "neverRender": true, "reset": true, "bind_pose_rotation": [0, 90, 0], "parent": "Body"},
            {"name": "body"}]}}"#,
    );
    let head = geometry.bone("head").unwrap();
    assert_eq!(head.legacy.never_render, Some(true));
    assert_eq!(head.legacy.reset, Some(true));
    assert_eq!(head.legacy.bind_pose_rotation, Some([0.0, 90.0, 0.0]));
    assert_eq!(head.parent.as_deref(), Some("body"));
    assert!(geometry.bone("body").unwrap().legacy.is_empty());
}

/// The 1.8 geometry-level `debug` is copied to `description.debug`, which no later schema
/// declares.
#[test]
fn the_debug_of_a_1_8_0_geometry_is_kept_in_the_side_car() {
    let document = loaded(load(
        r#"{"format_version": "1.8.0", "geometry.x": {"debug": true}}"#,
    ));
    assert!(document.diagnostics().is_empty());
    assert_eq!(document.value().geometries[0].legacy.debug, Some(true));
}

#[test]
fn the_cape_of_a_1_8_0_geometry_is_dropped_with_an_information() {
    let document = loaded(load(
        r#"{"format_version": "1.8.0", "geometry.x": {"cape": "geometry.cape"}}"#,
    ));
    assert_eq!(document.value().geometries[0].cape, None);
    expect_at(
        document.diagnostics(),
        "geometry/cape_dropped",
        Severity::Info,
        "geometry.x/cape",
        "cape is not carried over from format 1.8 geometry",
    );
    assert_eq!(document.diagnostics().len(), 1, "its only finding");
    // From 1.12 the member is kept.
    let geometry = first(
        r#"{"format_version": "1.12.0", "minecraft:geometry": [{"description": {"identifier": "geometry.x"}, "cape": "geometry.cape"}]}"#,
    );
    assert_eq!(geometry.cape.as_deref(), Some("geometry.cape"));
}

#[test]
fn a_1_12_0_cube_without_a_pivot_is_given_its_centre() {
    let geometry = first(&cubes(
        "1.12.0",
        r#"{"origin": [-4, 0, -2], "size": [8, 12, 4], "rotation": [0, 0, 45], "uv": [0, 0]},
           {"origin": [-4, 0, -2], "size": [8, 12, 4], "pivot": [1, 2, 3]},
           {"size": [8, 12, 5]}"#,
    ));
    let cubes = geometry.bones()[0].cubes();
    assert_eq!(cubes[0].pivot, Some([0.0, 6.0, 0.0]));
    assert_eq!(cubes[0].uv, Some(CubeUv::Box([0.0, 0.0])));
    assert_eq!(cubes[1].pivot, Some([1.0, 2.0, 3.0]));
    assert_eq!(cubes[2].pivot, Some([4.0, 6.0, 2.5]));
}

#[test]
fn the_fixed_transform_of_a_1_21_0_file_is_copied_to_shelf() {
    let geometry = first(&transforms(
        "1.21.0",
        r#"{"fixed": {"scale": [0.5, 0.5, 0.5]}}"#,
    ));
    let t = geometry.item_display_transforms.unwrap();
    assert_eq!(t.fixed.as_ref().unwrap().scale, Some([0.5, 0.5, 0.5]));
    assert_eq!(t.shelf, t.fixed);
    // Without `fixed` there is nothing to copy.
    let geometry = first(&transforms(
        "1.21.0",
        r#"{"gui": {"scale": [0.5, 0.5, 0.5]}}"#,
    ));
    assert_eq!(geometry.item_display_transforms.unwrap().shelf, None);
}

/// A 1.26.40 file with `fixed` alone gets no copy in `shelf`: the step is for older files.
#[test]
fn a_1_26_40_file_with_fixed_alone_gets_no_shelf() {
    let geometry = first(&transforms("1.26.40", r#"{"fixed": {"scale": [1, 1, 1]}}"#));
    assert_eq!(geometry.item_display_transforms.unwrap().shelf, None);
}

#[test]
fn an_out_of_range_fixed_transform_of_a_1_21_0_file_is_an_error_at_fixed_and_shelf() {
    let document = loaded(load(&transforms(
        "1.21.0",
        r#"{"fixed": {"scale": [5, 1, 1], "translation": [1, 2, 3]}}"#,
    )));
    let text = "\"item_display_transform\" - scale (5.000000, 1.000000, 1.000000) is out of bounds. Allowed range: (0, 0, 0) to (4, 4, 4).";
    for member in ["fixed", "shelf"] {
        expect_at(
            document.diagnostics(),
            "geometry/transform_out_of_bounds",
            Severity::Error,
            &format!("minecraft:geometry/0/item_display_transforms/{member}/scale"),
            text,
        );
    }
    let t = document.value().geometries[0]
        .item_display_transforms
        .clone()
        .unwrap();
    // Both were read from the copy; the vector out of range is not applied on either.
    let (fixed, shelf) = (t.fixed.unwrap(), t.shelf.unwrap());
    assert_eq!(fixed.scale, None);
    assert_eq!(shelf.scale, None);
    assert_eq!(shelf.translation, Some([1.0, 2.0, 3.0]));
    assert_eq!(fixed.translation, shelf.translation);
}

/// The newest-path files of 1.26.60 are upgraded by the 1.26.40 step.
#[test]
fn the_1_26_60_files_are_upgraded_through_the_1_26_40_step() {
    for file in vanilla_current_files() {
        let document = loaded(load_at(file.path, &file.text, &base_game()));
        assert!(document.version().upgraded, "{}", file.name);
    }
}

/// A pre-1.8 geometry of one bone with the members `bone`: what its load says (but that the
/// version is missing), and its written text.
fn pre_1_8_bone(bone: &str) -> (Vec<String>, String) {
    let (found, written) = loaded_and_written(&format!(
        r#"{{"geometry.a":{{"bones":[{{"name":"b",{bone}}}]}}}}"#
    ));
    let found = found
        .into_iter()
        .filter(|f| !f.starts_with("core/missing_format_version"))
        .collect();
    (found, written)
}

/// The pre-1.8 step removes a cube without a member: noted at the index of the file.
#[test]
fn a_cube_without_a_member_the_pre_1_8_step_removes_is_noted_where_it_is() {
    let cubes = |cubes: &str| pre_1_8_bone(&format!(r#""cubes":[{cubes}]"#));
    let first = r#"{"origin":[0,0,0],"size":[1,1,1],"uv":[0,0]}"#;
    let last = r#"{"origin":[1,2,3],"size":[2,2,2],"uv":[8,8]}"#;
    let (found, _) = cubes(&format!("{{}},{first},{last}"));
    assert_eq!(
        found,
        ["core/dropped_field Info at geometry.a/bones/0/cubes/0"]
    );
    let (found, _) = cubes(&format!("{first},{{}},{last}"));
    assert_eq!(
        found,
        ["core/dropped_field Info at geometry.a/bones/0/cubes/1"]
    );
    let (found, _) = cubes(&format!("{first},{last}"));
    assert_eq!(found, [] as [&str; 0]);
}

/// The pre-1.8 reader takes `mirror` and `reset` written as the texts `"true"` and `"false"`,
/// and the file is written with booleans: noted at each member.
#[test]
fn a_geometry_boolean_written_as_a_text_is_noted_at_the_member() {
    let bone = |mirror: &str, reset: &str, cube: &str| {
        pre_1_8_bone(&format!(
            r#""mirror":{mirror},"reset":{reset},"cubes":[{{"origin":[0,0,0],"size":[1,1,1],"uv":[0,0],"mirror":{cube}}}]"#
        ))
    };
    let (found, written) = bone(r#""false""#, r#""true""#, r#""true""#);
    assert_eq!(
        found,
        [
            "core/value_rewritten Info at geometry.a/bones/0/reset",
            "core/value_rewritten Info at geometry.a/bones/0/mirror",
            "core/value_rewritten Info at geometry.a/bones/0/cubes/0/mirror",
        ]
    );
    assert!(
        written.contains(r#""reset": true"#) && !written.contains(r#""true""#),
        "{written}"
    );
    let (found, _) = bone("false", "true", "true");
    assert_eq!(found, [] as [&str; 0]);
}
