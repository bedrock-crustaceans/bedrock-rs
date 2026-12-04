//! Beta documents: the `"beta"` literal and its spelled-out sentinel, the beta struct, and the
//! permission a family asks for (the Beta APIs toggle, a base-game pack, or always).

use bedrock_addon_core::diagnostic::Code;
use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::versioning::{BETA_VERSION, Loaded};

use crate::versioning::common::{BETA_TOY, beta_cx, load_toy, load_with, the_only_error};
use crate::versioning::toy::Toy;
use crate::versioning::toy_variants::{Open, Stable, ToggleOnly};

/// A beta document in a pack that is not a base-game pack fails without the Beta APIs toggle,
/// with the game's own text.
#[test]
fn a_beta_document_outside_a_base_game_pack_needs_the_beta_apis_toggle() {
    let outcome = load_toy(BETA_TOY);
    assert_eq!(outcome.diagnostics.len(), 1, "{:?}", outcome.diagnostics);
    let code = the_only_error(&outcome);
    assert_eq!(code, Code::from(&core_codes::BETA_FORMAT_VERSION));
    assert_eq!(
        code.to_string(),
        "Using a beta format_version is only allowed for base packs or when the BetaApis toggle is enabled."
    );
}

#[test]
fn a_beta_document_loads_its_beta_struct_with_the_toggle_or_in_a_base_game_pack() {
    let mut base_game = LoadContext::detached();
    base_game.is_base_game_pack = true;
    for cx in [beta_cx(), base_game] {
        let outcome = load_with::<Toy>(BETA_TOY, &cx);
        let Some(Loaded::Beta(beta)) = outcome.value else {
            panic!("a beta value: {:?}", outcome.diagnostics);
        };
        assert_eq!(beta.beta_only, Some(true));
        assert!(outcome.version.beta);
        assert_eq!(outcome.version.parsed_as, BETA_VERSION);
        assert!(!outcome.version.upgraded);
    }
}

#[test]
fn a_family_that_always_permits_beta_loads_it_without_the_toggle() {
    let outcome = load_with::<Open>(BETA_TOY, &LoadContext::detached());
    assert!(
        matches!(outcome.value, Some(Loaded::Beta(_))),
        "{:?}",
        outcome.diagnostics
    );
}

/// The slice is selected before the permission is checked, so a
/// family without a beta struct says "no parser available for version beta" with or without
/// the toggle.
#[test]
fn a_beta_document_without_a_beta_struct_is_unsupported_whatever_the_permission() {
    for cx in [beta_cx(), LoadContext::detached()] {
        let code = the_only_error(&load_with::<Stable>(BETA_TOY, &cx));
        assert_eq!(code, core_codes::NO_PARSER_FOR_VERSION.with(["beta"]));
    }
}

/// `"9999.9999.9999-beta"` is the beta sentinel.
fn spelled_out_sentinel() -> String {
    BETA_TOY.replace(r#""beta""#, r#""9999.9999.9999-beta""#)
}

/// The spelled-out sentinel selects the beta struct, under the beta permission.
#[test]
fn the_spelled_out_sentinel_is_a_beta_document() {
    let outcome = load_with::<Toy>(&spelled_out_sentinel(), &beta_cx());
    assert!(
        matches!(outcome.value, Some(Loaded::Beta(_))),
        "{:?}",
        outcome.diagnostics
    );
    assert!(outcome.version.beta);
}

#[test]
fn the_spelled_out_sentinel_needs_the_beta_permission() {
    assert_eq!(
        the_only_error(&load_toy(&spelled_out_sentinel())).id(),
        "core/beta_format_version"
    );
}

#[test]
fn the_spelled_out_sentinel_has_no_parser_in_a_family_without_a_beta_struct() {
    let code = the_only_error(&load_with::<Stable>(&spelled_out_sentinel(), &beta_cx()));
    assert_eq!(code, core_codes::NO_PARSER_FOR_VERSION.with(["beta"]));
}

/// The game holds the JSON item path's gate too, the toggle alone, with the
/// text "Turn on the Beta APIs toggle in settings to allow beta documents."; a base-game pack
/// does not pass it.
#[test]
fn a_toggle_only_family_refuses_a_base_game_pack_with_the_beta_documents_text() {
    let mut base_game = LoadContext::detached();
    base_game.is_base_game_pack = true;
    let code = the_only_error(&load_with::<ToggleOnly>(BETA_TOY, &base_game));
    assert_eq!(code, Code::from(&core_codes::BETA_DOCUMENTS));
}

#[test]
fn a_toggle_only_family_loads_a_beta_document_with_the_toggle() {
    let outcome = load_with::<ToggleOnly>(BETA_TOY, &beta_cx());
    assert!(
        matches!(outcome.value, Some(Loaded::Beta(_))),
        "{:?}",
        outcome.diagnostics
    );
}
