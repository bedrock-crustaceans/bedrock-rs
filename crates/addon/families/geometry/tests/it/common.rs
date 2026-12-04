//! What the geometry test files share: contexts, loading one file, the documents the tests are
//! built from, finding diagnostics by code and text, round trips and the vanilla fixture files.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use std::sync::Arc;

use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_core::document::{Document, Rejected};
use bedrock_addon_core::load::{LoadContext, LoadOptions};
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::pack_identity::PackType;
use bedrock_addon_core::version::{FormatVersion, MinEngineVersion};
use bedrock_addon_family_geometry::{Geometry, GeometryFile, load_file};
use uuid::Uuid;

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use bedrock_addon_test_support::{clean, lines, loaded, rejected};

/// A resource pack's context at `min_engine_version` `version` (`None`: absent), the Molang
/// compile check on when the feature is.
pub fn context(version: Option<(u16, u16, u16)>) -> LoadContext {
    let mut cx = LoadContext::for_pack(
        &LoadOptions::default(),
        Uuid::from_u128(7),
        PackType::Resource,
        version.map(|(a, b, c)| MinEngineVersion::new(a, b, c)),
        false,
    );
    cx.molang_version =
        bedrock_addon_core::molang::pack_molang_version(cx.min_engine_version.as_ref());
    #[cfg(feature = "molang")]
    {
        cx.molang = Some(Arc::new(bedrock_addon_core::molang::MolangCheck::new()));
    }
    let _ = Arc::<()>::new;
    cx
}

/// A custom resource pack at `min_engine_version` 1.21.100.
pub fn rp() -> LoadContext {
    context(Some((1, 21, 100)))
}

/// A base-game resource pack.
pub fn base_game() -> LoadContext {
    let mut cx = rp();
    cx.is_base_game_pack = true;
    cx
}

/// A custom resource pack loaded by a game of version `a.b.c`.
pub fn engine(a: u16, b: u16, c: u16) -> LoadContext {
    let mut cx = rp();
    cx.engine_version = FormatVersion::new(a, b, c);
    cx
}

/// Loads `text` as `models/entity/x.json` of a custom pack.
pub fn load(text: &str) -> Result<Document<GeometryFile>, Rejected> {
    load_at("models/entity/x.json", text, &rp())
}

/// Loads `text` as the file at `path` of the pack of `cx`.
pub fn load_at(
    path: &'static str,
    text: &str,
    cx: &LoadContext,
) -> Result<Document<GeometryFile>, Rejected> {
    load_file(&PackPath::from_static(path), text.as_bytes(), cx)
}

/// The first geometry of a file that loads.
#[track_caller]
pub fn first(text: &str) -> Geometry {
    loaded(load(text)).value().geometries[0].clone()
}

/// How many findings have code `name` and `severity`.
pub fn count(d: &Diagnostics, name: &str, severity: Severity) -> usize {
    d.iter()
        .filter(|f| f.code.id() == name && f.severity == severity)
        .count()
}

/// Requires a finding with code `name`, `severity` and the text exactly.
#[track_caller]
pub fn expect(d: &Diagnostics, name: &str, severity: Severity, text: &str) {
    assert!(
        d.iter()
            .any(|f| f.code.id() == name && f.severity == severity && f.code.to_string() == text),
        "no {severity:?} {name} \"{text}\" in\n{}",
        lines(d).join("\n")
    );
}

/// Requires a finding with code `name`, `severity` and the text exactly, at JSON path `at`.
#[track_caller]
pub fn expect_at(d: &Diagnostics, name: &str, severity: Severity, at: &str, text: &str) {
    assert!(
        d.iter().any(|f| f.code.id() == name
            && f.severity == severity
            && f.location.json_path.to_string() == at
            && f.code.to_string() == text),
        "no {severity:?} {name} at {at} \"{text}\" in\n{}",
        lines(d).join("\n")
    );
}

/// The text every file that fails its schema ends with.
pub const DID_NOT_VALIDATE: &str = "geometry file didn't validate";

/// Requires the rejection of a file whose schema validation failed: the finding `name` with
/// `text` at the JSON path `at`, then "geometry file didn't validate" at the root.
#[track_caller]
pub fn fails_schema(
    result: Result<Document<GeometryFile>, Rejected>,
    name: &str,
    at: &str,
    text: &str,
) {
    let d = rejected(result);
    expect_at(&d, name, Severity::Error, at, text);
    expect_at(
        &d,
        "geometry/did_not_validate",
        Severity::Error,
        "",
        DID_NOT_VALIDATE,
    );
}

/// Writes `document`, reads the text again and requires an equal value and an identical second
/// write. The written text is returned.
#[track_caller]
pub fn round_trip(document: &Document<GeometryFile>) -> String {
    let text = document.to_json().unwrap();
    let again = loaded(load(&text));
    assert_eq!(
        again.value().geometries,
        document.value().geometries,
        "{text}"
    );
    assert_eq!(again.value().debug, document.value().debug);
    assert_eq!(again.to_json().unwrap(), text);
    clean(again.diagnostics());
    text
}

