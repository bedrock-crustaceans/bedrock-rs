//! The credits file in a pack stack: a pack's copy is ignored, the game's own copy is read, and
//! the files a resource pack carries in vain are named.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::families::credits::Credits;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{OpenOptions, Pack, PackOrigin, PackStack, Resource};
use bedrock_addon::storage::PackPath;

use super::common::{
    app_data, codes, in_vain, pack_number, shown, stack_of, stack_with, subpack_stacks,
};

const CREDITS: &str = r#"[
  { "section": "Mojang", "disciplines": [
    { "discipline": "Design", "titles": [
      { "title": "Game Designer", "names": ["A. Person", "B. Person"] } ] } ] },
  { "section": "Thanks" }
]"#;

#[test]
fn a_pack_s_credits_are_not_read() {
    let stack = stack_of(&[&[("credits/credits.json", CREDITS)]]);
    let merged = stack.credits();
    assert_eq!(merged.value(), &Credits::default(), "no pack layer is read");
    assert!(merged.layers().is_empty());
    assert_eq!(codes(merged.diagnostics()), []);
}

/// The file is the pack's, carried in vain: the stack says so, not the credits.
#[test]
fn a_pack_s_credits_file_is_named_as_ignored() {
    let stack = stack_of(&[&[("credits/credits.json", CREDITS)]]);
    let vain = in_vain(&stack);
    let found: Vec<_> = vain.iter().collect();
    assert_eq!(
        codes(found.iter().copied()),
        [("core/ignored_file", Severity::Info)]
    );
    assert_eq!(
        found[0].location.path.as_ref().unwrap().as_str(),
        "credits/credits.json"
    );
    assert_eq!(pack_number(found[0], 1), Some(0));
}

#[test]
fn the_stack_s_credits_are_the_game_s_own_copy() {
    let options = app_data(&[("credits/credits.json", CREDITS), ("credits/end.txt", "x")]);
    let stack = stack_with(&[&[("credits/credits.json", b"[]")], &[]], options);
    let merged = stack.credits();
    assert_eq!(merged.sections.len(), 2);
    assert_eq!(merged.layers().len(), 1);
    assert!(merged.layers()[0].origin().pack.is_app_data());
    assert_eq!(codes(merged.diagnostics()), []);
    assert_eq!(
        codes(in_vain(&stack).iter()),
        [("core/ignored_file", Severity::Info)]
    );
}

#[test]
fn a_stack_without_the_game_s_copy_has_no_credits_and_no_finding() {
    let stack = stack_with(&[&[]], LoadOptions::default());
    assert_eq!(stack.credits().value(), &Credits::default());
    assert_eq!(codes(stack.credits().diagnostics()), []);
    assert_eq!(codes(in_vain(&stack).iter()), []);
}

/// The game's own checks are informations of ours, on the app data's copy.
#[test]
fn the_game_s_copy_with_a_root_that_is_no_array_is_an_information() {
    let stack = stack_with(&[&[]], app_data(&[("credits/credits.json", "{}")]));
    assert_eq!(
        stack.credits().diagnostics().map(shown).collect::<Vec<_>>(),
        [(
            "credits/root_not_array",
            Severity::Info,
            "The root must be an array".to_owned()
        )]
    );
}

#[test]
fn the_game_s_copy_that_is_empty_is_an_error() {
    let stack = stack_with(&[&[]], app_data(&[("credits/credits.json", "")]));
    assert_eq!(
        stack.credits().diagnostics().map(shown).collect::<Vec<_>>(),
        [(
            "credits/empty_file",
            Severity::Error,
            "File is not supposed to be empty".to_owned()
        )]
    );
}

#[test]
fn files_only_the_game_s_data_supplies_are_named_as_ignored_in_a_pack() {
    for name in [
        "texture_backwards_compatibility_mapping.json",
        "manifest_publish.json",
        "StarterSeeds.txt",
        "CreativeStarterSeeds.txt",
    ] {
        // Not JSON: the file is named, never parsed.
        let stack = stack_of(&[
            &[("other.txt", "")],
            &[(name, "{ not json")],
            &[("z.txt", "")],
        ]);
        let vain = in_vain(&stack);
        let found: Vec<_> = vain.iter().collect();
        assert_eq!(
            codes(found.iter().copied()),
            [("core/ignored_file", Severity::Info)],
            "{name}"
        );
        assert_eq!(found[0].location.path.as_ref().unwrap().as_str(), name);
        assert_eq!(pack_number(found[0], 3), Some(1), "{name}");
    }
}

