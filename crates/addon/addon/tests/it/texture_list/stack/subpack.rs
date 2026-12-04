//! The rules of a pack with an active subpack, through a stack: the world list selects the
//! subpack `hi`, and the texture group is loaded by a `StackLoader`.

use bedrock_addon::families::texture_list::TextureListMode;
use bedrock_addon::load::{
    Collection, CollectionSet, LoadOptions, RepositoryLoader, RootId, Source, StackLoader,
    StackOptions,
};
use bedrock_addon::pack::{OpenOptions, PackOrigin, StackSet, WorldPacks};

use crate::texture_list::responder::{Order, Responder};

/// The stacks of one resource pack with `files` and the declared subpack `hi` active, after a
/// stack load of the texture group.
fn load(files: &[(&str, &[u8])]) -> StackSet {
    let mut responder = Responder::new(Order::Issue);
    let manifest = crate::texture_list::common::manifest(1, &["hi"]);
    responder.file(1, "rp/manifest.json", manifest.into_bytes());
    for (path, bytes) in files {
        responder.file(1, &format!("rp/{path}"), bytes.to_vec());
    }
    let mut repository = RepositoryLoader::new(
        vec![Source::Directory {
            root: RootId(1),
            origin: PackOrigin::World,
        }],
        OpenOptions::default(),
    );
    let repository = responder.drive(&mut repository);
    let entries = format!(
        r#"[{{"pack_id": "{}", "version": [1, 0, 0], "subpack": "hi"}}]"#,
        uuid::Uuid::from_u128(1)
    );
    let world = WorldPacks::parse(None, Some(entries.as_bytes())).unwrap();
    let set = repository.stacks(&world, LoadOptions::default());
    assert_eq!(set.resource.packs().count(), 1, "the pack is on the stack");
    let options = StackOptions {
        collections: CollectionSet::only([Collection::TextureLists]),
        ..StackOptions::default()
    };
    let mut loader = StackLoader::new(set, options);
    responder.drive(&mut loader)
}

/// The claims of the stack, in order.
fn claims(set: &StackSet) -> Vec<&str> {
    set.resource
        .texture_lists()
        .claims()
        .keys()
        .map(String::as_str)
        .collect()
}

