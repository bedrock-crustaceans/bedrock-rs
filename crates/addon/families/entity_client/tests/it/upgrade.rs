//! A client entity upgraded step by step to the 1.26.0 shape: the 1.8.0 step, which moves the
//! controller list into `animations` and `scripts.animate`, and the 1.10.0 step, which keeps
//! the string elements of the script lists and lower-cases the scripts below 1.18.20.

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::document::JsonDocument as _;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::vanilla::ActorType;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::testing::{Checks, Run, StepOutput, step_output};
use bedrock_addon_core::versioning::{Upgrade, UpgradeCx, VersionStruct};
use bedrock_addon_family_entity_client::EntityClient;
use bedrock_addon_family_entity_client::history::{self, EntityClientHistory, v1_8_0, v1_10_0};
use bedrock_addon_json::Value;
use bedrock_addon_test_support::json::strict as json;

use crate::common::*;

mod controllers;

mod scripts;

/// The description's path.
const DESCRIPTION: &str = "minecraft:client_entity/description";

/// The value at a `/`-separated path.
fn at<'v>(value: &'v Value, path: &str) -> Option<&'v Value> {
    let mut value = value;
    for step in path.split('/') {
        value = match step.parse::<usize>() {
            Ok(index) if value.is_array() => value.as_array()?.get(index)?,
            _ => value.as_object()?.get(step)?,
        };
    }
    Some(value)
}

/// The string at a `/`-separated path.
fn text_at<'v>(value: &'v Value, path: &str) -> Option<&'v str> {
    at(value, path)?.as_str()
}

fn checks() -> Checks<'static> {
    Checks {
        load: cx(),
        identifier: "demo:x",
        actor_type: ActorType::Mob,
    }
}

/// The 1.8.0 step on `text`.
fn run_1_8(text: &str) -> StepOutput {
    step_output::<v1_8_0::EntityClient>(&json(text), Run::default(), &checks())
        .expect("the 1.8.0 step runs")
}

/// The 1.10.0 step on `text`, as a document written at `version`.
fn run_1_10_at(text: &str, version: FormatVersion) -> StepOutput {
    let run = Run {
        original_version: Some(version),
        skip_section_a: false,
    };
    step_output::<v1_10_0::EntityClient>(&json(text), run, &checks()).expect("the 1.10.0 step runs")
}

/// Parses `text` as written and runs the one step from its struct: the next struct written,
/// and what the step reported.
fn one_step(text: &str, cx: &LoadContext) -> (Value, Diagnostics) {
    let written = loaded(EntityClient::parse_as_written(
        &PackPath::from_static(PATH),
        text.as_bytes(),
        cx,
    ));
    let original_version = written.version().effective;
    let mut diagnostics = Diagnostics::default();
    let mut upgrade = UpgradeCx {
        load: cx,
        original_version,
        identifier: "",
        actor_type: ActorType::Mob,
        skip_section_a: false,
        reading: cx.reading,
        diagnostics: &mut diagnostics,
    };
    let value = match written.into_value() {
        EntityClientHistory::V1_8_0(entity) => entity.upgrade(&mut upgrade).write(),
        EntityClientHistory::V1_10_0(entity) => entity.upgrade(&mut upgrade).write(),
        EntityClientHistory::V1_26_0(entity) => entity.write(),
    };
    (value.unwrap(), diagnostics)
}

#[test]
fn a_document_parsed_as_written_upgrades_to_what_parse_gives() {
    let before = fixture("controllers_to_animate_from_1_8_0.before.json");
    let written = loaded(EntityClient::parse_as_written(
        &PackPath::from_static(PATH),
        before.as_bytes(),
        &cx(),
    ));
    let upgraded = loaded(history::upgrade(written, &cx()));
    let direct = loaded(entity(&before, &cx()));
    assert_eq!(upgraded.value(), direct.value());
    assert_eq!(upgraded.version(), direct.version());
}
