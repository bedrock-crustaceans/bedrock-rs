//! `bp.voxel_shapes()`: the walk of `shapes/`, the last load winning per identifier, and what
//! stays with the runtime registry.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::families::voxel_shape::ShapeBox;
use bedrock_addon::id::VoxelShapeId;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{
    Behavior, PackOrigin, PackRepository, PackSelection, PackStack, StackSet, WorldPacks,
};

use super::in_files::assert_in_files;
use super::pack_common::{Spec, bp};

/// `a:shape` as the lower half of the block.
const HALF_SLAB: &[u8] = br#"{"format_version": "1.21.110", "minecraft:voxel_shape": {"description": {"identifier": "a:shape"}, "shape": {"boxes": [{"min": [0, 0, 0], "max": [16, 8, 16]}]}}}"#;
/// `a:shape` as a fence post.
const FENCE_POST: &[u8] = br#"{"format_version": "1.21.110", "minecraft:voxel_shape": {"description": {"identifier": "a:shape"}, "shape": {"boxes": [{"min": [6, 0, 6], "max": [10, 16, 10]}]}}}"#;
/// `b:other`, the same boxes as the half slab.
const OTHER: &[u8] = br#"{"format_version": "1.21.110", "minecraft:voxel_shape": {"description": {"identifier": "b:other"}, "shape": {"boxes": [{"min": [0, 0, 0], "max": [16, 8, 16]}]}}}"#;
/// `minecraft:anvil_base`, a name only the base game may use.
const VANILLA: &[u8] = br#"{"format_version": "1.21.110", "minecraft:voxel_shape": {"description": {"identifier": "minecraft:anvil_base"}, "shape": {"boxes": [{"min": [2, 0, 2], "max": [14, 4, 14]}]}}}"#;

const SLAB_BOX: ShapeBox = ShapeBox {
    min: [0.0, 0.0, 0.0],
    max: [16.0, 8.0, 16.0],
};
const POST_BOX: ShapeBox = ShapeBox {
    min: [6.0, 0.0, 6.0],
    max: [10.0, 16.0, 10.0],
};

fn id(text: &str) -> VoxelShapeId {
    VoxelShapeId::new(text).unwrap()
}

/// The behaviour stack of `packs`, top first, none of them the base game's.
fn stack(packs: &[Spec]) -> PackStack<Behavior> {
    PackStack::<Behavior>::of(packs.iter().map(Spec::open), LoadOptions::default()).unwrap()
}

/// The stacks of a world that lists the behaviour packs `packs`, top first, each registered
/// with its origin.
fn world(packs: &[(Spec, PackOrigin)]) -> StackSet {
    let mut repository = PackRepository::new();
    let mut behavior = Vec::new();
    for (spec, origin) in packs {
        repository.add_pack(spec.open(), *origin);
        let id = spec.id();
        behavior.push(PackSelection {
            pack_id: id.uuid,
            version: id.version,
            subpack: None,
        });
    }
    let world = WorldPacks {
        behavior,
        resource: Vec::new(),
    };
    repository.stacks(&world, LoadOptions::default())
}

/// `(code name, severity, pack name, file)` of every finding of the registry.
fn findings(stack: &PackStack<Behavior>) -> Vec<(&'static str, Severity, String, String)> {
    stack
        .voxel_shapes()
        .diagnostics()
        .map(|f| {
            (
                f.code.id(),
                f.severity,
                f.location
                    .pack
                    .as_ref()
                    .map_or_default(|pack| pack.name().to_owned()),
                f.location
                    .path
                    .as_ref()
                    .map_or_default(|path| path.as_str().to_owned()),
            )
        })
        .collect()
}

fn shadowed(pack: &str, path: &str) -> (&'static str, Severity, String, String) {
    (
        "core/shadowed_definition",
        Severity::Info,
        pack.to_owned(),
        path.to_owned(),
    )
}

