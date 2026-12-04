//! Reading one tick list (`functions/tick.json`) into the typed value: the entries it keeps,
//! the entries it reports, and the files it refuses.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Content;
use bedrock_addon_core::id::FunctionPath;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_function::{TickFunction, TickList, codes};

use crate::common::parse_tick;

#[test]
fn a_vanilla_tick_list_equals_the_hand_built_one() {
    // `functions/tick.json` of the GDK test asset pack `ArchivedPackLoadingUnbakedAssets/BP`.
    let parsed = parse_tick("{ \"values\": [\"scriptevent/tick\"] }\n");
    let built = TickList {
        values: vec![TickFunction::new(FunctionPath::parse("scriptevent/tick"))],
        ..TickList::default()
    };
    assert_eq!(parsed, built);
    assert_eq!(parsed.values[0].command_version, 46);
}

#[test]
fn a_tick_entry_that_is_no_string_is_reported_and_not_kept() {
    let path = PackPath::new("functions/tick.json").unwrap();
    let document = TickList::parse(
        &path,
        br#"{"values": ["a", 5, null, {"b": 1}]}"#,
        &LoadContext::detached(),
    )
    .unwrap();
    assert_eq!(document.values.len(), 1);
    let paths: Vec<String> = document
        .diagnostics()
        .iter()
        .map(|finding| {
            assert_eq!(finding.severity, Severity::Warning);
            assert!(finding.code.is(&codes::TICK_NOT_FOUND));
            finding.location.json_path.to_string()
        })
        .collect();
    assert_eq!(paths, ["values/1", "values/2", "values/3"]);
    assert_eq!(
        document.to_json().unwrap(),
        "{\n  \"values\": [\n    \"a\"\n  ]\n}\n"
    );
}

#[test]
fn a_single_tick_list_does_not_resolve_its_names() {
    // Whether `nowhere` is a function is a question for a stack.
    let path = PackPath::new("functions/tick.json").unwrap();
    let document = TickList::parse(
        &path,
        br#"{"values": ["nowhere"]}"#,
        &LoadContext::detached(),
    )
    .unwrap();
    assert!(document.diagnostics().is_empty());
    assert_eq!(document.values.len(), 1);
}

#[test]
fn a_rejected_tick_list_is_an_error_for_the_single_file() {
    let path = PackPath::new("functions/tick.json").unwrap();
    for (text, code, at) in [
        ("{", "function/tick_not_json", ""),
        ("", "function/tick_not_json", ""),
        ("{}", "function/tick_no_values", "values"),
        ("null", "function/tick_no_values", "values"),
        (
            "{\"values\": {}}",
            "function/tick_values_not_array",
            "values",
        ),
        (
            "{\"values\": 1}",
            "function/tick_values_not_array",
            "values",
        ),
    ] {
        let rejected =
            TickList::parse(&path, text.as_bytes(), &LoadContext::detached()).expect_err(text);
        let [finding] = rejected.diagnostics.iter().collect::<Vec<_>>()[..] else {
            panic!("{text}: one finding");
        };
        assert_eq!(finding.code.id(), code, "{text}");
        assert_eq!(finding.severity, Severity::Error, "{text}");
        assert_eq!(finding.location.json_path.to_string(), at, "{text}");
        assert_eq!(finding.location.path.as_ref(), Some(&path), "{text}");
    }
}
