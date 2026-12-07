//! The beta `format_version`: the Beta APIs toggle it needs, the gate of a binary item, and a
//! beta file read as a stable item.

use bedrock_addon_core::document::Content;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_item::{Beta, Item};

use crate::item::common::*;

/// The refusal of `text` read as a beta item with `cx`.
#[track_caller]
fn beta_refused(text: &str, cx: &LoadContext) -> bedrock_addon_core::diagnostic::Diagnostics {
    match Beta::parse(&PackPath::from_static("items/x.json"), text.as_bytes(), cx) {
        Ok(_) => panic!("loaded"),
        Err(rejected) => rejected.diagnostics,
    }
}

#[test]
fn a_beta_document_needs_the_beta_apis() {
    let d = beta_refused(&sounds("beta", "record.cat"), &third_party());
    assert!(has(&d, |c| matches!(c.id(), "core/beta_documents")));
}

/// A JSON item's beta `format_version` passes `validateParsedVersion` with the Beta APIs
/// toggle alone; a base-game pack without it is refused with the version text.
#[test]
fn a_json_beta_item_needs_the_beta_apis_even_in_a_base_game_pack() {
    let mut base = third_party();
    base.is_base_game_pack = true;
    let d = beta_refused(&sounds("beta", "record.cat"), &base);
    assert!(has(&d, |c| matches!(c.id(), "core/beta_documents")));
    finding(
        &d,
        "core/beta_documents",
        "format_version",
        "Turn on the Beta APIs toggle in settings to allow beta documents.",
    );
}

/// The context of a binary (MCB) item.
fn mcb(mut cx: LoadContext) -> LoadContext {
    cx.source = bedrock_addon_core::load::DocumentSource::Mcb;
    cx
}

/// A binary (MCB) item skips `upgradeJson` and meets the version check of
/// `CerealParser<Beta::ItemDocument>::doParse`.
#[test]
fn an_mcb_beta_item_outside_a_base_game_pack_and_without_the_beta_apis_is_refused() {
    let d = beta_refused(&sounds("beta", "record.cat"), &mcb(third_party()));
    finding(
        &d,
        "core/beta_format_version",
        "format_version",
        "Using a beta format_version is only allowed for base packs, when the BetaApis toggle is enabled, or when an experiment declared by the beta schema is enabled.",
    );
}

/// The version check of a binary item passes a base-game pack or the toggle.
#[test]
fn an_mcb_beta_item_loads_in_a_base_game_pack_or_with_the_beta_apis() {
    let mut base = third_party();
    base.is_base_game_pack = true;
    for cx in [mcb(base), mcb(beta_apis())] {
        Beta::parse(
            &PackPath::from_static("items/x.json"),
            sounds("beta", "record.cat").as_bytes(),
            &cx,
        )
        .unwrap_or_else(|r| panic!("{:#?}", r.diagnostics));
    }
}

/// The same content at 1.26.30 stops at the newest stable struct, the toggle on or not.
#[test]
fn a_stable_version_is_read_as_stable_with_the_beta_apis_on() {
    let stable = Item::parse(
        &PackPath::from_static("items/x.json"),
        sounds("1.26.30", "record.cat").as_bytes(),
        &beta_apis(),
    )
    .unwrap();
    assert!(!stable.version().beta);
}

/// A beta file read as an `Item` (`Content::parse`, which keeps only a stable item) is refused
/// with the shared "no parser available" for `beta`, told in its file, as every single-type
/// read refuses one.
#[test]
fn a_beta_file_read_as_an_item_is_refused_in_its_file() {
    use bedrock_addon_core::pack_identity::PackRef;

    let path = PackPath::new("items/x.json").unwrap();
    let text = r#"{"format_version": "beta", "minecraft:item": {"description": {"identifier": "demo:x"}, "components": {"minecraft:max_stack_size": 2}}}"#;
    let refused = <Item as Content>::parse(&path, text.as_bytes(), &beta_apis()).unwrap_err();
    let refusal = refused
        .diagnostics
        .iter()
        .find(|d| matches!(d.code.id(), "core/no_parser_for_version"))
        .unwrap_or_else(|| panic!("{:#?}", refused.diagnostics));
    assert_eq!(
        refusal.code,
        bedrock_addon_core::diagnostic::codes::NO_PARSER_FOR_VERSION.with(["beta"]),
        "{refusal:?}"
    );
    assert_eq!(refusal.location.pack, Some(PackRef::app_data()));
    assert_eq!(refusal.location.path, Some(path));
}