#[test]
fn the_higher_pack_s_shape_replaces_the_lower_one_with_an_info() {
    // The game replaces the lower shape silently; we tell it with an info.
    let stack = stack(&[
        bp(1).file("shapes/shape.json", FENCE_POST),
        bp(2).file("shapes/shape.json", HALF_SLAB),
    ]);
    let shapes = stack.voxel_shapes();
    assert_eq!(shapes.len(), 1);
    assert!(shapes.rejected().is_empty());
    let effective = shapes.get(&id("a:shape")).unwrap();
    assert_eq!(effective.shape.boxes, [POST_BOX]);
    assert_eq!(effective.origin().pack.name(), "bp 1");
    assert_eq!(findings(&stack), [shadowed("bp 2", "shapes/shape.json")]);
    assert!(
        shapes
            .diagnostics()
            .next()
            .unwrap()
            .is(&bedrock_addon::diagnostic::codes::SHADOWED_DEFINITION)
    );
}

#[test]
fn the_shapes_accessor_loads_the_registry_once() {
    let stack = stack(&[bp(1).file("shapes/shape.json", HALF_SLAB)]);
    assert!(std::ptr::eq(stack.voxel_shapes(), stack.voxel_shapes()));
}

#[test]
fn the_pack_order_decides_not_the_file_name() {
    let stack = stack(&[
        bp(1).file("shapes/z.json", HALF_SLAB),
        bp(2).file("shapes/a.json", FENCE_POST),
    ]);
    let effective = stack.voxel_shapes().get(&id("a:shape")).unwrap();
    assert_eq!(effective.shape.boxes, [SLAB_BOX]);
    assert_eq!(findings(&stack), [shadowed("bp 2", "shapes/a.json")]);
}

#[test]
fn within_one_pack_the_file_walked_last_wins() {
    let stack = stack(&[bp(1)
        .file("shapes/a.json", HALF_SLAB)
        .file("shapes/b.json", FENCE_POST)]);
    let effective = stack.voxel_shapes().get(&id("a:shape")).unwrap();
    assert_eq!(effective.origin().path.as_str(), "shapes/b.json");
    assert_eq!(effective.shape.boxes, [POST_BOX]);
    assert_eq!(findings(&stack), [shadowed("bp 1", "shapes/a.json")]);
}

#[test]
fn the_identifier_is_the_key_not_the_file_name() {
    let stack = stack(&[
        bp(1).file("shapes/shape.json", OTHER),
        bp(2).file("shapes/shape.json", HALF_SLAB),
    ]);
    let shapes = stack.voxel_shapes();
    assert_eq!(shapes.len(), 2);
    assert!(shapes.get(&id("a:shape")).is_some());
    assert!(shapes.get(&id("b:other")).is_some());
    assert_eq!(findings(&stack), []);
}

#[test]
fn a_sub_folder_of_shapes_is_read() {
    let stack = stack(&[bp(1).file("shapes/sub/deeper/x.json", HALF_SLAB)]);
    let shape = stack.voxel_shapes().get(&id("a:shape")).unwrap();
    assert_eq!(shape.origin().path.as_str(), "shapes/sub/deeper/x.json");
}

#[test]
fn only_files_ending_in_json_exactly_are_read() {
    let stack = stack(&[bp(1)
        .file("shapes/x.JSON", HALF_SLAB)
        .file("shapes/x.Json", HALF_SLAB)
        .file("shapes/x.txt", HALF_SLAB)
        .file("shapes/x.json5", HALF_SLAB)
        .file("shapes/json", HALF_SLAB)
        .file("shapes/y.json", OTHER)]);
    let shapes = stack.voxel_shapes();
    assert_eq!(shapes.len(), 1);
    assert!(shapes.get(&id("b:other")).is_some());
    assert!(shapes.rejected().is_empty());
    assert_eq!(findings(&stack), []);
}

