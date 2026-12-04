//! The render controllers of a resource stack (`rp.render_controllers()`): which pack's
//! definition wins, what a failed or a refused file leaves, which files a stack load reads,
//! and the cost of a registry of many controllers.

use std::fmt::Write as _;

use bedrock_addon::diagnostic::{Diagnostic, Severity};
use bedrock_addon::document::Registry;
use bedrock_addon::families::render_controller::RenderController;
use bedrock_addon::id::RenderControllerId;
use bedrock_addon::load::Collection;
use bedrock_addon::pack::{PackRef, StackSet};

use uuid::Uuid;

use super::common::{OK, count, file, line};
use crate::render_controller::cost::{assert_linear_timed_at, timed};
use crate::render_controller::responder::Order;

/// A format-2 resource-pack manifest with UUID `n` and `min_engine_version` `version` (JSON).
fn manifest_at(n: u128, version: &str) -> String {
    format!(
        r#"{{
  "format_version": 2,
  "header": {{ "name": "pack {n}", "description": "", "uuid": "{}",
              "version": [1, 0, 0], "min_engine_version": {version} }},
  "modules": [{{ "type": "resources", "uuid": "{}", "version": [1, 0, 0] }}]
}}"#,
        Uuid::from_u128(n),
        Uuid::from_u128(n | 0xffff_0000_0000_0000_0000),
    )
}

/// A stack set read from in-memory resource packs, each a list of `(path, text)` files,
/// highest priority first (`p0`, `p1`, …); each pack gets a manifest at `min_engine_version`
/// 1.21.100 unless it brings a `manifest.json` (pack `i` has UUID `i + 1`).
fn stacks(resource: &[&[(&str, &str)]]) -> StackSet {
    stacks_with(resource, false)
}

/// [`stacks`], keeping the shadowed definitions as layers when `keep_shadowed`.
fn stacks_with(resource: &[&[(&str, &str)]], keep_shadowed: bool) -> StackSet {
    use crate::render_controller::responder::Responder;
    use bedrock_addon::load::{
        LoadOptions, RepositoryLoader, RootId, Source, StackLoader, StackOptions,
    };
    use bedrock_addon::pack::{OpenOptions, PackOrigin, WorldPacks};

    let mut responder = Responder::new(Order::Issue);
    let mut list = Vec::new();
    for (index, files) in resource.iter().enumerate() {
        let n = index as u128 + 1;
        if !files.iter().any(|(path, _)| *path == "manifest.json") {
            responder.file(
                1,
                &format!("p{index}/manifest.json"),
                manifest_at(n, "[1, 21, 100]"),
            );
        }
        for (path, text) in *files {
            responder.file(1, &format!("p{index}/{path}"), (*text).to_string());
        }
        list.push(format!(
            r#"{{"pack_id": "{}", "version": [1, 0, 0]}}"#,
            Uuid::from_u128(n)
        ));
    }
    let mut repository = RepositoryLoader::new(
        vec![Source::Directory {
            root: RootId(1),
            origin: PackOrigin::World,
        }],
        OpenOptions::default(),
    );
    let repository = responder.drive(&mut repository);
    let resource = format!("[{}]", list.join(", "));
    let world = WorldPacks::parse(Some(b"[]"), Some(resource.as_bytes())).unwrap();
    let options = LoadOptions {
        #[cfg(feature = "molang")]
        molang: Some(std::sync::Arc::new(
            bedrock_addon::molang::MolangCheck::new(),
        )),
        keep_shadowed,
        ..LoadOptions::default()
    };
    let set = repository.stacks(&world, options);
    let mut loader = StackLoader::new(set, StackOptions::default());
    responder.drive(&mut loader)
}

/// A file defining `controller.render.cow` with `geometry`.
fn cow(geometry: &str) -> String {
    file(&format!(
        r#""controller.render.cow": {{"geometry": "{geometry}", "textures": ["Texture.default"]}}"#
    ))
}

/// The id of the controller `name`.
fn id(name: &str) -> RenderControllerId {
    RenderControllerId::parse(name)
}

/// The findings of `registry` with code `name` and `severity`.
fn found<'r>(
    registry: &'r Registry<RenderController>,
    name: &str,
    severity: Severity,
) -> Vec<&'r Diagnostic> {
    registry
        .diagnostics()
        .filter(|f| f.code.id() == name && f.severity == severity)
        .collect()
}