/// A one-geometry file of `version` whose only bone has the extra members `bone` (JSON members,
/// with a leading comma).
pub fn with_bone(version: &str, bone: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:geometry": [{{"description": {{"identifier": "geometry.x"}}, "bones": [{{"name": "body"{bone}}}]}}]}}"#
    )
}

/// A one-geometry file of `version` whose geometry is `identifier`, with the extra geometry
/// members `members` (JSON members, with a leading comma).
pub fn geometry(version: &str, identifier: &str, members: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:geometry": [{{"description": {{"identifier": "{identifier}"}}{members}}}]}}"#
    )
}

/// A one-geometry file of `version` whose `item_display_transforms` is `transforms`.
pub fn transforms(version: &str, transforms: &str) -> String {
    geometry(
        version,
        "geometry.x",
        &format!(r#", "item_display_transforms": {transforms}"#),
    )
}

/// A one-geometry file of `version` whose only bone has the cubes `cubes` (JSON array elements).
pub fn cubes(version: &str, cubes: &str) -> String {
    with_bone(version, &format!(r#", "cubes": [{cubes}]"#))
}

/// What the findings under `polys` of a 1.12.0 geometry with this `polys` say, as
/// `code severity path` (the path below `polys`), and the written text.
pub fn poly_index_findings(polys: &str) -> (Vec<String>, String) {
    let text = with_bone(
        "1.12.0",
        &format!(
            r#", "poly_mesh": {{"positions": [[0, 0, 0], [1, 0, 0], [0, 1, 0]], "polys": {polys}}}"#
        ),
    );
    let doc = loaded(load(&text));
    let told = doc
        .diagnostics()
        .iter()
        .filter(|f| f.location.json_path.to_string().contains("/polys/"))
        .map(|f| {
            let at = f.location.json_path.to_string();
            let at = at.rsplit_once("/polys/").map_or("", |(_, at)| at);
            format!("{} {:?} {at}", f.code.id(), f.severity)
        })
        .collect();
    (told, doc.to_json().unwrap_or_default())
}

/// A vanilla geometry file of the fixtures: its name in its folder, the path it has in the
/// base-game pack, and its text.
pub struct VanillaFile {
    pub name: &'static str,
    pub path: &'static str,
    pub text: String,
}

fn vanilla_folder(folder: &str, files: &[(&'static str, &'static str)]) -> Vec<VanillaFile> {
    let root = bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR")).join(folder);
    files
        .iter()
        .map(|&(name, path)| VanillaFile {
            name,
            path,
            text: std::fs::read_to_string(root.join(name)).expect("a fixture"),
        })
        .collect()
}

/// Files of the 1.26.50 sample packs' `resource_pack/models/`, copied unchanged to
/// `tests/fixtures/vanilla/`: one geometry each.
pub fn vanilla_files() -> Vec<VanillaFile> {
    vanilla_folder(
        "vanilla",
        &[
            ("leash_knot.geo.json", "models/entity/leash_knot.geo.json"),
            ("item_sprite.geo.json", "models/entity/item_sprite.geo.json"),
            ("zombie.v1.0.geo.json", "models/entity/zombie.v1.0.geo.json"),
            ("spyglass.geo.json", "models/entity/spyglass.geo.json"),
            (
                "shelf_mushroom_small.geo.json",
                "models/blocks/shelf_mushroom_small.geo.json",
            ),
        ],
    )
}

/// The files of 1.26.60 that take the newest step, copied to `tests/fixtures/vanilla_current/`:
/// `vanilla_1.26.60`'s `drowned` (format 1.21.60) and `experimental_y_2026_drop_4`'s
/// `frostbite` (1.21.120), both through `upgradeToV1_26_40`; one geometry each.
pub fn vanilla_current_files() -> Vec<VanillaFile> {
    vanilla_folder(
        "vanilla_current",
        &[
            ("drowned.geo.json", "models/entity/drowned.geo.json"),
            ("frostbite.geo.json", "models/entity/frostbite.geo.json"),
        ],
    )
}

/// Every member of the newest schema, once.
pub const EVERY_NEWEST_MEMBER: &str = r#"{
  "format_version": "1.26.40",
  "debug": true,
  "minecraft:geometry": [
    {
      "description": {
        "identifier": "geometry.full",
        "visible_bounds_width": 2,
        "visible_bounds_height": 3.5,
        "visible_bounds_offset": [0, 1.25, 0],
        "texture_width": 128,
        "texture_height": 32
      },
      "cape": "geometry.cape",
      "item_display_transforms": {
        "gui": {"translation": [1, 2, 3], "rotation": [30, 225, 0], "scale": [0.625, 0.625, 0.625], "rotation_pivot": [0, 8, 0], "scale_pivot": [0, 8, 0], "fit_to_frame": false},
        "firstperson_righthand": {"rotation": [0, 45, 0]},
        "firstperson_lefthand": {"rotation": [0, 225, 0]},
        "thirdperson_righthand": {"scale": [0.375, 0.375, 0.375]},
        "thirdperson_lefthand": {"scale": [0.375, 0.375, 0.375]},
        "ground": {"translation": [0, 3, 0]},
        "fixed": {"scale": [0.5, 0.5, 0.5]},
        "head": {},
        "embedded": {"translation": [0, 0, 1]},
        "shelf": {"scale": [1, 1, 1]}
      },
      "bones": [
        {
          "name": "body",
          "pivot": [0, 24, 0],
          "rotation": [0, 90, 0],
          "mirror": true,
          "inflate": 0.25,
          "debug": false,
          "render_group_id": 3,
          "binding": "q.item_slot_to_bone_name(c.item_slot)",
          "cubes": [
            {"origin": [-4, 12, -2], "size": [8, 12, 4], "rotation": [0, 0, 45], "pivot": [0, 18, 0], "inflate": 0.5, "mirror": false, "uv": [16, 16]},
            {"origin": [0, 0, 0], "size": [1, 1, 1], "uv": {
              "north": {"uv": [0, 0], "uv_size": [1, 1], "uv_rotation": 90, "material_instance": "side"},
              "south": {"uv": [1, 0]},
              "east": {"uv": [2, 0], "uv_rotation": 0},
              "west": {"uv": [3, 0], "uv_rotation": 180},
              "up": {"uv": [4.5, 0], "uv_size": [-1, -1]},
              "down": {"uv": [5, 0], "uv_rotation": 270}
            }},
            {}
          ],
          "locators": {
            "lead": [0, 1, 2],
            "held": {"offset": [0, 1, 2], "rotation": [3, 4, 5], "ignore_inherited_scale": true}
          },
          "poly_mesh": {
            "normalized_uvs": true,
            "positions": [[0, 0, 0], [1, 0, 0], [0, 1, 0]],
            "normals": [[0, 0, 1]],
            "uvs": [[0, 0], [1, 0], [0, 1]],
            "polys": [[[0, 0, 0], [1, 0, 1], [2, 0, 2]]]
          },
          "texture_meshes": [
            {"texture": "default", "position": [0, 1, 0], "local_pivot": [8, 8, 0], "rotation": [90, 0, 0], "scale": [2, 2, 2], "use_pixel_depth": false}
          ]
        },
        {"name": "head", "parent": "body", "poly_mesh": {"polys": "tri_list"}},
        {"name": "empty", "cubes": [], "locators": {}, "texture_meshes": []},
        {"name": "number", "binding": 1.5},
        {"name": "flag", "binding": true}
      ]
    },
    {"description": {"identifier": "geometry.bare"}}
  ]
}"#;

/// A one-cube file of `version` whose cube's `north` face has the `uv_rotation` `rotation`.
pub fn north_rotation_file(version: &str, rotation: &str) -> String {
    cubes(
        version,
        &format!(r#"{{"uv": {{"north": {{"uv": [0, 0], "uv_rotation": {rotation}}}}}}}"#),
    )
}

/// The `uv_rotation` of the north face of the one cube `text` loads with, and the findings.
#[track_caller]
pub fn north_rotation(text: &str) -> (Option<i32>, Diagnostics) {
    let document = loaded(load(text));
    let cube = document.value().geometries[0].bones()[0].cubes()[0].clone();
    let Some(bedrock_addon_family_geometry::CubeUv::Faces(faces)) = cube.uv else {
        panic!("not the face form");
    };
    (
        faces.north.unwrap().uv_rotation,
        document.diagnostics().clone(),
    )
}

/// Vanilla's persona piece geometry: `format_version` "1.12.0" with its models keyed at the
/// root, the layout of the files older than 1.12.0.
pub const KEYED_PIECE: &str = r#"{ "format_version": "1.12.0", "geometry.hat": { "texturewidth": 64, "bones": [ { "name": "waist" }, { "name": "head", "parent": "waist", "poly_mesh": { "normalized_uvs": true, "positions": [[0, 0, 0]], "normals": [[0, 1, 0]], "uvs": [[0, 0]], "polys": [[[0, 0, 0], [0, 0, 0], [0, 0, 0]]] } } ] } }"#;

/// The path of a persona piece's geometry.
pub fn piece_path() -> PackPath {
    PackPath::from_static("pieces/hat/hat.geometry.json")
}

/// What loading `text` as `models/entity/x.json` of a resource pack of 1.21.0 tells
/// (`code Severity at path`, the Molang note aside), and the text the file is written as, on
/// one line. The written text has to load.
#[track_caller]
pub fn loaded_and_written(text: &str) -> (Vec<String>, String) {
    let cx = context(Some((1, 21, 0)));
    let document = loaded(load_at("models/entity/x.json", text, &cx));
    let told = document
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() != "core/molang_not_checked")
        .map(|f| {
            format!(
                "{} {:?} at {}",
                f.code.id(),
                f.severity,
                f.location.json_path
            )
        })
        .collect();
    let written = document.to_json().expect("written");
    loaded(load_at("models/entity/x.json", &written, &cx));
    (
        told,
        written.split_whitespace().collect::<Vec<_>>().join(" "),
    )
}