#[test]
fn only_the_shapes_directory_is_read() {
    let stack = stack(&[bp(1)
        .file("shape/a.json", HALF_SLAB)
        .file("shapes.json", HALF_SLAB)
        .file("blocks/shapes/a.json", HALF_SLAB)]);
    assert!(stack.voxel_shapes().is_empty());
    assert!(stack.voxel_shapes().rejected().is_empty());
}

#[test]
fn the_extension_is_what_follows_the_last_dot() {
    let stack = stack(&[bp(1)
        .file("shapes/slab.v2.json", HALF_SLAB)
        .file("shapes/other.json.bak", OTHER)]);
    let shapes = stack.voxel_shapes();
    assert_eq!(shapes.len(), 1);
    let slab = shapes.get(&id("a:shape")).unwrap();
    assert_eq!(slab.origin().path.as_str(), "shapes/slab.v2.json");
}

#[test]
fn shapes_load_without_the_voxel_shapes_experiment() {
    // The game (1.26.20) loads `shapes/` only with the voxel_shapes experiment on; we load
    // them without it.
    let options = LoadOptions::default();
    assert!(options.experiments.is_empty());
    let stack =
        PackStack::<Behavior>::of([bp(1).file("shapes/shape.json", HALF_SLAB).open()], options)
            .unwrap();
    assert_eq!(stack.voxel_shapes().len(), 1);
    assert_eq!(findings(&stack), []);
}

#[test]
fn a_rejected_file_is_listed_and_binds_nothing() {
    let broken: &[u8] = br#"{"format_version": "1.21.110", "minecraft:voxel_shape": {"description": {"identifier": "a:shape"}, "shape": {"boxes": []}}}"#;
    let stack = stack(&[
        bp(1).file("shapes/shape.json", broken),
        bp(2).file("shapes/shape.json", HALF_SLAB),
    ]);
    let shapes = stack.voxel_shapes();
    let effective = shapes.get(&id("a:shape")).unwrap();
    assert_eq!(effective.origin().pack.name(), "bp 2");
    assert_eq!(shapes.rejected().len(), 1);
    assert_eq!(shapes.rejected()[0].origin.pack.name(), "bp 1");
    let found = findings(&stack);
    assert_eq!(
        found,
        [
            (
                "core/invalid_value",
                Severity::Error,
                "bp 1".to_owned(),
                "shapes/shape.json".to_owned()
            ),
            (
                "voxel_shape/failed_to_load",
                Severity::Error,
                "bp 1".to_owned(),
                "shapes/shape.json".to_owned()
            ),
        ]
    );
}

#[test]
fn the_namespace_rule_follows_the_pack_s_origin() {
    // The base game's pack may name `minecraft:` shapes and nothing else; a user's pack the
    // other way round.
    let set = world(&[
        (
            bp(1)
                .file("shapes/vanilla.json", VANILLA)
                .file("shapes/custom.json", HALF_SLAB),
            PackOrigin::User,
        ),
        (
            bp(2)
                .file("shapes/vanilla.json", VANILLA)
                .file("shapes/custom.json", OTHER),
            PackOrigin::Package,
        ),
    ]);
    let shapes = set.behavior.voxel_shapes();
    assert_eq!(shapes.len(), 2);
    let vanilla = shapes.get(&id("minecraft:anvil_base")).unwrap();
    assert_eq!(vanilla.origin().pack.name(), "bp 2");
    let custom = shapes.get(&id("a:shape")).unwrap();
    assert_eq!(custom.origin().pack.name(), "bp 1");
    let rejected: Vec<(String, String)> = shapes
        .rejected()
        .iter()
        .map(|r| {
            (
                r.origin.pack.name().to_owned(),
                r.diagnostics.iter().next().unwrap().code.to_string(),
            )
        })
        .collect();
    assert_eq!(
        rejected,
        [
            (
                "bp 2".to_owned(),
                "The `minecraft` namespace is required for Vanilla shape: `b:other`".to_owned()
            ),
            (
                "bp 1".to_owned(),
                "The `minecraft` namespace is not valid for custom voxel shape: `minecraft:anvil_base`"
                    .to_owned()
            ),
        ]
    );
}

