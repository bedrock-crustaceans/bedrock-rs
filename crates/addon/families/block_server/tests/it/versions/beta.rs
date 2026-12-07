//! A `"beta"` block document: the 1.26.70 document with the beta components. The schema binds
//! `minecraft:climbable` behind Upcoming Creator Features, so besides a base-game pack and the
//! Beta APIs that experiment admits the document too.

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Code, Severity, cereal};
use bedrock_addon_core::document::{Content, Document, JsonDocument, Origin};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::{PackPath, PackRef, PackSide};
use bedrock_addon_core::versioning::DocumentRead;
use bedrock_addon_family_block_server::component::{
    AttributeNotification, Climbable, EnvironmentAttributeNotification, StateMapping,
    StateValueMapping,
};
use bedrock_addon_family_block_server::history::BlockFamily;
use bedrock_addon_family_block_server::{Beta, Block};
use bedrock_addon_json::{Value, WriteStyle};

#[allow(unused_imports)]
use crate::common::*;

/// A beta block `demo:x` with `components`.
fn beta_block(components: &str) -> String {
    document(
        "beta",
        &format!(
            r#"{{"description": {{"identifier": "demo:x"}}, "components": {{{components}}}}}"#
        ),
    )
}

/// Reads `text` as a block file of a pack, as a registry reads it.
fn read(text: &str, cx: &LoadContext) -> DocumentRead<BlockFamily> {
    let origin = Origin::file(
        PackRef::app_data(),
        PackSide::Behavior,
        PackPath::from_static("blocks/demo/x.json"),
    );
    Block::read(origin, text.as_bytes(), cx)
}

/// The Beta APIs and Upcoming Creator Features each admit a beta block; without either a pack
/// is refused, the refusal naming the experiment the schema declares.
#[test]
fn a_beta_block_loads_with_the_beta_apis_or_upcoming_creator_features() {
    let text = beta_block(r#""minecraft:friction": 0.4"#);
    let mut beta_apis = context();
    beta_apis.beta_apis = true;
    for cx in [beta_apis, ucf()] {
        let DocumentRead::Beta(Some(identifier), beta) = read(&text, &cx) else {
            panic!("a beta block")
        };
        assert_eq!(identifier, "demo:x");
        assert!(
            !beta.document().diagnostics().has_errors(),
            "{:#?}",
            beta.document().diagnostics()
        );
    }
    let DocumentRead::Rejected(_, refused) = read(&text, &context()) else {
        panic!("refused")
    };
    let errors: Vec<_> = refused
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .map(|d| d.code.clone())
        .collect();
    assert_eq!(
        errors,
        [core_codes::BETA_FORMAT_VERSION_EXPERIMENTS.with(["'upcoming_creator_features'"])]
    );
}

/// A beta block writes back as a beta document that reads as the same block.
#[test]
fn a_beta_block_writes_back_as_a_beta_document() {
    let path = PackPath::from_static("blocks/demo/x.json");
    let text = beta_block(r#""minecraft:friction": 0.4"#);
    let read = Beta::parse(&path, text.as_bytes(), &ucf()).expect("a beta block");
    let mut written = Vec::new();
    read.value()
        .write_json(&mut written, WriteStyle::default())
        .expect("written");
    let again = Beta::parse(&path, &written, &ucf()).expect("read back");
    assert_eq!(again.value(), read.value());
}

/// A beta permutation `condition` `1` with `components`.
fn beta_permutation(components: &str) -> String {
    document(
        "beta",
        &format!(
            r#"{{"description": {{"identifier": "demo:x"}}, "components": {{}},
                "permutations": [{{"condition": "1", "components": {{{components}}}}}]}}"#
        ),
    )
}

/// Reads `text` as a beta block file: the document, or the error findings of its refusal as
/// `(code, path)`.
fn beta(text: &str, cx: &LoadContext) -> Result<Document<Beta>, Vec<(Code, String)>> {
    Beta::parse(
        &PackPath::from_static("blocks/demo/x.json"),
        text.as_bytes(),
        cx,
    )
    .map_err(|refused| {
        refused
            .diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .map(|d| (d.code.clone(), d.location.json_path.to_string()))
            .collect()
    })
}

/// `minecraft:climbable` is bound behind Upcoming Creator Features: with it the component
/// reads, in the base and in a permutation; without it (the Beta APIs admitting the document)
/// the field is refused, naming the experiment, and the block with it.
#[test]
fn climbable_in_a_beta_block_needs_upcoming_creator_features() {
    let mut beta_apis = context();
    beta_apis.beta_apis = true;
    let climbable = r#""minecraft:climbable": {"can_climb": true}"#;
    for (text, at) in [
        (beta_block(climbable), "components"),
        (beta_permutation(climbable), "permutations/0/components"),
    ] {
        let read = beta(&text, &ucf()).unwrap_or_else(|errors| panic!("{at}: {errors:#?}"));
        let block = read.value();
        let components = block
            .permutations
            .first()
            .map_or(&block.components, |p| &p.components);
        assert_eq!(
            components.get::<Climbable>(),
            Some(&Climbable {
                can_climb: true,
                can_hold_position_while_sneaking: None
            })
        );
        let Err(errors) = beta(&text, &beta_apis) else {
            panic!("{at}: loaded without the experiment")
        };
        assert_eq!(
            errors,
            [(
                core_codes::EXPERIMENTAL_FIELD_DISABLED.with(["upcoming_creator_features"]),
                format!("minecraft:block/{at}/minecraft:climbable")
            )]
        );
    }
}

