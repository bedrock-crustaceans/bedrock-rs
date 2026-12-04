//! The structure walk: `structures/**/*.mcstructure` with the extension compared exactly,
//! top pack first; a Java `.nbt` template is reported in an add-on and left out of a base-game
//! pack, whose bytes a stack load never asks for.

use bedrock_addon::diagnostic::{Severity, codes};
use bedrock_addon::families::structure::Structure;
use bedrock_addon::load::{
    Collection, CollectionSet, LoadOptions, RepositoryLoader, RootId, Source, StackLoader,
    StackOptions,
};
use bedrock_addon::pack::{OpenOptions, Pack, PackOrigin, StackSet, WorldPacks};
use bedrock_addon::storage::PackPath;
use bytes::Bytes;

use super::{broken, found, marked, stack_of, valid};
use crate::structure::pack_common::{Spec, bp};
use crate::structure::responder::{Order, Responder, manifest};

#[test]
fn a_file_at_the_structures_root_is_listed_as_mystructure() {
    let stack = stack_of([bp(1).file("structures/house.mcstructure", valid()).open()]);
    let listed: Vec<_> = stack
        .structures()
        .iter()
        .filter_map(|(path, _)| Structure::id_of(path))
        .map(|id| id.as_str().to_owned())
        .collect();
    assert_eq!(listed, ["mystructure:house"]);
}

#[test]
fn a_broken_top_copy_is_reported_with_its_pack() {
    // Vanilla logs the top copy's error inside its `Loading structure …` scope and tries the
    // next pack; we report the copy's finding with the pack it is in.
    let top = bp(1).file("structures/demo/x.mcstructure", broken()).open();
    let bottom = bp(2)
        .file("structures/demo/x.mcstructure", marked(7))
        .open();
    let stack = stack_of([top, bottom]);
    let structures = stack.structures();
    let findings: Vec<_> = structures.diagnostics().collect();
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert_eq!(findings[0].severity, Severity::Error);
    assert_eq!(findings[0].code.id(), "structure/larger_version");
    assert_eq!(findings[0].location.pack.as_ref().unwrap().name(), "bp 1");
    assert_eq!(structures.rejected().len(), 1);
}

#[test]
fn the_listing_and_the_lookup_are_case_sensitive() {
    // The listing compares the extension exactly; the lookup builds the path exactly. Vanilla
    // on a case-insensitive storage would find `Foo:Bar`; we find it on none.
    let stack = stack_of([bp(1).file("structures/Foo/Bar.MCSTRUCTURE", valid()).open()]);
    assert_eq!(stack.structures().iter().count(), 0);
    assert!(found(&stack, "Foo:Bar").is_none());
}

#[test]
fn files_of_other_extensions_under_structures_are_neither_read_nor_reported() {
    let pack = bp(1)
        .file("structures/notes.json", b"{}")
        .file("structures/ruins/tower.NBT", b"x")
        .file("structures/ruins/tower.nbt.bak", b"x")
        .open();
    let stack = stack_of([pack]);
    assert_eq!(stack.structures().iter().count(), 0);
    assert_eq!(stack.structures().diagnostics().count(), 0);
}

#[test]
fn an_add_on_s_nbt_file_is_ignored_with_an_info() {
    // Vanilla reads `structures/**/*.nbt` from base-game packs only and says nothing; we add
    // one `IgnoredFile` info naming the file.
    let stack = stack_of([bp(1)
        .file("structures/ruins/tower.nbt", b"\x1f\x8b not read")
        .open()]);
    let structures = stack.structures();
    assert_eq!(structures.iter().count(), 0);
    let findings: Vec<_> = structures.diagnostics().collect();
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert!(findings[0].is(&codes::IGNORED_FILE));
    assert_eq!(findings[0].severity, Severity::Info);
    assert_eq!(
        findings[0].location.path.as_ref().unwrap().as_str(),
        "structures/ruins/tower.nbt"
    );
}

/// `spec` opened as a base-game pack.
fn base_game(spec: &Spec) -> Pack {
    let mut files = vec![(
        PackPath::from_static("manifest.json"),
        Bytes::from(spec.manifest()),
    )];
    files.extend(
        spec.files
            .iter()
            .map(|(path, bytes)| (PackPath::from_static(path), Bytes::from_static(bytes))),
    );
    let options = OpenOptions {
        origin: PackOrigin::Package,
        ..OpenOptions::default()
    };
    Pack::from_files(files, &options).expect("the pack opens")
}

