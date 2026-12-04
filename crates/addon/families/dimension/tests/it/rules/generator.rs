//! Part C of the validator: the generator. The game knows `void` alone; any other text is told
//! and the document kept.

use bedrock_addon_core::diagnostic::{Kind, Severity};

use super::{GENERATOR, NO_NAMESPACE};
use crate::common::*;

#[test]
fn only_void_is_a_generator() {
    // 1.26.60 part C: any other text is told and the document kept.
    for generator in ["flat", "Void"] {
        let components = format!(r#""minecraft:generation": {{"generator_type": "{generator}"}}"#);
        let document = loads(&dimension("1.21.60", "minecraft:nether", &components));
        let found: Vec<(&str, String)> = above_info(document.diagnostics())
            .iter()
            .map(|f| (f.code.id(), f.code.to_string()))
            .collect();
        assert_eq!(
            found,
            [("dimension/generator_unsupported", GENERATOR.to_owned())],
            "{generator}"
        );
    }
}

#[test]
fn the_generator_check_runs_after_a_failed_identifier() {
    let components = r#""minecraft:generation": {"generator_type": "flat"}"#;
    let d = rejects(&dimension("1.26.50", "x", components));
    assert_eq!(errors(&d), [custom_failure(NO_NAMESPACE)]);
    let found: Vec<_> = d
        .iter()
        .filter(|f| f.code.kind() == Kind::InvalidValue)
        .collect();
    assert_eq!(found.len(), 2, "{d:#?}");
    // a kept error
    assert_eq!((found[1].severity, found[1].kept), (Severity::Error, true));
    assert_eq!(found[1].code.to_string(), GENERATOR);
}

#[test]
fn part_c_an_unknown_generator_is_told_and_the_document_kept() {
    // The game knows `void` alone as a generator; a miss is a content-log error
    // with no schema error after it, so the file loads: a kept error.
    // case-7 and -12 (the generator a parameter).
    for text in [
        render("case-7", &["1.26.50", "test:custom_dimension", "flat"]),
        render("case-7", &["1.26.50", "minecraft:nether", "Void"]),
        render(
            "case-12",
            &["1.21.60", "minecraft:overworld", "-64", "320", "overworld"],
        ),
    ] {
        let document = loads(&text);
        let found = above_info(document.diagnostics());
        assert_eq!(found.len(), 1, "{text}: {found:#?}");
        assert_eq!((found[0].severity, found[0].kept), (Severity::Error, true));
        assert_eq!(found[0].code.id(), "dimension/generator_unsupported");
        assert_eq!(found[0].code.to_string(), GENERATOR);
        assert_eq!(
            found[0].location.json_path.to_string(),
            "minecraft:dimension/components/minecraft:generation/generator_type"
        );
        assert_eq!(document.components.generation.generator(), None);
    }
}

#[test]
fn the_void_generator_of_the_engine_s_input_is_no_finding() {
    let document = loads(&render("case-7", &["1.21.60", "minecraft:nether", "void"]));
    assert!(above_info(document.diagnostics()).is_empty());
}
