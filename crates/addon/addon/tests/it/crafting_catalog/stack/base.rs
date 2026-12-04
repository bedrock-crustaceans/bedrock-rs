//! Which files of a stack `bp.crafting_catalog()` reads: the base catalogue is the topmost
//! vanilla pack's (or the first pack below it with the file), the files above it are merged on
//! it, the packs below it are never read; and the accessor itself.

use bedrock_addon::diagnostic::{DiagnosticDetail, Severity, codes};
use bedrock_addon::families::crafting_catalog::CategoryName;
use bedrock_addon::pack::{Behavior, PackOrigin, PackStack};

use super::super::stacks::*;

/// How many times the merge told (as an info) that the stack has no base catalogue.
fn no_base_findings(stack: &PackStack<Behavior>) -> usize {
    stack
        .crafting_catalog()
        .diagnostics()
        .filter(|f| {
            f.is(&codes::UNRESOLVED_REFERENCE)
                && matches!(
                    f.detail.as_deref(),
                    Some(DiagnosticDetail::Reference {
                        kind: "base crafting item catalog",
                        ..
                    })
                )
        })
        .inspect(|f| assert_eq!(f.severity, Severity::Info))
        .count()
}

#[test]
fn a_stack_without_any_catalogue_file_is_four_empty_categories_and_no_finding() {
    let stack = stack_of(&[vanilla("vanilla"), addon("a")], registry_options());
    let merged = stack.crafting_catalog();
    assert_eq!(merged.categories.len(), 4);
    let order: Vec<CategoryName> = merged.categories.iter().map(|c| c.category_name).collect();
    assert_eq!(order, CategoryName::ALL);
    assert!(merged.categories.iter().all(|c| c.groups.is_empty()));
    assert_eq!(merged.diagnostics().count(), 0);
    assert!(merged.layers().is_empty());
}

#[test]
fn the_accessor_gives_the_same_collection_on_every_call() {
    let stack = stack_of(&[vanilla("vanilla"), addon("a")], registry_options());
    let merged = stack.crafting_catalog();
    assert!(std::ptr::eq(merged, stack.crafting_catalog()));
}

/// The game stops on a debug assert and loads no catalogue without a base; we merge the files
/// above on an empty one and tell it as an info.
#[test]
fn a_vanilla_pack_without_the_file_is_no_base() {
    let stack = stack_of(
        &[
            vanilla("vanilla"),
            addon("a").catalog(&construction("custom:a", &["minecraft:stone"])),
        ],
        registry_options(),
    );
    assert_eq!(layers(&stack), ["a"]);
    assert_eq!(no_base_findings(&stack), 1);
    assert_eq!(
        groups(stack.crafting_catalog(), CategoryName::Construction),
        ["custom:a"]
    );
}

#[test]
fn the_missing_base_is_told_once_whatever_the_number_of_files() {
    let stack = stack_of(
        &[
            addon("a").catalog(&construction("custom:a", &[])),
            addon("b").catalog(&construction("custom:b", &[])),
        ],
        registry_options(),
    );
    assert_eq!(layers(&stack), ["b", "a"]);
    assert_eq!(no_base_findings(&stack), 1);
    assert_eq!(stack.crafting_catalog().diagnostics().count(), 1);
    assert_eq!(
        groups(stack.crafting_catalog(), CategoryName::Construction),
        ["custom:a", "custom:b"]
    );
}

/// The base is a pack that is both a base-game pack and has the vanilla UUID.
#[test]
fn the_base_needs_the_vanilla_uuid_and_the_base_game_origin() {
    let catalog = construction("custom:a", &[]);
    // The vanilla UUID on a pack the user installed.
    let user = vanilla("lookalike");
    let user = with_origin(user, PackOrigin::User).catalog(&catalog);
    let stack = stack_of(&[user], registry_options());
    assert_eq!(no_base_findings(&stack), 1);
    // A base-game pack with another UUID (an experimental pack, chemistry).
    let other = with_origin(addon("chemistry"), PackOrigin::Package).catalog(&catalog);
    let stack = stack_of(&[other], registry_options());
    assert_eq!(no_base_findings(&stack), 1);
    // Both: the base.
    let stack = stack_of(&[vanilla("vanilla").catalog(&catalog)], registry_options());
    assert_eq!(no_base_findings(&stack), 0);
    assert_eq!(stack.crafting_catalog().diagnostics().count(), 0);
}

/// `spec` with the origin `origin`.
fn with_origin(mut spec: Spec, origin: PackOrigin) -> Spec {
    spec.origin = origin;
    spec
}