#[test]
fn a_base_game_pack_s_nbt_template_is_no_finding() {
    // A base-game pack's `.nbt` templates are vanilla's own jigsaw data.
    let stack = stack_of([base_game(
        &bp(1).file("structures/ruins/tower.nbt", b"\x1f\x8b not read"),
    )]);
    assert_eq!(stack.structures().diagnostics().count(), 0);
}

/// A base-game pack (root 1) and an add-on (root 2), each with one `.nbt` template and one
/// structure file that is no structure.
fn world() -> Responder {
    let mut responder = Responder::new(Order::Issue);
    responder
        .file(1, "vanilla/manifest.json", manifest(1, "data"))
        .file(
            1,
            "vanilla/structures/village/house.nbt",
            &b"\x1f\x8b template"[..],
        )
        .file(1, "vanilla/structures/broken.mcstructure", &b"no nbt"[..])
        .file(2, "addon/manifest.json", manifest(2, "data"))
        .file(
            2,
            "addon/structures/ruins/tower.nbt",
            &b"\x1f\x8b template"[..],
        )
        .file(2, "addon/structures/other.mcstructure", &b"no nbt"[..]);
    responder
}

/// The stacks after a stack load of the structures, and what the responder was asked.
fn load(order: Order) -> (StackSet, Vec<String>) {
    let mut responder = world();
    let mut repository = RepositoryLoader::new(
        vec![
            Source::Directory {
                root: RootId(1),
                origin: PackOrigin::Package,
            },
            Source::Directory {
                root: RootId(2),
                origin: PackOrigin::World,
            },
        ],
        OpenOptions::default(),
    );
    let repository = responder.drive(&mut repository);
    let entries = format!(
        r#"[{{"pack_id": "{}", "version": [1, 0, 0]}}, {{"pack_id": "{}", "version": [1, 0, 0]}}]"#,
        uuid::Uuid::from_u128(2),
        uuid::Uuid::from_u128(1)
    );
    let world = WorldPacks::parse(Some(entries.as_bytes()), None).unwrap();
    let set = repository.stacks(&world, LoadOptions::default());
    assert_eq!(
        set.behavior.packs().count(),
        2,
        "both packs are on the stack"
    );
    let mut responder = responder.reordered(order);
    let before = responder.log.requests.len();
    let options = StackOptions {
        collections: CollectionSet::only([Collection::Structures]),
        ..StackOptions::default()
    };
    let mut loader = StackLoader::new(set, options);
    let set = responder.drive(&mut loader);
    let asked = responder.log.requests[before..]
        .iter()
        .map(|request| format!("{request:?}"))
        .collect();
    (set, asked)
}

#[test]
fn a_base_game_pack_s_nbt_templates_are_never_asked_for() {
    for order in Order::ALL {
        let (_, asked) = load(order);
        let asked_for = |name: &str| asked.iter().filter(|r| r.contains(name)).count();
        assert_eq!(asked_for("house.nbt"), 0, "{order:?}: {asked:#?}");
        // Everything else of the walk is read: the add-on's template (for its info) and both
        // structure files.
        assert_eq!(asked_for("tower.nbt"), 1, "{order:?}: {asked:#?}");
        assert_eq!(asked_for("broken.mcstructure"), 1, "{order:?}");
        assert_eq!(asked_for("other.mcstructure"), 1, "{order:?}");
    }
}

#[test]
fn a_stack_load_reports_the_add_on_s_template_and_no_unloaded_file() {
    for order in Order::ALL {
        let (set, _) = load(order);
        // What the collection reports is what it reported when it read the templates.
        let structures = set.behavior.structures();
        let ignored: Vec<&str> = structures
            .diagnostics()
            .filter(|f| f.code.id() == "core/ignored_file")
            .inspect(|f| assert_eq!(f.severity, Severity::Info))
            .filter_map(|f| {
                f.location
                    .path
                    .as_ref()
                    .map(bedrock_addon::storage::PackPath::as_str)
            })
            .collect();
        assert_eq!(ignored, ["structures/ruins/tower.nbt"], "{order:?}");
        // Nothing of the stack is reported as not loaded: the template is no file of the walk.
        assert!(
            !set.behavior
                .report()
                .iter()
                .any(|f| f.is(&codes::FILE_NOT_LOADED)),
            "{order:?}"
        );
    }
}
