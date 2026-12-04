//! `Structure::find` and `Structure::find_template` over a stack: the primary path
//! `structures/<namespace>/<name>`, the root path of the `mystructure` namespace, and how a
//! copy that fails passes the turn to the packs below.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::families::structure;
use bedrock_addon::families::structure::Structure;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{Behavior, PackStack};
use bedrock_addon::storage::PackPath;

use super::{broken, found, found_in, id, marked, one_index_outside_its_palette, stack_of, valid};
use crate::structure::pack_common::bp;

#[test]
fn a_file_at_the_structures_root_is_found_as_mystructure() {
    let stack = stack_of([bp(1).file("structures/house.mcstructure", valid()).open()]);
    let document = Structure::find(stack.structures(), &id("mystructure:house"))
        .unwrap()
        .expect("found");
    assert_eq!(
        document.origin().path.as_str(),
        "structures/house.mcstructure"
    );
}

#[test]
fn a_nested_file_is_found_by_its_namespaced_identifier() {
    let stack = stack_of([bp(1)
        .file("structures/stuff/towers/diamond.mcstructure", valid())
        .open()]);
    assert!(found(&stack, "stuff:towers/diamond").is_some());
}

#[test]
fn the_mystructure_folder_beats_the_root_in_one_pack() {
    let stack = stack_of([bp(1)
        .file("structures/house.mcstructure", marked(1))
        .file("structures/mystructure/house.mcstructure", marked(2))
        .open()]);
    assert_eq!(
        found_in(&stack, "mystructure:house"),
        Some((2, "structures/mystructure/house.mcstructure".to_owned()))
    );
    assert_eq!(stack.structures().diagnostics().count(), 0);
}

#[test]
fn an_identifier_without_a_namespace_is_refused() {
    let stack = stack_of([bp(1).file("structures/house.mcstructure", valid()).open()]);
    for text in ["house", ":house"] {
        let finding = Structure::find(stack.structures(), &id(text)).unwrap_err();
        assert!(finding.is(&structure::codes::NOT_NAMESPACED), "{text}");
        assert_eq!(finding.severity, Severity::Error);
        assert_eq!(
            finding.code.to_string(),
            format!("Structure '{text}' must be prefixed by a namespace")
        );
    }
}

#[test]
fn a_broken_top_copy_falls_through_to_the_lower_pack() {
    let top = bp(1).file("structures/demo/x.mcstructure", broken()).open();
    let bottom = bp(2)
        .file("structures/demo/x.mcstructure", marked(7))
        .open();
    let stack = stack_of([top, bottom]);
    assert_eq!(
        found_in(&stack, "demo:x"),
        Some((7, "structures/demo/x.mcstructure".to_owned()))
    );
    assert_eq!(
        stack
            .structures()
            .get(&PackPath::from_static("structures/demo/x.mcstructure"))
            .unwrap()
            .origin()
            .pack
            .name(),
        "bp 2"
    );
}

#[test]
fn a_jigsaw_location_drops_its_namespace() {
    let stack = stack_of([bp(1)
        .file("structures/ruins/tower.mcstructure", valid())
        .open()]);
    let structures = stack.structures();
    let template = Structure::find_template(structures, &id("demo:ruins/tower")).expect("found");
    assert_eq!(
        template.origin().path.as_str(),
        "structures/ruins/tower.mcstructure"
    );
    // A location without a namespace, as vanilla's pools write them.
    assert!(Structure::find_template(structures, &id("ruins/tower")).is_some());
    // `/structure load demo:ruins/tower` reads `structures/demo/ruins/tower.mcstructure`.
    assert!(found(&stack, "demo:ruins/tower").is_none());
}

#[test]
fn the_top_valid_copy_of_a_path_wins() {
    let top = bp(1)
        .file("structures/demo/x.mcstructure", marked(1))
        .open();
    let bottom = bp(2)
        .file("structures/demo/x.mcstructure", marked(2))
        .open();
    let stack = stack_of([top, bottom]);
    assert_eq!(
        found_in(&stack, "demo:x"),
        Some((1, "structures/demo/x.mcstructure".to_owned()))
    );
    assert_eq!(stack.structures().diagnostics().count(), 0);
}

