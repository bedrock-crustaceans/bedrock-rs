//! The two public stages of `load`: `parse_as_written` (envelope, version, struct
//! selection, parse) and `finish` (upgrade, checks, Molang pass 2, family rules); the payload
//! version fallback; what a step's `UpgradeCx` carries; the older era's
//! `from_only` component enum; Molang through the component map.

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Kind, Severity};
use bedrock_addon_core::document::{ComponentRef, VersionInfo};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::molang::format_molang_version;
use bedrock_addon_core::vanilla::ActorType;
use bedrock_addon_core::version::{FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{
    ComponentTable, Family, Identity, LoadOutcome, Loaded, Parsed, finish, load, member_version,
    parse_as_written,
};
use bedrock_addon_json::JsonSlice;

use crate::versioning::chain::Routed;
use crate::versioning::common::{codes, document, load_toy};
use crate::versioning::toy::{
    Light, Speed, Toy, Toy120, ToyBeta, ToyComponent, history, v1_0_0, v1_1_0,
};
use crate::versioning::toy_variants::{Stable, Strict};

const V100: FormatVersion = FormatVersion::new(1, 0, 0);
const V110: FormatVersion = FormatVersion::new(1, 1, 0);

/// `load` and `finish(parse_as_written)` give the same outcome.
fn same_as_load<F: Family>(text: &str, cx: &LoadContext)
where
    F::Latest: PartialEq + std::fmt::Debug,
    F::Beta: PartialEq + std::fmt::Debug,
{
    let staged: LoadOutcome<F> = finish(parse_as_written::<F>(JsonSlice::new(text), cx), cx);
    let direct: LoadOutcome<F> = load(JsonSlice::new(text), cx);
    assert_eq!(staged.value, direct.value, "{text}");
    assert_eq!(staged.version, direct.version, "{text}");
    assert_eq!(staged.original_version, direct.original_version, "{text}");
    assert_eq!(staged.diagnostics, direct.diagnostics, "{text}");
}

/// A pig at 1.0.3, parsed as written.
fn parsed_pig() -> Parsed<Toy> {
    let text = document(
        "1.0.3",
        r#"{"description": {"identifier": "minecraft:pig"}, "old_speed": 1.0}"#,
    );
    parse_as_written::<Toy>(JsonSlice::new(&text), &LoadContext::detached())
}

#[test]
fn parse_as_written_gives_the_struct_the_version_selects() {
    let parsed = parsed_pig();
    let Some(history::ToyHistory::V1_0_0(floor)) = &parsed.value else {
        panic!("the floor struct: {:?}", parsed.diagnostics);
    };
    assert_eq!(floor.old_speed, Some(1.0));
    assert_eq!(
        parsed.version,
        VersionInfo::new(
            Some(FormatVersion::new(1, 0, 3)),
            false,
            FormatVersion::new(1, 0, 3),
            V100,
            false
        )
    );
    assert!(parsed.diagnostics.is_empty());
    let parsed_version = parsed.value.as_ref().unwrap().parsed_version();
    assert_eq!(parsed_version, V100);
}

#[test]
fn parse_as_written_reads_the_identity_the_actor_type_and_the_payload_path() {
    let parsed = parsed_pig();
    assert_eq!(parsed.identity.identifier.as_deref(), Some("minecraft:pig"));
    assert_eq!(parsed.actor_type, ActorType::Pig);
    assert!(!parsed.skip_upgrades);
    assert_eq!(parsed.at.to_string(), "minecraft:toy");
}

/// `finish` runs the steps and sets `upgraded`.
#[test]
fn finish_runs_the_steps_and_marks_the_document_upgraded() {
    let outcome = finish(parsed_pig(), &LoadContext::detached());
    assert!(outcome.version.upgraded);
    assert!(matches!(outcome.value, Some(Loaded::Stable(_))));
}

#[test]
fn finish_of_parse_as_written_equals_load() {
    let detached = LoadContext::detached();
    let mut beta = LoadContext::detached();
    beta.beta_apis = true;
    let texts = [
        document(
            "1.0.0",
            r#"{"description": {"identifier": "demo:x"}, "old_speed": 1.5, "legacy_flag": true}"#,
        ),
        document(
            "1.1.0-beta.1",
            r#"{"description": {"identifier": "demo:x"}}"#,
        ),
        document(
            "1.2.0",
            r#"{"description": {"identifier": "demo:x"}, "components": {"toy:gated": {"on": true}}}"#,
        ),
        document("0.5.0", r#"{"description": {"identifier": "demo:x"}}"#),
        document("beta", r#"{"description": {"identifier": "demo:x"}}"#),
        r#"{"minecraft:toy": {"description": {"identifier": "demo:x"}}}"#.to_owned(),
        r#"{"format_version": 7}"#.to_owned(),
        String::new(),
    ];
    for text in &texts {
        for cx in [&detached, &beta] {
            same_as_load::<Toy>(text, cx);
            same_as_load::<Strict>(text, cx);
            same_as_load::<Stable>(text, cx);
            same_as_load::<Routed>(text, cx);
        }
    }
}

#[test]
fn parse_as_written_refuses_a_beta_document_without_the_permission() {
    let beta = document("beta", r#"{"description": {"identifier": "demo:x"}}"#);
    let parsed = parse_as_written::<Toy>(JsonSlice::new(&beta), &LoadContext::detached());
    assert!(parsed.value.is_none());
    assert!(parsed.version.beta);
    assert!(
        parsed
            .diagnostics
            .first_error()
            .is_some_and(|e| e.code.id() == "core/beta_format_version")
    );
}

const WITHOUT_A_VERSION: &str = r#"{"minecraft:toy": {"description": {"identifier": "demo:x"}}}"#;

#[test]
fn parse_as_written_refuses_a_missing_version_in_a_rejecting_family() {
    let parsed =
        parse_as_written::<Strict>(JsonSlice::new(WITHOUT_A_VERSION), &LoadContext::detached());
    assert!(parsed.value.is_none());
    assert!(
        parsed
            .diagnostics
            .first_error()
            .is_some_and(|e| e.code.is(&core_codes::NO_VALID_VERSION)),
        "{:?}",
        parsed.diagnostics
    );
}

/// A rejected parse passes through `finish` with its findings.
#[test]
fn finish_passes_a_rejected_parse_through_with_its_findings() {
    let cx = LoadContext::detached();
    let parsed = parse_as_written::<Strict>(JsonSlice::new(WITHOUT_A_VERSION), &cx);
    let outcome = finish(parsed, &cx);
    assert!(outcome.value.is_none());
    assert!(outcome.diagnostics.has_errors());
}

/// A 1.2.0 toy with a `speed` member (the route) and the skip key.
fn routed_and_skipped() -> String {
    document(
        "1.2.0",
        r#"{"description": {"identifier": "demo:x"}, "speed": 1.0, "do_not_upgrade": true}"#,
    )
}

#[test]
fn parse_as_written_takes_the_route() {
    let parsed = parse_as_written::<Routed>(
        JsonSlice::new(&routed_and_skipped()),
        &LoadContext::detached(),
    );
    assert_eq!(parsed.version.parsed_as, V110);
}

#[test]
fn parse_as_written_takes_the_skip_key() {
    let parsed = parse_as_written::<Toy>(
        JsonSlice::new(&routed_and_skipped()),
        &LoadContext::detached(),
    );
    assert!(parsed.skip_upgrades && parsed.skip_section_a());
}

/// A family that reads the payload's own `format_version` when the envelope has none
/// (entity: `minecraft:entity.format_version`).
pub struct PayloadVersioned;
pub mod payload_versioned {
    use super::*;
    bedrock_addon_core::version_chain! {
        family = PayloadVersioned;
        /// The toy's chain with a payload version.
        pub enum History {
            V1_0_0(v1_0_0::Toy),
            V1_1_0(v1_1_0::Toy),
            V1_2_0(Toy120),
        }
        beta = Beta(ToyBeta);
    }
}
impl Family for PayloadVersioned {
    const NAME: &'static str = "toy";
    const PAYLOAD_KEY: &'static str = "minecraft:toy";
    const FLOOR: FormatVersion = V100;
    type Latest = Toy120;
    type Beta = ToyBeta;
    type Component = ToyComponent;
    type History = payload_versioned::History;
    fn components() -> &'static ComponentTable<Self> {
        &ComponentTable::EMPTY
    }
    fn payload_version(payload: JsonSlice<'_>) -> Option<FormatVersionInput> {
        member_version(payload, "format_version")
    }
}

/// A toy whose payload, not its envelope, holds `format_version`.
fn versioned_in_the_payload(version: &str) -> String {
    format!(
        r#"{{"minecraft:toy": {{"format_version": "{version}", "description": {{"identifier": "demo:x"}}}}}}"#
    )
}

/// Below the floor: the floor text, as for an envelope version.
#[test]
fn a_payload_version_below_the_floor_is_refused_as_an_envelope_version() {
    let outcome = load::<PayloadVersioned>(
        JsonSlice::new(&versioned_in_the_payload("0.2.0")),
        &LoadContext::detached(),
    );
    assert!(outcome.value.is_none());
    assert!(
        outcome
            .diagnostics
            .first_error()
            .is_some_and(|e| e.code.is(&core_codes::USE_FORMAT_VERSION))
    );
}

/// Inside the range: parsed by its struct, no missing-version warning.
#[test]
fn the_payload_version_stands_in_for_an_absent_envelope_version() {
    let outcome = load::<PayloadVersioned>(
        JsonSlice::new(&versioned_in_the_payload("1.1.0")),
        &LoadContext::detached(),
    );
    assert!(outcome.value.is_some(), "{:?}", outcome.diagnostics);
    assert_eq!(outcome.version.written, Some(V110));
    assert_eq!(outcome.version.parsed_as, V110);
    assert!(
        !codes(&outcome)
            .iter()
            .any(|(code, _)| code.kind() == Kind::FormatVersion)
    );
}

/// The envelope's version wins when present.
#[test]
fn the_envelope_version_wins_over_the_payload_version() {
    let both = r#"{"format_version": "1.2.0", "minecraft:toy": {"format_version": "1.1.0", "description": {"identifier": "demo:x"}}}"#;
    let outcome = load::<PayloadVersioned>(JsonSlice::new(both), &LoadContext::detached());
    assert_eq!(outcome.version.parsed_as, FormatVersion::new(1, 2, 0));
}

/// Without either version, the floor and the missing-version information.
#[test]
fn without_a_payload_or_envelope_version_the_missing_version_is_told() {
    let outcome =
        load::<PayloadVersioned>(JsonSlice::new(WITHOUT_A_VERSION), &LoadContext::detached());
    assert!(matches!(
        codes(&outcome).first(),
        Some((code, Severity::Info)) if code.is(&core_codes::MISSING_FORMAT_VERSION)
    ));
}

#[test]
fn member_version_reads_a_string_or_three_integers() {
    let read = |text: &str| member_version(JsonSlice::new(text), "format_version");
    assert_eq!(
        read(r#"{"format_version": "1.2.3"}"#).and_then(|v| v.version),
        Some(FormatVersion::new(1, 2, 3))
    );
    assert_eq!(
        read(r#"{"format_version": [1, 2, 3]}"#).and_then(|v| v.version),
        Some(FormatVersion::new(1, 2, 3))
    );
    assert_eq!(read(r#"{"format_version": true}"#), None);
    assert_eq!(read(r"{}"), None);
}

/// `Family::identity` and `Family::actor_type` reach a step's `UpgradeCx`.
#[test]
fn a_step_sees_the_identifier_and_the_actor_type() {
    let seen = |payload: &str| {
        let outcome = load_toy(&document("1.0.0", payload));
        match outcome.value {
            Some(Loaded::Stable(toy)) => toy.upgraded_as,
            other => panic!("{other:?}: {:?}", outcome.diagnostics),
        }
    };
    assert_eq!(
        seen(r#"{"description": {"identifier": "minecraft:pig"}}"#),
        Some(("minecraft:pig".to_owned(), ActorType::Pig))
    );
    assert_eq!(
        seen(r#"{"description": {"identifier": "demo:x", "runtime_identifier": "minecraft:cow"}}"#),
        Some(("demo:x".to_owned(), ActorType::Cow))
    );
    assert_eq!(
        seen(r#"{"description": {"identifier": "demo:x"}}"#),
        Some(("demo:x".to_owned(), ActorType::Mob))
    );
}

/// The floor era's `from_only` enum moves into Latest's map by `From` and
/// `insert_typed`; an unknown key stays unknown.
#[test]
fn the_floor_eras_components_move_into_latests_map() {
    let outcome = load_toy(&document(
        "1.0.0",
        r#"{"description": {"identifier": "demo:x"}, "components": {"toy:speed": {"value": 2.0}, "toy:odd": 1}}"#,
    ));
    let Some(Loaded::Stable(toy)) = &outcome.value else {
        panic!("{:?}", outcome.diagnostics);
    };
    assert_eq!(toy.components.get::<Speed>().map(|s| s.value), Some(2.0));
    let entries: Vec<_> = toy
        .components
        .iter()
        .map(|entry| match entry {
            ComponentRef::Typed {
                name, synthesized, ..
            } => (name.to_owned(), !synthesized),
            ComponentRef::Unknown { name, .. } => (name.to_owned(), false),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        entries,
        [
            ("toy:speed".to_owned(), true),
            ("toy:odd".to_owned(), false),
            ("toy:marker".to_owned(), false),
        ]
    );
}

/// A failing component of the floor era is reported below its key.
#[test]
fn a_failing_component_of_the_floor_era_is_reported_below_its_key() {
    let outcome = load_toy(&document(
        "1.0.0",
        r#"{"description": {"identifier": "demo:x"}, "components": {"toy:speed": {"value": "fast"}}}"#,
    ));
    let finding = outcome.diagnostics.iter().next().expect("a finding");
    assert_eq!(
        finding.location.json_path.to_string(),
        "minecraft:toy/components/toy:speed/value"
    );
}

#[test]
fn a_component_of_latest_converts_into_the_floor_era_s_enum() {
    let v1: v1_0_0::Component = Speed::default().into();
    assert!(matches!(v1, v1_0_0::Component::Speed(_)));
}

/// A 1.2.0 toy whose light has a condition.
fn with_a_light() -> LoadOutcome<Toy> {
    load_toy(&document(
        "1.2.0",
        r#"{"description": {"identifier": "demo:x"}, "components": {"toy:light": {"condition": "q.is_baby"}}}"#,
    ))
}

/// Pass 1 reaches a component's Molang field through the map and the derive's walk.
#[test]
fn molang_pass_one_reaches_a_component_through_the_map() {
    let outcome = with_a_light();
    let Some(Loaded::Stable(toy)) = &outcome.value else {
        panic!("{:?}", outcome.diagnostics);
    };
    let light = toy.components.get::<Light>().expect("light");
    let source = light
        .condition
        .as_ref()
        .and_then(|c| c.source())
        .expect("an expression");
    let document_version = FormatVersionInput::parse("1.2.0").unwrap();
    assert_eq!(
        source.raw_version(),
        Some(format_molang_version(&document_version))
    );
}

/// Pass 2 (here: unchecked) counts a component's expression.
#[test]
fn molang_pass_two_counts_a_component_s_expression() {
    let outcome = with_a_light();
    assert_eq!(
        codes(&outcome),
        [(
            core_codes::MOLANG_NOT_CHECKED.with([1.to_string()]),
            Severity::Info
        )]
    );
}

/// A detached context that compiles Molang.
#[cfg(feature = "molang")]
fn compiling() -> LoadContext {
    let mut cx = LoadContext::detached();
    cx.molang = Some(std::sync::Arc::new(
        bedrock_addon_core::molang::MolangCheck::new(),
    ));
    cx
}

/// With `LoadContext::molang`, pass 2 compiles every field before the family rules; a rejected
/// expression is `InvalidMolang` at its path and rejects the document.
#[cfg(feature = "molang")]
#[test]
fn molang_pass_two_rejects_an_invalid_expression_at_its_path() {
    let cx = compiling();
    let outcome = bedrock_addon_core::versioning::load::<Toy>(
        JsonSlice::new(&document(
            "1.2.0",
            r#"{"description": {"identifier": "demo:x"}, "components": {"toy:light": {"condition": "1 +"}}}"#,
        )),
        &cx,
    );
    let error = outcome.diagnostics.first_error().expect("an error");
    assert!(error.code.id() == "core/invalid_molang", "{:?}", error.code);
    assert_eq!(
        error.location.json_path.to_string(),
        "minecraft:toy/components/toy:light/condition"
    );
    assert!(outcome.value.is_none());
}

/// A valid expression passes the compile without `MolangNotChecked`.
#[cfg(feature = "molang")]
#[test]
fn a_valid_expression_passes_molang_pass_two_silently() {
    let cx = compiling();
    let outcome = bedrock_addon_core::versioning::load::<Toy>(
        JsonSlice::new(&document(
            "1.2.0",
            r#"{"description": {"identifier": "demo:x"}, "components": {"toy:light": {"condition": "1 + 1"}}}"#,
        )),
        &cx,
    );
    assert!(outcome.value.is_some(), "{:?}", outcome.diagnostics);
    assert!(outcome.diagnostics.is_empty(), "{:?}", outcome.diagnostics);
}

// A family that reads a file by hand builds its parse from the value.

/// The pipeline's own parse of a 1.1.0 toy, and a parse built by hand from its value.
fn own_and_built() -> (Parsed<Toy>, Parsed<Toy>) {
    let text = document("1.1.0", r#"{"description": {"identifier": "demo:x"}}"#);
    let own = parse_as_written::<Toy>(JsonSlice::new(&text), &LoadContext::detached());
    let built = Parsed::<Toy>::from_value(
        own.value.clone(),
        own.version.clone(),
        own.written,
        own.at.clone(),
        Diagnostics::default(),
    );
    (own, built)
}

/// The identity, the actor type and the skip key of a parse built from its value take their
/// defaults until the family says otherwise.
#[test]
fn a_parse_built_from_its_value_starts_with_the_default_identity_and_actor() {
    let (_, built) = own_and_built();
    assert_eq!(built.identity, Identity::default());
    assert_eq!(built.actor_type, ActorType::Mob);
    assert!(!built.skip_upgrades);
}

#[test]
fn a_built_parse_takes_the_identity_and_skip_key_it_is_given() {
    let (own, built) = own_and_built();
    let identity = own.identity.clone();
    let built = built
        .with_identity(identity.clone())
        .with_actor(ActorType::Mob, true);
    assert_eq!(built.identity, identity);
    assert!(built.skip_upgrades);
}

/// `finish` takes a parse built by hand as it takes the pipeline's own.
#[test]
fn a_parse_built_from_its_value_finishes_as_the_pipeline_s() {
    let cx = LoadContext::detached();
    let (own, built) = own_and_built();
    let built = built
        .with_identity(own.identity.clone())
        .with_actor(own.actor_type, own.skip_upgrades);
    let (own, built) = (finish(own, &cx), finish(built, &cx));
    assert_eq!(built.value, own.value);
    assert_eq!(built.version, own.version);
    assert_eq!(built.original_version, own.original_version);
}