#[test]
fn packs_below_the_base_are_never_read() {
    let stack = stack_of(
        &[
            // Below the base: an add-on with a valid file and a vanilla slice with a broken one.
            addon("below").catalog(&construction("custom:below", &[])),
            vanilla("old").catalog("{ not json"),
            vanilla("base").catalog(&construction("custom:base", &[])),
            addon("above").catalog(&construction("custom:above", &[])),
        ],
        registry_options(),
    );
    assert_eq!(layers(&stack), ["above", "base"]);
    let merged = stack.crafting_catalog();
    assert_eq!(
        merged.diagnostics().count(),
        0,
        "{:#?}",
        merged.diagnostics().collect::<Vec<_>>()
    );
    assert_eq!(
        groups(merged, CategoryName::Construction),
        ["custom:base", "custom:above"]
    );
}

#[test]
fn the_topmost_vanilla_slice_with_the_file_is_the_base() {
    let stack = stack_of(
        &[
            vanilla("v1").catalog(&construction("custom:v1", &[])),
            vanilla("v2").catalog(&construction("custom:v2", &[])),
            vanilla("v3"),
            vanilla("v4"),
        ],
        registry_options(),
    );
    assert_eq!(layers(&stack), ["v2"]);
    assert_eq!(no_base_findings(&stack), 0);
}

/// the walk down from the topmost vanilla pack stops at the first pack that
/// has the file, vanilla or not; the vanilla packs below it are not read. No finding.
#[test]
fn a_non_vanilla_pack_between_vanilla_packs_can_be_the_base() {
    let stack = stack_of(
        &[
            vanilla("v1").catalog(&construction("custom:v1", &[])),
            addon("between").catalog(&construction("custom:between", &[])),
            vanilla("v2"),
            addon("top").catalog(&construction("custom:top", &[])),
        ],
        registry_options(),
    );
    assert_eq!(layers(&stack), ["top", "between"]);
    assert_eq!(stack.crafting_catalog().diagnostics().count(), 0);
    assert_eq!(
        groups(stack.crafting_catalog(), CategoryName::Construction),
        ["custom:between", "custom:top"]
    );
}

/// The walk starts at the topmost vanilla pack, not at the top of the stack: an add-on above
/// it with the file is not the base.
#[test]
fn an_add_on_above_the_vanilla_packs_is_not_the_base() {
    let stack = stack_of(
        &[
            vanilla("v1").catalog(&construction("custom:v1", &[])),
            addon("top").catalog(&construction("custom:top", &[])),
        ],
        registry_options(),
    );
    assert_eq!(layers(&stack), ["top", "v1"]);
    assert_eq!(
        groups(stack.crafting_catalog(), CategoryName::Construction),
        ["custom:v1", "custom:top"]
    );
}

#[test]
fn a_base_file_that_fails_to_load_is_still_the_base() {
    let stack = stack_of(
        &[
            vanilla("v0").catalog(&construction("custom:v0", &[])),
            vanilla("v1").catalog(&construction("custom:v1", &[]).replace("1.21.60", "1.21.50")),
            addon("top").catalog(&construction("custom:top", &[])),
        ],
        registry_options(),
    );
    let merged = stack.crafting_catalog();
    assert_eq!(layers(&stack), ["top"]);
    assert_eq!(no_base_findings(&stack), 0);
    let found = found(merged);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(
        (found[0].0.as_str(), found[0].2.as_str()),
        ("crafting_catalog/below_floor", "v1")
    );
    assert_eq!(groups(merged, CategoryName::Construction), ["custom:top"]);
}

#[test]
fn a_file_that_fails_to_load_leaves_the_other_packs_alone() {
    let stack = stack_of(
        &[
            vanilla("base").catalog(&construction("custom:base", &[])),
            addon("broken").catalog(
                r#"{"format_version": "1.21.60", "minecraft:crafting_items_catalog": {}}"#,
            ),
            addon("top").catalog(&construction("custom:top", &[])),
        ],
        registry_options(),
    );
    let merged = stack.crafting_catalog();
    assert_eq!(layers(&stack), ["top", "base"]);
    let found = found(merged);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(
        (found[0].0.as_str(), found[0].1, found[0].2.as_str()),
        ("core/missing_required_field", Severity::Error, "broken")
    );
    assert_eq!(
        groups(merged, CategoryName::Construction),
        ["custom:base", "custom:top"]
    );
}

#[test]
fn only_the_one_path_is_a_catalogue() {
    let catalog = construction("custom:a", &[]);
    let pack = vanilla("vanilla")
        .file("item_catalog/other.json", catalog.clone())
        .file("item_catalog/Crafting_Item_Catalog.json", catalog.clone())
        .file(
            "item_catalog/sub/crafting_item_catalog.json",
            catalog.clone(),
        )
        .file("crafting_item_catalog.json", catalog);
    let stack = stack_of(&[pack], registry_options());
    assert!(layers(&stack).is_empty());
    assert_eq!(stack.crafting_catalog().diagnostics().count(), 0);
}