#[test]
fn the_sub_folders_of_a_base_game_pack_s_shapes_are_read() {
    // Vanilla walks an app-packaged pack flat; ours reads every
    // pack's `shapes/` recursively.
    let set = world(&[(
        bp(1).file("shapes/sub/vanilla.json", VANILLA),
        PackOrigin::Package,
    )]);
    assert_eq!(set.behavior.voxel_shapes().len(), 1);
}

#[test]
fn shapes_of_equal_geometry_stay_two_definitions() {
    // De-duplication, the cube and empty short-cuts and the handles are the runtime registry's.
    let stack = stack(&[bp(1)
        .file("shapes/a.json", HALF_SLAB)
        .file("shapes/b.json", OTHER)]);
    let shapes = stack.voxel_shapes();
    assert_eq!(shapes.len(), 2);
    assert_eq!(
        shapes.get(&id("a:shape")).unwrap().shape,
        shapes.get(&id("b:other")).unwrap().shape
    );
    assert_eq!(findings(&stack), []);
}

#[test]
fn more_than_4500_unique_shapes_load_without_a_finding() {
    // "Shape registry full" is the runtime registry's warning, raised when it builds the
    // unique shapes; loading reports nothing and keeps every document.
    let mut pack = bp(1);
    for n in 0..4501_u32 {
        let path: &'static str = format!("shapes/s{n:04}.json").leak();
        let x = 1.0 + f64::from(n) * 0.003;
        let text: &'static str = format!(
            r#"{{"format_version": "1.21.110", "minecraft:voxel_shape": {{"description": {{"identifier": "many:s{n}"}}, "shape": {{"boxes": [{{"min": [0, 0, 0], "max": [{x}, 8, 16]}}]}}}}}}"#
        )
        .leak();
        pack = pack.file(path, text.as_bytes());
    }
    let stack = stack(&[pack]);
    let shapes = stack.voxel_shapes();
    assert_eq!(shapes.len(), 4501);
    assert!(shapes.rejected().is_empty());
    assert_eq!(shapes.diagnostics().count(), 0);
}

#[test]
fn every_finding_names_its_pack_and_file() {
    const UNKNOWN: &[u8] = br#"{"format_version": "1.21.110", "minecraft:voxel_shape": {"description": {"identifier": "a:shape"}, "unknown": 1, "shape": {"boxes": [{"min": [0, 0, 0], "max": [16, 8, 16]}]}}}"#;
    let pack = bp(1)
        .file("shapes/unknown.json", UNKNOWN)
        .file("shapes/broken.json", b"{")
        .file("shapes/not_utf8.json", b"\xff");
    let stack = stack(&[pack]);
    assert_in_files(
        stack.voxel_shapes().diagnostics(),
        "bp 1",
        &[
            "shapes/unknown.json",
            "shapes/broken.json",
            "shapes/not_utf8.json",
        ],
    );
}

// ---- blocks that name a shape -----------------------------------------------------------------
// Whether a block's culling shape names a shape of the stack is the link pass's to tell
// (`tests/it/link/content`); loading the blocks and the shapes says nothing of it.

/// `demo:slab` as the lower half of the block.
#[cfg(feature = "block_server")]
const DEMO_SLAB: &[u8] = br#"{"format_version": "1.21.110", "minecraft:voxel_shape": {"description": {"identifier": "demo:slab"}, "shape": {"boxes": [{"min": [0, 0, 0], "max": [16, 8, 16]}]}}}"#;

/// A 1.26.20 block `demo:<name>` with geometry `geometry` culling with `culling_shape`, and
/// `more` further components (each with its leading comma).
#[cfg(feature = "block_server")]
fn block_with(name: &str, geometry: &str, culling_shape: &str, more: &str) -> &'static [u8] {
    format!(
        r#"{{"format_version": "1.26.20", "minecraft:block": {{"description": {{"identifier": "demo:{name}"}}, "components": {{"minecraft:geometry": {{"identifier": "{geometry}", "culling_shape": "{culling_shape}"}}, "minecraft:material_instances": {{"*": {{"texture": "demo"}}}}{more}}}}}}}"#
    )
    .leak()
    .as_bytes()
}

