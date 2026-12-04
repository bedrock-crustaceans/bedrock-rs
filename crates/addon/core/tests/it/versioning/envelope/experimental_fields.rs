//! Experiment-gated fields of a beta struct, as the game's beta loader binds them.

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::load::{Experiment, LoadContext};
use bedrock_addon_core::schema::Schema;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{
    BETA_VERSION, ComponentTable, ExperimentalField, Family, Loaded, ParseCx, VersionStruct,
    Versioned, check_experimental_fields, read_payload, write_payload,
};
use bedrock_addon_json::Extra;
use bedrock_addon_json::{EncodeError, JsonSlice, Value};

use crate::versioning::common::{beta_cx, load_with, the_only_error};
use crate::versioning::toy::{Toy120, ToyComponent, v1_0_0, v1_1_0};

/// A beta struct with one experiment-gated field: the test component's `experimental_flag`
/// needs the test experiment.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct GatedBeta {
    #[schema(default)]
    pub description: crate::versioning::toy::Description,
    pub components: Option<Value>,
    #[schema(skip)]
    pub extra: Extra,
}

impl Versioned for GatedBeta {
    const VERSION: FormatVersion = BETA_VERSION;
}

const GATED: &[ExperimentalField] = &[ExperimentalField {
    name: "components.puv_beta_load_tests:test_component.experimental_flag",
    experiment: Experiment::TestExperiment,
}];

impl VersionStruct for GatedBeta {
    fn parse(
        payload: JsonSlice<'_>,
        cx: &ParseCx<'_>,
        d: &mut bedrock_addon_core::diagnostic::Diagnostics,
    ) -> Option<Self> {
        let parsed: Self = read_payload(payload, cx, d)?;
        let present = |name: &str| {
            let mut parts = name.split('.');
            let Some("components") = parts.next() else {
                return false;
            };
            let mut value = parsed.components.as_ref();
            for part in parts {
                value = value.and_then(|v| v.as_object()?.get(part));
            }
            value.is_some()
        };
        check_experimental_fields(GATED, present, "minecraft:toy", &cx.at, cx.load, d)
            .then_some(parsed)
    }
    fn write(&self) -> Result<Value, EncodeError> {
        write_payload(self)
    }
}

pub struct Gated;
pub mod gated {
    use super::*;
    bedrock_addon_core::version_chain! {
        family = Gated;
        /// The toy's chain with a gated beta struct.
        pub enum History {
            V1_0_0(v1_0_0::Toy),
            V1_1_0(v1_1_0::Toy),
            V1_2_0(Toy120),
        }
        beta = Beta(GatedBeta);
    }
}
impl Family for Gated {
    const NAME: &'static str = "toy";
    const PAYLOAD_KEY: &'static str = "minecraft:toy";
    const FLOOR: FormatVersion = FormatVersion::new(1, 0, 0);
    type Latest = Toy120;
    type Beta = GatedBeta;
    type Component = ToyComponent;
    type History = gated::History;
    fn components() -> &'static ComponentTable<Self> {
        &ComponentTable::EMPTY
    }
}

/// A beta document of the test component, with or without its experimental field.
fn gated_document(experimental: bool) -> String {
    let flag = if experimental {
        r#", "experimental_flag": true"#
    } else {
        ""
    };
    format!(
        r#"{{"format_version": "beta", "minecraft:toy": {{"description": {{"identifier": "puv_beta_load_tests:test_actor"}}, "components": {{"puv_beta_load_tests:test_component": {{"flag": true{flag}}}}}}}}}"#
    )
}

/// A non-base pack with the Beta APIs and without the experiment fails the beta document with
/// the experimental field, with an entry that names the experiment at the field.
#[test]
fn an_experimental_beta_field_without_its_experiment_is_refused_naming_it() {
    let refused = load_with::<Gated>(&gated_document(true), &beta_cx());
    let code = the_only_error(&refused);
    assert_eq!(
        code,
        core_codes::TURN_ON_TOGGLE.with([
            "field",
            "minecraft:toy.components.puv_beta_load_tests:test_component.experimental_flag",
            "test_experiment",
        ]),
        "the entry names the experiment"
    );
    let error = refused.diagnostics.first_error().expect("the error");
    assert_eq!(
        error.location.json_path.to_string(),
        "minecraft:toy/components/puv_beta_load_tests:test_component/experimental_flag"
    );
}

/// Without the field the experiment is not needed.
#[test]
fn a_beta_document_without_the_experimental_field_needs_no_experiment() {
    assert!(
        load_with::<Gated>(&gated_document(false), &beta_cx())
            .value
            .is_some()
    );
}

#[test]
fn an_experimental_beta_field_loads_with_its_experiment() {
    let mut with: LoadContext = beta_cx();
    with.experiments.insert(Experiment::TestExperiment);
    let loaded = load_with::<Gated>(&gated_document(true), &with);
    assert!(
        matches!(loaded.value, Some(Loaded::Beta(_))),
        "{:?}",
        loaded.diagnostics
    );
}