#[test]
fn a_pack_whose_primary_copy_fails_does_not_read_its_root_copy() {
    // `_findResource` reads `structures/<name>.mcstructure` only when the pack has no
    // `structures/mystructure/<name>.mcstructure`: the top pack's failed primary copy ends
    // that pack's turn, and the lower pack's primary copy is used.
    let top = bp(1)
        .file("structures/house.mcstructure", marked(1))
        .file("structures/mystructure/house.mcstructure", broken())
        .open();
    let bottom = bp(2)
        .file("structures/mystructure/house.mcstructure", marked(3))
        .open();
    let stack = stack_of([top, bottom]);
    assert_eq!(
        found_in(&stack, "mystructure:house"),
        Some((3, "structures/mystructure/house.mcstructure".to_owned()))
    );
}

#[test]
fn a_higher_packs_root_copy_beats_a_lower_packs_mystructure_copy() {
    let top = bp(1).file("structures/house.mcstructure", marked(1)).open();
    let bottom = bp(2)
        .file("structures/mystructure/house.mcstructure", marked(2))
        .open();
    let stack = stack_of([top, bottom]);
    assert_eq!(
        found_in(&stack, "mystructure:house"),
        Some((1, "structures/house.mcstructure".to_owned()))
    );
    // Another namespace never reads the root.
    assert!(found(&stack, "demo:house").is_none());
}

#[test]
fn a_higher_packs_mystructure_copy_beats_a_lower_packs_root_copy() {
    let top = bp(1)
        .file("structures/mystructure/house.mcstructure", marked(1))
        .open();
    let bottom = bp(2).file("structures/house.mcstructure", marked(2)).open();
    assert_eq!(
        found(&stack_of([top, bottom]), "mystructure:house"),
        Some(1)
    );
}

#[test]
fn another_packs_failed_primary_copy_does_not_hide_a_root_copy() {
    let top = bp(1).file("structures/house.mcstructure", marked(1)).open();
    let bottom = bp(2)
        .file("structures/mystructure/house.mcstructure", broken())
        .open();
    let stack = stack_of([top, bottom]);
    assert_eq!(found(&stack, "mystructure:house"), Some(1));
    // No pack's root copy is hidden behind its own failed primary copy here, so no root copy
    // stands in at the primary path: the collection holds each file once.
    let primary = PackPath::from_static("structures/mystructure/house.mcstructure");
    assert!(stack.structures().get(&primary).is_none());
    assert_eq!(stack.structures().iter().count(), 1);
}

#[test]
fn a_stand_in_is_listed_at_the_primary_path_only_where_a_root_copy_is_hidden() {
    let top = bp(1)
        .file("structures/house.mcstructure", marked(1))
        .file("structures/mystructure/house.mcstructure", broken())
        .file("structures/barn.mcstructure", marked(5))
        .open();
    // `zoo` sorts after `house`: only the root copy of the hidden name stands in.
    let bottom = bp(2)
        .file("structures/house.mcstructure", marked(2))
        .file("structures/barn.mcstructure", marked(6))
        .file("structures/zoo.mcstructure", marked(9))
        .open();
    let stack = stack_of([top, bottom]);
    let structures = stack.structures();
    let mut entries: Vec<(String, i32, String)> = structures
        .iter()
        .map(|(path, d)| {
            (
                path.to_string(),
                d.structure_world_origin[0],
                d.origin().pack.name().to_owned(),
            )
        })
        .collect();
    entries.sort();
    assert_eq!(
        entries,
        [
            (
                "structures/barn.mcstructure".to_owned(),
                5,
                "bp 1".to_owned()
            ),
            (
                "structures/house.mcstructure".to_owned(),
                1,
                "bp 1".to_owned()
            ),
            (
                "structures/mystructure/house.mcstructure".to_owned(),
                2,
                "bp 2".to_owned()
            ),
            (
                "structures/zoo.mcstructure".to_owned(),
                9,
                "bp 2".to_owned()
            ),
        ]
    );
    assert_eq!(found(&stack, "mystructure:barn"), Some(5));
}