/// No stable document binds the beta components: in a 1.26.70 one each is an unknown
/// component, with the experiment on and in a base-game pack.
#[test]
fn a_beta_component_in_a_stable_document_is_unknown() {
    let mut everything = ucf();
    everything.is_base_game_pack = true;
    for component in [
        r#""minecraft:climbable": {"can_climb": true}"#,
        NOTIFICATION,
    ] {
        let d = rejected(&newest(component), &everything);
        let name = component.split('"').nth(1).unwrap_or_default();
        assert_eq!(
            errors_at(&d, unrecognized_component, &format!("components/{name}")).len(),
            1,
            "{d:#?}"
        );
    }
}

/// An `environment_attribute_notification` with one state mapping.
const NOTIFICATION: &str = r#""minecraft:environment_attribute_notification": {"notifications": [
    {"environment_attribute": "minecraft:is_raining", "states": [
        {"state": "demo:wet", "values": [{"environment_attribute_value": true, "state_value": true}]}]}]}"#;

/// `minecraft:environment_attribute_notification` is bound for base-game packs alone, and a
/// beta permutation refuses it: elsewhere it is an unknown component, in a permutation a key
/// that is not allowed.
#[test]
fn environment_attribute_notification_is_base_game_only_and_refused_in_permutations() {
    let vanilla = |text: String| text.replace("demo:x", "minecraft:x");
    let mut base_game = base_game();
    base_game.beta_apis = true;
    let read = beta(&vanilla(beta_block(NOTIFICATION)), &base_game)
        .unwrap_or_else(|errors| panic!("{errors:#?}"));
    assert_eq!(
        read.value()
            .components
            .get::<EnvironmentAttributeNotification>(),
        Some(&EnvironmentAttributeNotification {
            notifications: vec![AttributeNotification {
                environment_attribute: "minecraft:is_raining".to_owned(),
                states: Some(vec![StateMapping {
                    state: "demo:wet".to_owned(),
                    values: vec![StateValueMapping {
                        environment_attribute_value: Value::from(true),
                        state_value: Value::from(true),
                    }],
                }]),
            }],
        })
    );
    let mut beta_apis = context();
    beta_apis.beta_apis = true;
    let Err(errors) = beta(&beta_block(NOTIFICATION), &beta_apis) else {
        panic!("loaded outside the base game")
    };
    let at = "minecraft:block/components/minecraft:environment_attribute_notification";
    assert!(
        errors
            .iter()
            .any(|(code, path)| unrecognized_component(code) && path == at),
        "{errors:#?}"
    );
    let Err(errors) = beta(&vanilla(beta_permutation(NOTIFICATION)), &base_game) else {
        panic!("loaded in a permutation")
    };
    assert_eq!(
        errors,
        [(
            cereal::key_not_allowed("minecraft:environment_attribute_notification"),
            "minecraft:block/permutations/0/components/minecraft:environment_attribute_notification"
                .to_owned()
        )]
    );
}

/// A beta block of the base game with the notification `component` (the member's value).
fn notification_block(component: &str) -> String {
    beta_block(&format!(
        r#""minecraft:environment_attribute_notification": {component}"#
    ))
    .replace("demo:x", "minecraft:x")
}

/// The game's constraints of `minecraft:environment_attribute_notification`: each of
/// `notifications`, `states` and `values` has at least one entry, the attribute is a namespaced
/// name, and `states` may be left out. Each refusal is an error at the member, which fails the
/// block.
#[test]
fn environment_attribute_notification_is_held_to_the_games_constraints() {
    let state = r#"{"state": "demo:wet", "values": [{"environment_attribute_value": true, "state_value": true}]}"#;
    let notification = |attribute: &str, states: &str| {
        format!(r#"{{"notifications": [{{"environment_attribute": "{attribute}"{states}}}]}}"#)
    };
    let too_small = core_codes::INVALID_VALUE_FORMATTED
        .with([cereal::array_too_small(1).vanilla().expect("a game text")]);
    let namespace = core_codes::INVALID_VALUE_FORMATTED
        .with(["string must be prefixed with a namespace (eg. namespace:value)"]);
    let mut cx = base_game();
    cx.beta_apis = true;
    for (component, refused) in [
        (notification("minecraft:a", ""), None),
        (
            notification("minecraft:a", &format!(r#", "states": [{state}]"#)),
            None,
        ),
        (
            r#"{"notifications": []}"#.to_owned(),
            Some(("notifications", too_small.clone())),
        ),
        (
            notification("minecraft:a", r#", "states": []"#),
            Some(("notifications/0/states", too_small.clone())),
        ),
        (
            notification(
                "minecraft:a",
                r#", "states": [{"state": "demo:wet", "values": []}]"#,
            ),
            Some(("notifications/0/states/0/values", too_small)),
        ),
        (
            notification("is_raining", ""),
            Some(("notifications/0/environment_attribute", namespace.clone())),
        ),
        (
            notification(":a", ""),
            Some(("notifications/0/environment_attribute", namespace.clone())),
        ),
        (
            notification("a:", ""),
            Some(("notifications/0/environment_attribute", namespace)),
        ),
    ] {
        let result = beta(&notification_block(&component), &cx);
        let Some((member, code)) = refused else {
            result.unwrap_or_else(|errors| panic!("{component}: {errors:#?}"));
            continue;
        };
        let at = format!(
            "minecraft:block/components/minecraft:environment_attribute_notification/{member}"
        );
        let Err(errors) = result else {
            panic!("{component}: loaded")
        };
        assert_eq!(errors, [(code, at)], "{component}");
    }
}