/// Every finding of `registry`, one line each.
fn all(registry: &Registry<RenderController>) -> Vec<String> {
    registry.diagnostics().map(line).collect()
}

/// The index of the pack a finding is in.
fn pack_of(finding: &Diagnostic) -> Option<usize> {
    finding.location.pack.as_ref().and_then(PackRef::index)
}

/// Two packs defining `controller.render.cow`: `geometry.top` above, `geometry.bottom` below.
fn cow_in_two_packs() -> StackSet {
    let p0 = cow("Geometry.top");
    let p1 = cow("Geometry.bottom");
    stacks(&[
        &[("render_controllers/cow.json", &p0)],
        &[("render_controllers/cow.json", &p1)],
    ])
}

#[test]
fn the_top_pack_s_definition_wins() {
    let set = cow_in_two_packs();
    let registry = set.resource.render_controllers();
    assert_eq!(registry.len(), 1);
    let cow = registry.get(&id("controller.render.cow")).unwrap();
    assert_eq!(cow.geometry.as_str(), "geometry.top");
    assert_eq!(cow.origin().pack.index(), Some(0));
    assert_eq!(cow.origin().key.as_deref(), Some("controller.render.cow"));
}

/// The name folds case like the file does.
#[test]
fn a_controller_is_found_by_its_name_in_any_case() {
    let set = cow_in_two_packs();
    let registry = set.resource.render_controllers();
    assert!(registry.get(&id("Controller.Render.COW")).is_some());
}

/// The replaced definition is told with an information of ours; the game replaces silently.
#[test]
fn the_replaced_definition_is_told_as_shadowed() {
    let set = cow_in_two_packs();
    let registry = set.resource.render_controllers();
    let shadowed = found(registry, "core/render_controller_shadowed", Severity::Info);
    assert_eq!(shadowed.len(), 1, "{:?}", all(registry));
    assert_eq!(pack_of(shadowed[0]), Some(1));
    assert!(found(registry, "core/render_controller_fallback", Severity::Info).is_empty());
}

#[test]
fn one_pack_alone_shadows_nothing() {
    let p0 = cow("Geometry.top");
    let set = stacks(&[&[("render_controllers/cow.json", &p0)]]);
    let registry = set.resource.render_controllers();
    assert!(
        found(registry, "core/render_controller_shadowed", Severity::Info).is_empty(),
        "{:?}",
        all(registry)
    );
    assert_eq!(registry.len(), 1);
}