#[test]
fn a_root_copy_stands_in_once_however_many_packs_fail_their_primary_copy() {
    let blocked = |n: u128, x: i32| {
        bp(n)
            .file("structures/house.mcstructure", marked(x))
            .file("structures/mystructure/house.mcstructure", broken())
            .open()
    };
    let bottom = bp(3).file("structures/house.mcstructure", marked(3)).open();
    let options = LoadOptions {
        keep_shadowed: true,
        ..LoadOptions::default()
    };
    let stack = PackStack::<Behavior>::of([blocked(1, 1), blocked(2, 2), bottom], options)
        .expect("a behaviour stack");
    let structures = stack.structures();
    let primary = PackPath::from_static("structures/mystructure/house.mcstructure");
    let copies: Vec<i32> = structures
        .layers(&primary)
        .map(|d| d.structure_world_origin[0])
        .collect();
    assert_eq!(copies, [3]);
    assert_eq!(found(&stack, "mystructure:house"), Some(3));
}

#[test]
fn a_loaded_primary_copy_beside_a_root_copy_hides_nothing() {
    // No primary copy failed: the lower pack's root copy does not stand in at the primary path.
    let top = bp(1)
        .file("structures/house.mcstructure", marked(1))
        .file("structures/mystructure/house.mcstructure", marked(2))
        .open();
    let bottom = bp(2).file("structures/house.mcstructure", marked(3)).open();
    let options = LoadOptions {
        keep_shadowed: true,
        ..LoadOptions::default()
    };
    let stack = PackStack::<Behavior>::of([top, bottom], options).expect("a behaviour stack");
    let primary = PackPath::from_static("structures/mystructure/house.mcstructure");
    let copies: Vec<i32> = stack
        .structures()
        .layers(&primary)
        .map(|d| d.structure_world_origin[0])
        .collect();
    assert_eq!(copies, [2]);
    assert_eq!(found(&stack, "mystructure:house"), Some(2));
}

#[test]
fn only_the_mystructure_folder_has_a_root_path() {
    // `mystructure2` merely starts like the default namespace: its failed file hides nothing,
    // and no file of the folder `2` stands in for it.
    let top = bp(1)
        .file("structures/mystructure2/x.mcstructure", broken())
        .file("structures/2/x.mcstructure", marked(1))
        .open();
    let bottom = bp(2).file("structures/2/x.mcstructure", marked(2)).open();
    let stack = stack_of([top, bottom]);
    assert_eq!(found(&stack, "mystructure2:x"), None);
    assert_eq!(found(&stack, "2:x"), Some(1));
    assert_eq!(stack.structures().iter().count(), 1);
}

#[test]
fn another_namespace_never_gets_a_root_copy_in_its_place() {
    // Only `mystructure` reads the root-level path. A failed `structures/demo/x` beside a
    // loaded root `x` hides nothing of `demo:x`, and the lower pack's root `x` does not stand
    // in for it.
    let top = bp(1)
        .file("structures/demo/x.mcstructure", broken())
        .file("structures/x.mcstructure", marked(1))
        .open();
    let bottom = bp(2).file("structures/x.mcstructure", marked(2)).open();
    let stack = stack_of([top, bottom]);
    assert_eq!(found(&stack, "demo:x"), None);
    let primary = PackPath::from_static("structures/demo/x.mcstructure");
    assert!(stack.structures().get(&primary).is_none());
    assert_eq!(stack.structures().iter().count(), 1);
    assert_eq!(found(&stack, "mystructure:x"), Some(1));
}

#[test]
fn another_failed_file_of_the_pack_does_not_hide_its_root_copy() {
    let pack = bp(1)
        .file("structures/house.mcstructure", marked(1))
        .file("structures/mystructure/barn.mcstructure", broken())
        .open();
    assert_eq!(found(&stack_of([pack]), "mystructure:house"), Some(1));
}

/// One pack whose primary copy of `house` fails beside a root copy.
fn one_pack_with_a_failed_primary_copy() -> PackStack<Behavior> {
    let pack = bp(1)
        .file("structures/house.mcstructure", marked(1))
        .file("structures/mystructure/house.mcstructure", broken())
        .open();
    stack_of([pack])
}