/// A pack whose own list and whose subpack's list each name one of its two images.
fn pack_and_subpack_lists() -> StackSet {
    load(&[
        ("textures/textures_list.json", br#"["textures/a"]"#),
        (
            "subpacks/hi/textures/textures_list.json",
            br#"["textures/b"]"#,
        ),
        ("textures/a.png", b""),
        ("textures/b.png", b""),
    ])
}

// The subpack's elements are appended to the pack's own list. The walk reads the pack's own
// list beside the subpack's (`Walk::shadowed`).
#[test]
fn the_subpack_s_entries_are_appended_to_the_pack_s() {
    let set = pack_and_subpack_lists();
    assert_eq!(
        set.resource.texture_lists().list_mode(0),
        Some(&TextureListMode::List {
            entries: vec!["textures/a".to_owned(), "textures/b".to_owned()]
        })
    );
    assert_eq!(claims(&set), ["textures/a", "textures/b"]);
}

#[test]
fn an_appended_list_that_names_every_image_has_no_finding() {
    let set = pack_and_subpack_lists();
    // The list is complete: no image omitted, and no other finding.
    let found: Vec<String> = set
        .resource
        .texture_lists()
        .diagnostics()
        .map(ToString::to_string)
        .collect();
    assert_eq!(found, [] as [String; 0]);
}

#[test]
fn the_pack_s_list_and_the_subpack_s_are_both_documents_of_the_group() {
    let set = pack_and_subpack_lists();
    // The pack's own, then the subpack's.
    let lists: Vec<&str> = set
        .resource
        .texture_lists()
        .lists
        .iter()
        .map(|list| list.origin().path.as_str())
        .collect();
    assert_eq!(
        lists,
        [
            "textures/textures_list.json",
            "subpacks/hi/textures/textures_list.json"
        ]
    );
}

// When the subpack contributes nothing, the base value is returned unchanged: an empty
// subpack list, and one that is no JSON, leave the pack's list.
#[test]
fn an_empty_or_invalid_subpack_list_keeps_the_pack_s_list() {
    for subpack in [&b"[]"[..], b"}", b"null"] {
        let set = load(&[
            ("textures/textures_list.json", br#"["textures/a"]"#),
            ("subpacks/hi/textures/textures_list.json", subpack),
            ("textures/a.png", b""),
        ]);
        assert_eq!(
            set.resource.texture_lists().list_mode(0),
            Some(&TextureListMode::List {
                entries: vec!["textures/a".to_owned()]
            }),
            "subpack list {:?}",
            String::from_utf8_lossy(subpack)
        );
        assert_eq!(claims(&set), ["textures/a"]);
    }
}

// The omitted images are those of the list the client uses: the pack's entries and the
// subpack's together. An image neither names is omitted, and the finding is on the subpack's
// list (the last one appended); an image the pack's own list names is not.
#[test]
fn the_appended_list_is_incomplete_only_for_an_image_neither_list_names() {
    let set = load(&[
        ("textures/textures_list.json", br#"["textures/a"]"#),
        (
            "subpacks/hi/textures/textures_list.json",
            br#"["textures/b"]"#,
        ),
        ("textures/a.png", b""),
        ("textures/b.png", b""),
        ("textures/c.png", b""),
    ]);
    let textures = set.resource.texture_lists();
    let found: Vec<(String, &str)> = textures
        .diagnostics()
        .map(|d| {
            let path = d.location.path.as_ref().map_or("", |p| p.as_str());
            (bedrock_addon::diagnostic::testing::shown(d), path)
        })
        .collect();
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "core/invalid_value", "{found:?}");
    assert_eq!(found[0].1, "subpacks/hi/textures/textures_list.json");
}

// A pack without a list is scanned, the active subpack's directory first, then the pack's own;
// a path both have is claimed once, at its first place.
#[test]
fn the_scan_claims_the_subpack_s_files_first() {
    let set = load(&[
        ("textures/a.png", b""),
        ("textures/c.png", b""),
        ("subpacks/hi/textures/b.png", b""),
        ("subpacks/hi/textures/c.png", b""),
        ("subpacks/hi/textures/z.png", b""),
    ]);
    assert_eq!(
        set.resource.texture_lists().list_mode(0),
        Some(&TextureListMode::Scan)
    );
    assert_eq!(
        claims(&set),
        ["textures/b", "textures/c", "textures/z", "textures/a"]
    );
}

/// The findings of the pack's own list in the fixture `name` with its subpack `hi` active, each
/// as its code, file and place.
fn own_list_findings(name: &str) -> Vec<(&'static str, String, String)> {
    let files =
        bedrock_addon_test_support::files_below(&crate::texture_list::common::fixture_dir(name));
    let files: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(path, bytes)| (path.as_str(), bytes.as_slice()))
        .collect();
    let set = load(&files);
    let textures = set.resource.texture_lists();
    assert_eq!(
        textures.list_mode(0),
        Some(&TextureListMode::List {
            entries: vec!["textures/b".to_owned()]
        }),
        "the subpack's list stands for the pack's"
    );
    textures
        .diagnostics()
        .map(|d| {
            let path = d.location.path.as_ref().map_or("", |p| p.as_str());
            (
                d.code.id(),
                path.to_owned(),
                d.location.json_path.to_string(),
            )
        })
        .collect()
}

// A subpack list that contributes entries replaces a scalar root's and an object root's
// entries, and the pack's own list is reported all the same.
#[test]
fn a_scalar_root_beside_an_active_subpack_list_is_still_reported() {
    assert_eq!(
        own_list_findings("subpack_beside_a_scalar_root"),
        [(
            "core/invalid_value",
            "textures/textures_list.json".to_owned(),
            String::new()
        )]
    );
}

#[test]
fn an_object_root_beside_an_active_subpack_list_is_still_reported() {
    let own = |code, at: &str| {
        (
            code,
            "textures/textures_list.json".to_owned(),
            at.to_owned(),
        )
    };
    // Its entries, which the client drops for the subpack's, are still checked against the
    // pack's files, which have neither.
    assert_eq!(
        own_list_findings("subpack_beside_an_object_root"),
        [
            own("core/invalid_value", ""),
            own("core/texture_not_found", "0"),
            own("core/texture_not_found", "1"),
        ]
    );
}