#[test]
fn a_file_is_ignored_only_at_the_pack_root_and_by_its_exact_name() {
    for name in [
        "texture_backwards_compatibility_mapping.json",
        "manifest_publish.json",
        "StarterSeeds.txt",
        "CreativeStarterSeeds.txt",
    ] {
        let nested = format!("sub/{name}");
        let near = format!("{name}.bak");
        let stack = stack_of(&[&[(nested.as_str(), ""), (near.as_str(), "")]]);
        assert_eq!(codes(in_vain(&stack).iter()), [], "{name}");
    }
}

#[test]
fn every_ignored_file_of_every_pack_is_named_lowest_pack_first() {
    let stack = stack_of(&[
        &[("StarterSeeds.txt", "1"), ("credits/credits.json", "[]")],
        &[("manifest_publish.json", "{}"), ("StarterSeeds.txt", "2")],
    ]);
    let found: Vec<(usize, String)> = in_vain(&stack)
        .iter()
        .map(|d| {
            (
                pack_number(d, 2).unwrap(),
                d.location.path.as_ref().unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            (0, "credits/credits.json".to_owned()),
            (0, "StarterSeeds.txt".to_owned()),
            (1, "StarterSeeds.txt".to_owned()),
            (1, "manifest_publish.json".to_owned()),
        ]
    );
}

/// The file is named where it lies: a copy inside the active subpack is reported at the
/// subpack's path, not at the pack root.
#[test]
fn a_copy_in_the_active_subpack_is_reported_at_its_own_path() {
    let set = subpack_stacks(&[
        ("subpacks/hi/credits/credits.json", b"[]"),
        ("subpacks/hi/StarterSeeds.txt", b"1"),
        ("manifest_publish.json", b"{}"),
        ("subpacks/hi/persona/a.json", b"{}"),
    ]);
    let found: Vec<String> = in_vain(&set.resource)
        .iter()
        .map(|d| {
            assert_eq!(d.code.id(), "core/ignored_file");
            d.location.path.as_ref().unwrap().to_string()
        })
        .collect();
    assert_eq!(
        found,
        [
            "subpacks/hi/credits/credits.json",
            "subpacks/hi/StarterSeeds.txt",
            "manifest_publish.json",
            "subpacks/hi/persona/a.json",
        ]
    );
}

#[test]
fn a_persona_folder_in_a_resource_pack_is_not_read() {
    let stack = stack_of(&[&[
        ("persona/steve_geo_v5.json", "{}"),
        ("persona/a/b.png", ""),
        ("persona.json", "{}"),
        ("personal/x.json", "{}"),
    ]]);
    let found: Vec<String> = in_vain(&stack)
        .iter()
        .map(|d| {
            assert_eq!(
                (d.code.id(), d.severity),
                ("core/ignored_file", Severity::Info)
            );
            d.location.path.as_ref().unwrap().to_string()
        })
        .collect();
    assert_eq!(found, ["persona/a/b.png", "persona/steve_geo_v5.json"]);
}

/// The client reads the starter seeds from its own (global) resource packs; only a pack that is
/// not the game's own carries them in vain.
#[test]
fn a_base_game_pack_s_starter_seeds_are_the_game_s_own() {
    let files = |n: usize| {
        let mut all = vec![(
            PackPath::from_static("manifest.json"),
            bytes::Bytes::from(super::common::manifest(n, "resources", &[])),
        )];
        for name in [
            "StarterSeeds.txt",
            "CreativeStarterSeeds.txt",
            "manifest_publish.json",
        ] {
            all.push((
                PackPath::new(name).unwrap(),
                bytes::Bytes::from_static(b"1"),
            ));
        }
        all
    };
    let open = |n: usize, origin: PackOrigin| {
        let options = OpenOptions {
            origin,
            ..OpenOptions::default()
        };
        Pack::from_files(files(n), &options).expect("the pack opens")
    };
    // Top first: a world pack above a base-game pack.
    let packs = vec![open(1, PackOrigin::World), open(0, PackOrigin::Package)];
    let stack = PackStack::<Resource>::of(packs, LoadOptions::default()).unwrap();
    let found: Vec<(usize, String)> = in_vain(&stack)
        .iter()
        .map(|d| {
            (
                pack_number(d, 2).unwrap(),
                d.location.path.as_ref().unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            (0, "manifest_publish.json".to_owned()),
            (1, "CreativeStarterSeeds.txt".to_owned()),
            (1, "StarterSeeds.txt".to_owned()),
            (1, "manifest_publish.json".to_owned()),
        ],
        "the game's own pack: only the file nothing reads"
    );
}
