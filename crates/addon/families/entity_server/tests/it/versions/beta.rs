//! A `"beta"` document: when it loads, and what refuses it. The actor is the game's beta-load
//! test actor of 1.26.60 (`puv_beta/move_indoors_beta.json`, the `move_indoors` actor of its
//! test helper at `beta`).

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Content;
use bedrock_addon_core::versioning::Loaded;
use bedrock_addon_family_entity_server::Entity;

use crate::common::{codes, cx, doc, fixture, outcome};

fn beta_actor() -> String {
    fixture("puv_beta/move_indoors_beta.json")
}

/// `BetaActorJson_NonBasePackWithoutBetaApis_FailsToLoad`: refused, with exactly one entry,
/// the game's text.
#[test]
fn a_beta_actor_of_a_pack_without_beta_apis_is_refused_with_one_entry() {
    let refused = outcome(&beta_actor(), &cx());
    assert!(refused.value.is_none());
    let entries: Vec<_> = refused.diagnostics.iter().collect();
    assert_eq!(entries.len(), 1, "{entries:#?}");
    assert_eq!(entries[0].severity, Severity::Error);
    assert_eq!(entries[0].code.id(), "core/beta_format_version");
    assert_eq!(
        entries[0].code.to_string(),
        "Using a beta format_version is only allowed for base packs or when the BetaApis toggle is enabled."
    );
}

/// `BetaActorJson_BasePackWithoutBetaApis_Loads`, `…_BasePackWithBetaApis_Loads`,
/// `…_NonBasePackWithBetaApis_Loads`: the beta document loads as a beta entity.
#[test]
fn a_beta_actor_loads_for_a_base_game_pack_or_with_beta_apis() {
    for (base_game, beta_apis) in [(true, false), (true, true), (false, true)] {
        let mut context = cx();
        context.is_base_game_pack = base_game;
        context.beta_apis = beta_apis;
        let loaded = outcome(&beta_actor(), &context);
        let Some(Loaded::Beta(entity)) = loaded.value else {
            panic!(
                "base {base_game}, beta APIs {beta_apis}: {:#?}",
                loaded.diagnostics
            )
        };
        assert_eq!(
            entity.description.identifier.as_str(),
            "puv_beta_load_tests:test_actor"
        );
    }
}

/// The beta slice is registered with the strict error codes: an unknown member refuses a beta document, as it refuses a stable one.
#[test]
fn an_unknown_member_refuses_a_beta_document() {
    let mut context = cx();
    context.is_base_game_pack = true;
    let text = doc(
        "beta",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:apply_knockback_rules": {"presets": [{"horizontal_power": 0.4, "scale_previous_velocity": 1.0}]}}}"#,
    );
    let refused = crate::common::outcome(&text, &context);
    assert!(refused.value.is_none(), "{:#?}", refused.diagnostics);
    assert_eq!(
        codes(&refused.diagnostics, Severity::Error),
        ["core/unrecognized_field"]
    );
}

/// A beta file read on its own (`Content::parse`, which keeps only a stable entity) is refused
/// with "no parser available" for `beta`, told in its file, as every single-type read
/// refuses one.
#[test]
fn a_beta_file_read_on_its_own_is_refused_in_its_file() {
    use bedrock_addon_core::pack_identity::{PackPath, PackRef};

    let mut context = cx();
    context.is_base_game_pack = true;
    let path = PackPath::new("entities/test.json").unwrap();
    let text = doc(
        "beta",
        r#"{"description": {"identifier": "demo:x"}, "components": {}}"#,
    );
    let refused = <Entity as Content>::parse(&path, text.as_bytes(), &context).unwrap_err();
    let refusal = refused
        .diagnostics
        .iter()
        .find(|d| d.code.id() == "core/no_parser_for_version")
        .unwrap_or_else(|| panic!("{:#?}", refused.diagnostics));
    assert_eq!(
        refusal.code,
        bedrock_addon_core::diagnostic::codes::NO_PARSER_FOR_VERSION.with(["beta"]),
        "{refusal:?}"
    );
    assert_eq!(refusal.location.pack, Some(PackRef::app_data()));
    assert_eq!(refusal.location.path, Some(path));
}

/// `puv_load-2`: a `"beta"` actor whose component (named at run time by the test)
/// has an experimental member `flag`. No component of the shipped game has it: the test
/// registers its own. In the game without that registration, as in the crate, the component is
/// unknown to the strict beta slice, an error, and the actor is refused even from a base-game
/// pack; the "required experiment" text needs the test's component.
#[test]
fn the_engine_s_experimental_field_template_is_refused_for_its_unknown_component() {
    let text = fixture("engine/experimental_field.fmt.txt")
        .replacen("{}", "test:experimental_mob", 1)
        .replacen("{}", "test:experimental_component", 1);
    let mut base_game = cx();
    base_game.is_base_game_pack = true;
    let refused = outcome(&text, &base_game);
    assert!(refused.value.is_none(), "{:#?}", refused.diagnostics);
    assert!(
        refused
            .diagnostics
            .iter()
            .any(|d| d.code.id() == "core/unrecognized_component"
                && d.severity == Severity::Error
                && d.location.json_path.to_string()
                    == "minecraft:entity/components/test:experimental_component"),
        "{:#?}",
        refused.diagnostics
    );
}
