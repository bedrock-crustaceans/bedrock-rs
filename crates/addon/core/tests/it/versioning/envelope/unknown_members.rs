//! Unknown members and components: kept and told below the payload key, a warning under the
//! game's unstrict error mask, an error that rejects the document under the strict one.

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Code, Severity};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::versioning::Loaded;

use crate::versioning::common::{codes, load_toy, load_with, the_only_error};
use crate::versioning::toy_variants::Masked;

#[test]
fn an_unknown_payload_member_is_kept_and_reported_below_the_payload_key() {
    let outcome = load_toy(
        r#"{"format_version": "1.2.0", "minecraft:toy": {"description": {"identifier": "demo:x", "note": 1}, "extra_member": true}}"#,
    );
    let Some(Loaded::Stable(_)) = outcome.value else {
        panic!("{:?}", outcome.diagnostics);
    };
    let unknown = outcome.diagnostics.unknown();
    let payload = bedrock_addon_json::JsonPath::of_keys(["minecraft:toy"]);
    assert!(unknown.get(&payload, "extra_member").is_some());
    assert!(unknown.get(&payload.child("description"), "note").is_some());
    let paths: Vec<String> = outcome
        .diagnostics
        .iter()
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(
        paths,
        [
            "minecraft:toy/description/note",
            "minecraft:toy/extra_member"
        ]
    );
}

/// Under the game's unstrict error mask an unknown member or component is a warning and the
/// document is kept.
#[test]
fn an_unknown_member_is_a_warning_in_an_unstrict_slice() {
    let text = r#"{"format_version": "1.0.0", "minecraft:toy": {"description": {"identifier": "demo:x", "is_spawnable": true}}}"#;
    let outcome = load_with::<Masked>(text, &LoadContext::detached());
    assert!(outcome.value.is_some(), "{:?}", outcome.diagnostics);
    assert_eq!(
        codes(&outcome),
        [(
            Code::from(&core_codes::UNRECOGNIZED_FIELD),
            Severity::Warning
        )]
    );
}

/// An unknown payload member and an unknown component, each in a toy at 1.2.0, with the code it
/// is told by.
fn unknown_member_and_component() -> [(String, Code); 2] {
    [
        (
            r#"{"description": {"identifier": "demo:x"}, "extra_member": true}"#,
            Code::from(&core_codes::UNRECOGNIZED_FIELD),
        ),
        (
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:foot_size": {}}}"#,
            // The game's own text for a member the schema does not list.
            bedrock_addon_core::diagnostic::cereal::component_not_in_schema(),
        ),
    ]
    .map(|(payload, code)| {
        (
            format!(r#"{{"format_version": "1.2.0", "minecraft:toy": {payload}}}"#),
            code,
        )
    })
}

/// Under the strict mask the unknown member and the unknown component are errors and the
/// document is rejected.
#[test]
fn an_unknown_member_or_component_rejects_a_strict_slice() {
    for (text, code) in unknown_member_and_component() {
        let strict = load_with::<Masked>(&text, &LoadContext::detached());
        assert_eq!(the_only_error(&strict), code, "{text}");
    }
}

/// A family that sets no mask keeps the warning.
#[test]
fn an_unknown_member_or_component_is_a_warning_in_a_family_without_a_mask() {
    for (text, code) in unknown_member_and_component() {
        let default = load_toy(&text);
        assert!(default.value.is_some(), "{:?}", default.diagnostics);
        assert_eq!(codes(&default), [(code, Severity::Warning)], "{text}");
    }
}

/// A root member outside the payload is no member of the struct: not an unknown member, so the
/// strict mask leaves its finding an information of the crate's own (a document without a
/// version).
#[test]
fn a_root_member_outside_the_payload_stays_an_information_in_a_strict_slice() {
    let outcome = load_with::<Masked>(
        r#"{"minecraft:toy": {"description": {"identifier": "demo:x"}}, "third": 3}"#,
        &LoadContext::detached(),
    );
    assert!(outcome.value.is_some(), "{:?}", outcome.diagnostics);
    let unknown: Vec<_> = codes(&outcome)
        .into_iter()
        .filter(|(code, _)| code.id() == "core/unrecognized_field")
        .collect();
    assert_eq!(
        unknown,
        [(Code::from(&core_codes::UNRECOGNIZED_FIELD), Severity::Info)]
    );
}