/// A 1.26.20 block `demo:<name>` whose geometry culls with `culling_shape`.
#[cfg(feature = "block_server")]
fn culling_block(name: &str, culling_shape: &str) -> &'static [u8] {
    block_with(name, "geometry.demo", culling_shape, "")
}

/// The findings at warning level or above of the blocks and shapes of `pack`, and how many of
/// each loaded.
#[cfg(feature = "block_server")]
fn load_findings(pack: &Spec) -> (usize, usize, Vec<String>) {
    let set = world(&[(pack.clone(), PackOrigin::User)]);
    let blocks = set.behavior.blocks_server();
    let shapes = set.behavior.voxel_shapes();
    let found = blocks
        .diagnostics()
        .chain(shapes.diagnostics())
        .filter(|f| f.severity >= Severity::Warning)
        .map(std::string::ToString::to_string)
        .collect();
    (blocks.len(), shapes.len(), found)
}

#[cfg(feature = "block_server")]
#[test]
fn the_blocks_and_the_shape_of_the_link_tests_load_on_their_own() {
    let pack = bp(1)
        .file(
            "blocks/missing.json",
            culling_block("missing", "test:missing"),
        )
        .file("blocks/slab.json", culling_block("slab", "demo:slab"))
        .file(
            "blocks/cube.json",
            culling_block("cube", "minecraft:unit_cube"),
        )
        .file("shapes/slab.json", DEMO_SLAB);
    let set = world(&[(pack, PackOrigin::User)]);
    let blocks = set.behavior.blocks_server();
    assert!(blocks.rejected().is_empty(), "{:#?}", blocks.rejected());
    for name in ["demo:missing", "demo:slab", "demo:cube"] {
        assert!(
            blocks
                .get(&bedrock_addon::id::BlockId::new(name).unwrap())
                .is_some(),
            "{name}"
        );
    }
    assert_eq!(set.behavior.voxel_shapes().len(), 1);
    // Loading alone says nothing about the reference.
    assert_eq!(
        blocks
            .diagnostics()
            .filter(|f| f.severity >= Severity::Warning)
            .count(),
        0
    );
}

#[cfg(feature = "block_server")]
#[test]
fn a_full_block_geometry_with_a_culling_shape_loads_without_a_finding() {
    // "A full block geometry cannot have a custom culling shape … the unit cube shape will be
    // used instead" is the runtime registry's warning when it finalises the block;
    // loading keeps what was written.
    let pack = bp(1)
        .file(
            "blocks/full.json",
            block_with("full", "minecraft:geometry.full_block", "demo:slab", ""),
        )
        .file("shapes/slab.json", DEMO_SLAB);
    assert_eq!(load_findings(&pack), (1, 1, Vec::new()));
}

#[cfg(feature = "block_server")]
#[test]
fn a_transformed_block_loads_without_a_finding_whatever_shape_it_names() {
    // The transformed copy of the shape, its face shapes and the invalid handle of a shape a
    // full registry dropped exist only in the runtime registry: nothing of them is a load
    // finding, with or without the shape in the stack.
    let rotated = r#", "minecraft:transformation": {"rotation": [0, 90, 0]}"#;
    let pack = bp(1)
        .file(
            "blocks/rotated.json",
            block_with("rotated", "geometry.demo", "demo:slab", rotated),
        )
        .file(
            "blocks/dangling.json",
            block_with("dangling", "geometry.demo", "demo:dropped", rotated),
        )
        .file("shapes/slab.json", DEMO_SLAB);
    assert_eq!(load_findings(&pack), (2, 1, Vec::new()));
}