#[test]
fn a_pack_whose_only_copies_fail_leaves_the_structure_unfound() {
    let stack = one_pack_with_a_failed_primary_copy();
    assert_eq!(found(&stack, "mystructure:house"), None);
}

#[test]
fn the_jigsaw_lookup_reads_the_root_file_beside_a_failed_primary_copy() {
    // The jigsaw lookup has no `mystructure` rule: the root file is its file.
    let stack = one_pack_with_a_failed_primary_copy();
    let template = Structure::find_template(stack.structures(), &id("x:house")).expect("found");
    assert_eq!(template.structure_world_origin[0], 1);
}

/// A top pack whose primary copy of `house` fails beside a root copy (x 1), a middle pack
/// whose root copy fails, and a bottom pack whose root copy (x 2) loads with one index note.
fn failed_primary_above_two_root_copies() -> PackStack<Behavior> {
    let top = bp(1)
        .file("structures/house.mcstructure", marked(1))
        .file("structures/mystructure/house.mcstructure", broken())
        .open();
    let middle = bp(2).file("structures/house.mcstructure", broken()).open();
    let bottom = bp(3)
        .file(
            "structures/house.mcstructure",
            one_index_outside_its_palette(),
        )
        .open();
    stack_of([top, middle, bottom])
}

#[test]
fn a_lower_packs_root_copy_is_found_below_a_pack_whose_primary_copy_failed() {
    // On failure `StructureManager::load` "continues with the next pack in the stack that has
    // the file"; the next pack has no `mystructure/house`, so its root copy is read. The top
    // pack's own root copy is not (it has the primary path).
    let stack = failed_primary_above_two_root_copies();
    assert_eq!(found(&stack, "mystructure:house"), Some(2));
    let document = Structure::find(stack.structures(), &id("mystructure:house"))
        .unwrap()
        .unwrap();
    assert_eq!(document.origin().pack.name(), "bp 3");
    assert_eq!(
        document.origin().path.as_str(),
        "structures/house.mcstructure"
    );
}

#[test]
fn the_jigsaw_lookup_reads_the_top_packs_root_file_below_a_failed_primary_copy() {
    let stack = failed_primary_above_two_root_copies();
    let template = Structure::find_template(stack.structures(), &id("x:house")).expect("found");
    assert_eq!(template.structure_world_origin[0], 1);
}

#[test]
fn each_file_below_a_failed_primary_copy_is_reported_once() {
    // Two failed copies, one index note.
    let stack = failed_primary_above_two_root_copies();
    let structures = stack.structures();
    assert_eq!(structures.rejected().len(), 2);
    let severities: Vec<Severity> = structures.diagnostics().map(|f| f.severity).collect();
    assert_eq!(
        severities.iter().filter(|s| **s == Severity::Error).count(),
        2
    );
    assert_eq!(
        severities.iter().filter(|s| **s == Severity::Info).count(),
        1
    );
}

#[test]
fn a_lower_packs_primary_copy_still_beats_its_own_root_copy_below_a_failed_pack() {
    let top = bp(1)
        .file("structures/house.mcstructure", marked(1))
        .file("structures/mystructure/house.mcstructure", broken())
        .open();
    let bottom = bp(2)
        .file("structures/house.mcstructure", marked(2))
        .file("structures/mystructure/house.mcstructure", marked(3))
        .open();
    assert_eq!(
        found(&stack_of([top, bottom]), "mystructure:house"),
        Some(3)
    );
}

#[test]
fn a_lower_pack_whose_primary_copy_fails_too_passes_its_turn_as_well() {
    let top = bp(1)
        .file("structures/house.mcstructure", marked(1))
        .file("structures/mystructure/house.mcstructure", broken())
        .open();
    let middle = bp(2)
        .file("structures/house.mcstructure", marked(2))
        .file("structures/mystructure/house.mcstructure", broken())
        .open();
    let bottom = bp(3).file("structures/house.mcstructure", marked(4)).open();
    assert_eq!(
        found(&stack_of([top, middle, bottom]), "mystructure:house"),
        Some(4)
    );
}