/// The top pack's controller has no textures, so the game drops it, above a lower pack's that
/// loads.
fn a_failed_cow_above_a_loaded_one() -> StackSet {
    let p0 = file(r#""controller.render.cow": {"geometry": "Geometry.top"}"#);
    let p1 = cow("Geometry.bottom");
    stacks(&[
        &[("render_controllers/cow.json", &p0)],
        &[("render_controllers/cow.json", &p1)],
    ])
}

#[test]
fn a_failed_override_keeps_the_lower_definition() {
    let set = a_failed_cow_above_a_loaded_one();
    let registry = set.resource.render_controllers();
    let cow = registry.get(&id("controller.render.cow")).unwrap();
    assert_eq!(cow.geometry.as_str(), "geometry.bottom");
    assert_eq!(cow.origin().pack.index(), Some(1));
    assert_eq!(registry.rejected().len(), 1);
}

/// The fallback is told with an information of ours at the failed pack, beside the failed
/// controller's own error; the game keeps the lower one silently.
#[test]
fn a_failed_override_is_told_as_a_fallback() {
    let set = a_failed_cow_above_a_loaded_one();
    let registry = set.resource.render_controllers();
    let errors = found(
        registry,
        "render_controller/must_contain_textures",
        Severity::Error,
    );
    assert_eq!(errors.len(), 1, "{:?}", all(registry));
    assert_eq!(
        errors[0].code.to_string(),
        "Render controller must contain textures."
    );
    let fallback = found(registry, "core/render_controller_fallback", Severity::Info);
    assert_eq!(fallback.len(), 1, "{:?}", all(registry));
    assert_eq!(pack_of(fallback[0]), Some(0));
    assert!(found(registry, "core/render_controller_shadowed", Severity::Info).is_empty());
}

#[test]
fn a_failed_controller_with_nothing_below_is_no_fallback() {
    let p0 = file(r#""controller.render.cow": {"geometry": "Geometry.top"}"#);
    let set = stacks(&[&[("render_controllers/cow.json", &p0)]]);
    let registry = set.resource.render_controllers();
    assert!(registry.is_empty());
    assert!(found(registry, "core/render_controller_fallback", Severity::Info).is_empty());
}

#[test]
fn a_refused_file_removes_nothing_below_it() {
    let p0 = cow("Geometry.top").replace("\"textures\"", "\"nope\": 1, \"textures\"");
    let p1 = cow("Geometry.bottom");
    let set = stacks(&[
        &[("render_controllers/cow.json", &p0)],
        &[("render_controllers/cow.json", &p1)],
    ]);
    let registry = set.resource.render_controllers();
    let cow = registry.get(&id("controller.render.cow")).unwrap();
    assert_eq!(cow.geometry.as_str(), "geometry.bottom");
    assert_eq!(
        found(registry, "core/child_not_valid", Severity::Error).len(),
        1
    );
    assert!(found(registry, "core/render_controller_shadowed", Severity::Info).is_empty());
}

#[test]
fn a_controller_without_textures_is_a_rejection_of_the_registry() {
    const TEXT: &str = "Render controller must contain textures.";
    let p0 = file(&format!(
        r#""controller.render.test": {{"geometry": "Geometry.default"}}, {OK}"#
    ));
    let set = stacks(&[&[("render_controllers/a.json", &p0)]]);
    let registry = set.resource.render_controllers();
    assert!(registry.get(&id("controller.render.test")).is_none());
    assert!(registry.get(&id("controller.render.ok")).is_some());
    assert_eq!(registry.rejected().len(), 1);
    assert_eq!(
        registry.rejected()[0].origin.key.as_deref(),
        Some("controller.render.test")
    );
    // The dropped controller's rejection holds its error; its sibling's document does not.
    let rejected: Vec<String> = registry.rejected()[0]
        .diagnostics
        .iter()
        .map(|f| f.code.to_string())
        .collect();
    assert_eq!(rejected, [TEXT]);
    let ok = registry.get(&id("controller.render.ok")).unwrap();
    assert!(ok.diagnostics().is_empty(), "{:?}", ok.diagnostics());
    // Reported once in the registry, at the dropped controller.
    let errors = found(
        registry,
        "render_controller/must_contain_textures",
        Severity::Error,
    );
    assert_eq!(errors.len(), 1, "{:?}", all(registry));
    assert_eq!(
        errors[0].location.json_path.to_string(),
        "render_controllers/controller.render.test/textures"
    );
}

#[test]
fn two_dropped_controllers_each_hold_their_own_findings() {
    let p0 = file(&format!(
        r#""controller.render.a": {{"geometry": "Geometry.default"}}, "controller.render.b": {{"geometry": "Geometry.default"}}, {OK}"#
    ));
    let set = stacks(&[&[("render_controllers/a.json", &p0)]]);
    let registry = set.resource.render_controllers();
    let rejected: Vec<(Option<&str>, Vec<String>)> = registry
        .rejected()
        .iter()
        .map(|r| {
            (
                r.origin.key.as_deref(),
                r.diagnostics
                    .iter()
                    .map(|f| f.location.json_path.to_string())
                    .collect(),
            )
        })
        .collect();
    assert_eq!(
        rejected,
        [
            (
                Some("controller.render.a"),
                vec!["render_controllers/controller.render.a/textures".to_owned()]
            ),
            (
                Some("controller.render.b"),
                vec!["render_controllers/controller.render.b/textures".to_owned()]
            ),
        ]
    );
}

/// Only `.json` files below `render_controllers/` are read, the extension in lower case; the
/// others are told with an information of ours, where the game skips them without a word.
#[test]
fn only_the_json_files_below_render_controllers_are_read() {
    let x = cow("Geometry.x");
    let y = file(OK);
    let set = stacks(&[&[
        ("render_controllers/x.JSON", &x),
        ("render_controllers/x.txt", &x),
        ("render_controllers/sub/y.json", &y),
    ]]);
    let registry = set.resource.render_controllers();
    assert_eq!(registry.len(), 1, "{:?}", all(registry));
    let ok = registry.get(&id("controller.render.ok")).unwrap();
    assert_eq!(ok.origin().path.as_str(), "render_controllers/sub/y.json");
    let ignored = found(registry, "core/ignored_file", Severity::Info);
    let mut paths: Vec<_> = ignored
        .iter()
        .map(|f| f.location.path.as_ref().unwrap().as_str().to_owned())
        .collect();
    paths.sort();
    assert_eq!(
        paths,
        ["render_controllers/x.JSON", "render_controllers/x.txt"]
    );
}

/// Within a pack the files are read in sorted path order, so of two files defining one name
/// the later path wins. Every replacement is a `RenderControllerShadowed` information (the game
/// is silent), inside a pack too.
#[test]
fn of_two_files_of_one_pack_defining_a_name_the_later_path_wins() {
    let a = cow("Geometry.a");
    let b = cow("Geometry.b");
    for files in [
        [
            ("render_controllers/a.json", a.as_str()),
            ("render_controllers/b.json", b.as_str()),
        ],
        [
            ("render_controllers/b.json", b.as_str()),
            ("render_controllers/a.json", a.as_str()),
        ],
    ] {
        let set = stacks(&[&files]);
        let registry = set.resource.render_controllers();
        let cow = registry.get(&id("controller.render.cow")).unwrap();
        assert_eq!(cow.geometry.as_str(), "geometry.b");
        assert_eq!(cow.origin().path.as_str(), "render_controllers/b.json");
        let shadowed = found(registry, "core/render_controller_shadowed", Severity::Info);
        assert_eq!(shadowed.len(), 1, "{:?}", all(registry));
        assert_eq!(
            shadowed[0].location.path.as_ref().unwrap().as_str(),
            "render_controllers/a.json"
        );
        // Nothing but that info: the replacement is no warning. (Without the `molang` feature
        // each file also says its Molang was not checked, which is no finding of the
        // replacement.)
        let told: Vec<String> = registry
            .diagnostics()
            .filter(|finding| finding.code.id() != "core/molang_not_checked")
            .map(line)
            .collect();
        assert_eq!(told.len(), 1, "{told:?}");
        assert!(registry.rejected().is_empty());
    }
}

/// The game registers `controller.render.Foo` under a name its lower-cased references
/// never reach; our registry folds the key, so it resolves here, with the warning.
#[test]
fn a_name_the_game_cannot_resolve_is_registered_folded() {
    let text = "{\"format_version\": \"1.8.0\", \"render_controllers\": {\n// it's\n\"controller.render.Foo\": {\"geometry\": \"geometry.default\", \"textures\": [\"texture.default\"]}}}";
    let set = stacks(&[&[("render_controllers/foo.json", text)]]);
    let registry = set.resource.render_controllers();
    let foo = registry.get(&id("controller.render.foo")).unwrap();
    assert_eq!(foo.origin().key.as_deref(), Some("controller.render.Foo"));
    let warnings = found(
        registry,
        "core/case_folding_disabled_at_line_unresolvable",
        Severity::Info,
    );
    assert_eq!(warnings.len(), 1, "{:?}", all(registry));
}

/// A top pack with a `.json` file in a sub-folder and files that are not read beside it (a
/// `.JSON`, a `.txt`, a picture, a file of another folder), above a pack with a binary file,
/// loaded with the requests answered in every order: the order, the stacks and the paths the
/// load asked for.
fn loads_of_packs_with_files_that_are_not_read() -> Vec<(Order, StackSet, Vec<String>)> {
    let ok = file(OK);
    let top: &[(&str, &[u8])] = &[
        ("render_controllers/x.JSON", ok.as_bytes()),
        ("render_controllers/x.txt", b"a note"),
        ("render_controllers/sub/picture.png", b"\x89PNG"),
        ("render_controllers/sub/y.json", ok.as_bytes()),
        ("render_controllers_old/z.txt", b"elsewhere"),
    ];
    let base: &[(&str, &[u8])] = &[("render_controllers/b.bin", b"\0\0")];
    Order::ALL
        .into_iter()
        .map(|order| {
            let (set, asked) = crate::render_controller::requests::stack_load(
                "resources",
                &[top, base],
                &[Collection::RenderControllers],
                order,
            );
            (order, set, asked)
        })
        .collect()
}

/// A file below `render_controllers/` that is no `.json` file is known from the pack's file
/// list; a stack load never asks for its bytes, in whatever order the requests are answered.
#[test]
fn a_stack_load_asks_for_the_json_files_only() {
    for (order, set, asked) in loads_of_packs_with_files_that_are_not_read() {
        assert_eq!(asked, ["p0/render_controllers/sub/y.json"], "{order:?}");
        assert_eq!(set.resource.render_controllers().len(), 1, "{order:?}");
    }
}

/// The files that are not read are told all the same, lowest pack first and each pack's files
/// in path order.
#[test]
fn the_files_a_stack_load_does_not_read_are_told_lowest_pack_first() {
    for (order, set, _) in loads_of_packs_with_files_that_are_not_read() {
        let registry = set.resource.render_controllers();
        let ignored: Vec<(Option<usize>, &str)> =
            found(registry, "core/ignored_file", Severity::Info)
                .iter()
                .map(|f| (pack_of(f), f.location.path.as_ref().unwrap().as_str()))
                .collect();
        assert_eq!(
            ignored,
            [
                (Some(1), "render_controllers/b.bin"),
                (Some(0), "render_controllers/sub/picture.png"),
                (Some(0), "render_controllers/x.JSON"),
                (Some(0), "render_controllers/x.txt"),
            ],
            "{order:?}"
        );
    }
}

/// Two definitions of one name in the top pack and one below, keeping the shadowed ones.
fn cow_twice_in_the_top_pack_and_once_below() -> StackSet {
    let a = cow("Geometry.a");
    let b = cow("Geometry.b");
    let c = cow("Geometry.c");
    stacks_with(
        &[
            &[
                ("render_controllers/a.json", a.as_str()),
                ("render_controllers/b.json", b.as_str()),
            ],
            &[("render_controllers/c.json", c.as_str())],
        ],
        true,
    )
}

/// The pack's earlier file is the tie's loser, kept as a layer between the winner and the
/// lower pack's definition.
#[test]
fn a_name_defined_twice_in_a_pack_keeps_every_definition_as_a_layer() {
    let set = cow_twice_in_the_top_pack_and_once_below();
    let registry = set.resource.render_controllers();
    let layers: Vec<(Option<usize>, &str)> = registry
        .layers(&id("controller.render.cow"))
        .map(|d| (d.origin().pack.index(), d.origin().path.as_str()))
        .collect();
    assert_eq!(
        layers,
        [
            (Some(0), "render_controllers/b.json"),
            (Some(0), "render_controllers/a.json"),
            (Some(1), "render_controllers/c.json"),
        ]
    );
}

#[test]
fn the_shadowed_definitions_of_a_name_are_told_lowest_pack_first() {
    let set = cow_twice_in_the_top_pack_and_once_below();
    let registry = set.resource.render_controllers();
    let shadowed: Vec<(Option<usize>, &str)> =
        found(registry, "core/render_controller_shadowed", Severity::Info)
            .into_iter()
            .map(|f| (pack_of(f), f.location.path.as_ref().unwrap().as_str()))
            .collect();
    assert_eq!(
        shadowed,
        [
            (Some(1), "render_controllers/c.json"),
            (Some(0), "render_controllers/a.json"),
        ]
    );
}

/// One large file through a stack costs time linear in its size: the load and the registry of
/// 5 000 and of 20 000 controllers with a finding each, the text built before the clock starts
/// and what was loaded checked after it stops.
#[test]
fn a_registry_of_many_controllers_with_findings_loads_in_linear_time() {
    assert_linear_timed_at(
        "a registry of controllers with a warning each",
        5_000,
        |entries| {
            let mut controllers = String::new();
            for n in 0..entries {
                write!(
                    controllers,
                    r#""controller.render.c{n}": {{"geometry": "geometry.default", "textures": ["array.missing[0]"]}},"#
                )
                .unwrap();
            }
            controllers.pop();
            let text = file(&controllers);
            let (set, took) = timed(|| {
                let set = stacks(&[&[("render_controllers/big.json", text.as_str())]]);
                set.resource.render_controllers();
                set
            });
            let registry = set.resource.render_controllers();
            assert_eq!(registry.len(), entries);
            let last = registry
                .get(&RenderControllerId::parse(format!(
                    "controller.render.c{}",
                    entries - 1
                )))
                .unwrap();
            // Each controller carries its own finding.
            assert_eq!(
                count(
                    last.diagnostics(),
                    "core/unresolved_reference",
                    Severity::Info
                ),
                1
            );
            assert_eq!(
                registry
                    .diagnostics()
                    .filter(|f| f.code.id() == "core/unresolved_reference")
                    .count(),
                entries
            );
            took
        },
    );
}
