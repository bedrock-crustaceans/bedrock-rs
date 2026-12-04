//! The root of an entity file and its payload: members beside the version and the payload, a
//! payload without a description.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_family_entity_server::Entity;

use crate::common::{codes, cx, doc, outcome, refusing_codes};

/// and: a payload without `description` is skipped. In a pack it is an
/// error; vanilla skips it silently, and its own base-game packs ship two such partial files
/// (`vanilla_1.16.100` and `vanilla_1.17.20` `entities/npc.json`), so a base-game pack gets a
/// warning.
#[test]
fn a_payload_without_description_is_an_information_in_a_base_game_pack() {
    // The game finds no identifier and returns without a log: in a base-game pack the
    // skip is told as an information.
    let text = r#"{ "components": { "minecraft:conditional_bandwidth_optimization": {} } }"#;
    assert_eq!(
        refusing_codes("1.13.0", text, &cx()),
        ["core/missing_identifier"]
    );
    let mut base = cx();
    base.is_base_game_pack = true;
    let outcome = outcome(&doc("1.13.0", text), &base);
    assert!(outcome.value.is_none(), "the entity is skipped");
    assert!(
        codes(&outcome.diagnostics, Severity::Error).is_empty()
            && codes(&outcome.diagnostics, Severity::Warning).is_empty(),
        "{:#?}",
        outcome.diagnostics
    );
    assert_eq!(
        codes(&outcome.diagnostics, Severity::Info),
        ["core/missing_identifier"]
    );
}

/// On the newest-version path, at 1.26.50 a payload without `description` fails the
/// required member (`MissingRequiredField`); in a base-game pack it is a warning
/// and the file is skipped.
#[test]
fn a_newest_payload_without_description_only_warns_in_a_base_game_pack() {
    let text = r#"{ "components": {} }"#;
    assert_eq!(
        refusing_codes("1.26.50", text, &cx()),
        ["core/missing_required_field"]
    );
    let mut base = cx();
    base.is_base_game_pack = true;
    let outcome = outcome(&doc("1.26.50", text), &base);
    assert!(outcome.value.is_none(), "the entity is skipped");
    assert!(
        codes(&outcome.diagnostics, Severity::Error).is_empty(),
        "{:#?}",
        outcome.diagnostics
    );
    assert_eq!(
        codes(&outcome.diagnostics, Severity::Info),
        ["core/missing_required_field"]
    );
}

/// The creaking of the development build (`behavior_packs/vanilla_1.21.50` and
/// `vanilla_1.21.60`): a root `use_beta_features` beside the version and the payload.
fn creaking(flag: &str) -> String {
    format!(
        r#"{{
  "format_version": "1.26.0",
  "use_beta_features": {flag},
  "minecraft:entity": {{
    "description": {{"identifier": "minecraft:creaking", "is_summonable": true, "is_spawnable": true}},
    "components": {{"minecraft:health": {{"value": 1, "max": 1}}}}
  }}
}}"#
    )
}

/// The findings of a load of `text`, as `<code> <severity> <path>`, and whether it loaded.
fn told_at_the_root(text: &str, cx: &LoadContext) -> (Vec<String>, bool) {
    use bedrock_addon_core::document::Content;
    let outcome = Entity::parse(
        &bedrock_addon_core::pack_identity::PackPath::new("entities/creaking.json").unwrap(),
        text.as_bytes(),
        cx,
    );
    let (found, loaded) = match &outcome {
        Ok(document) => (document.diagnostics().clone(), true),
        Err(rejected) => (rejected.diagnostics.clone(), false),
    };
    let said = found
        .iter()
        .map(|f| format!("{} {:?} {}", f.code.id(), f.severity, f.location.json_path))
        .collect();
    (said, loaded)
}

/// 1.26.60 has no `use_beta_features` and no root
/// member count for an entity: the loader takes `format_version` and
/// `minecraft:entity` out of the root and hands
/// the payload alone on, reading no other root member. So a root `use_beta_features`, or any
/// third root member, is passed over and the entity loads, whatever the pack and the toggles.
/// The game says nothing; the crate tells the member as it tells every root member a family
/// never counts (`UnrecognizedField`, an information of the crate's own) and writes the document back without it.
#[test]
fn a_root_member_beside_the_version_and_the_payload_is_passed_over() {
    use bedrock_addon_core::document::Content;
    use bedrock_addon_core::versioning::parse_as_written;
    use bedrock_addon_json::JsonSlice;
    let base_game = {
        let mut cx = cx();
        cx.is_base_game_pack = true;
        cx
    };
    let beta_apis = {
        let mut cx = cx();
        cx.beta_apis = true;
        cx
    };
    let other = creaking("true").replace("use_beta_features", "use_alpha_features");
    for context in [&base_game, &beta_apis, &cx()] {
        for (text, member) in [
            (creaking("true"), "use_beta_features"),
            (creaking("false"), "use_beta_features"),
            (creaking(r#""yes""#), "use_beta_features"),
            (other.clone(), "use_alpha_features"),
        ] {
            let (found, loaded) = told_at_the_root(&text, context);
            assert!(loaded, "{text}\n{found:#?}");
            assert_eq!(
                found,
                [format!("core/unrecognized_field Info {member}")],
                "{text}"
            );
            let parsed = parse_as_written::<Entity>(JsonSlice::new(&text), context);
            assert!(parsed.value.is_some(), "{text}: {:#?}", parsed.diagnostics);
            let document = Entity::parse(
                &bedrock_addon_core::pack_identity::PackPath::new("entities/creaking.json")
                    .unwrap(),
                text.as_bytes(),
                context,
            )
            .unwrap();
            let written = document.to_json().unwrap();
            assert!(!written.contains(member), "{written}");
        }
    }
}

/// The other side: without a member count the two members the loader takes still
/// decide. The plain creaking loads with nothing told at the root, and a root whose third
/// member stands where the payload should is refused for the missing payload, not the count.
#[test]
fn the_uncounted_root_still_needs_its_payload() {
    let plain = creaking("true").replace("  \"use_beta_features\": true,\n", "");
    assert!(!plain.contains("use_beta_features"), "{plain}");
    let (found, loaded) = told_at_the_root(&plain, &cx());
    assert!(loaded, "{found:#?}");
    assert!(found.is_empty(), "{found:#?}");
    let no_payload = creaking("true").replace("\"minecraft:entity\"", "\"minecraft:actor\"");
    let (found, loaded) = told_at_the_root(&no_payload, &cx());
    assert!(!loaded, "{found:#?}");
    assert!(
        found
            .iter()
            .any(|f| f.starts_with("core/missing_payload Error")),
        "{found:#?}"
    );
    assert!(
        !found.iter().any(|f| f.starts_with("MalformedInput")),
        "{found:#?}"
    );
}
