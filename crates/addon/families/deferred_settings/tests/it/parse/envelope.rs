//! The document envelope every payload shares: the root's two members, the payload member,
//! a text that is no JSON, unknown members and a member written twice.

use bedrock_addon_core::document::Content;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_family_deferred_settings::{
    AtmosphereSettings, ColorGradingSettings, CubemapSettings, LightingSettings,
    LocalLightSettings, PbrFallbackSettings, ShadowSettings, WaterSettings,
};
use bedrock_addon_json::Value;

use crate::common::*;

const TWO_MEMBERS: &str =
    "A Minecraft Document must have exactly two members: \"format_version\" and a payload member";

#[test]
fn a_root_with_the_payload_alone_is_not_two_members() {
    every_payload(
        |key| format!(r#"{{"{key}": {{}}}}"#),
        (
            "deferred_settings/member_count_without_version",
            "",
            TWO_MEMBERS,
        ),
    );
}

#[test]
fn a_third_root_member_is_not_two_members() {
    every_payload(
        |key| format!(r#"{{"format_version": "1.21.40", "{key}": {{}}, "extra": 1}}"#),
        ("core/document_member_count", "", TWO_MEMBERS),
    );
}

#[test]
fn three_members_without_a_version_are_not_two_members() {
    every_payload(
        |key| format!(r#"{{"{key}": {{}}, "a": 1, "b": 2}}"#),
        (
            "deferred_settings/member_count_without_version",
            "",
            TWO_MEMBERS,
        ),
    );
}

#[test]
fn two_format_version_members_have_no_payload() {
    every_payload(
        |_| r#"{"format_version": "1.21.40", "format_version": "1.21.40"}"#.to_owned(),
        (
            "core/payload_missing",
            "",
            "The payload of the Minecraft Document is missing",
        ),
    );
}

/// The members are counted as written.
#[test]
fn a_payload_written_twice_makes_three_members() {
    let json = format!(
        r#"{{"format_version": "1.21.80", "{SHADOWS}": {{"texel_size": 4}}, "{SHADOWS}": {{"texel_size": 8}}}}"#
    );
    assert_eq!(
        one_error::<ShadowSettings>(&json),
        finding("core/document_member_count", "", TWO_MEMBERS)
    );
}

#[test]
fn a_foreign_payload_key_is_a_missing_payload() {
    // The game is silent: a release build loads the defaults under "". We refuse the file.
    assert_eq!(
        one_error::<LightingSettings>(r#"{"format_version": "1.21.40", "foo": {}}"#),
        finding(
            "core/payload_under_other_key",
            "",
            "The payload key does not match the expected one. Expected: 'minecraft:lighting_settings'. Actual: 'foo'."
        )
    );
    // Optional below 1.26.20 for water and atmosphere too.
    assert_eq!(
        one_error::<WaterSettings>(r#"{"format_version": "1.26.0", "foo": {}}"#).0,
        "core/payload_under_other_key"
    );
    assert_eq!(
        one_error::<AtmosphereSettings>(r#"{"format_version": "1.21.40", "foo": {}}"#).0,
        "core/payload_under_other_key"
    );
    assert_eq!(
        one_error::<LocalLightSettings>(r#"{"format_version": "1.21.120", "foo": {}}"#),
        finding(
            "core/payload_under_other_key",
            "",
            "The payload key does not match the expected one. Expected: 'minecraft:local_light_settings'. Actual: 'foo'."
        )
    );
}

#[test]
fn a_foreign_payload_key_at_1_26_20_is_a_missing_required_member() {
    assert_eq!(
        at(&[one_error::<WaterSettings>(
            r#"{"format_version": "1.26.20", "foo": {}}"#
        )]),
        [("core/missing_required_field", WATER)]
    );
    assert_eq!(
        at(&[one_error::<AtmosphereSettings>(
            r#"{"format_version": "1.26.20", "foo": {}}"#
        )]),
        [("core/missing_required_field", ATMOSPHERE)]
    );
}

#[test]
fn a_syntax_error_is_the_document_json_text() {
    let (code, path, text) = one_error::<ShadowSettings>(&format!(
        r#"{{"format_version": "1.21.80" "{SHADOWS}": {{}}}}"#
    ));
    assert_eq!((code, path.as_str()), ("core/document_json", ""));
    assert!(
        text.starts_with("Failed to parse the Minecraft Document JSON: "),
        "{text}"
    );
}

#[test]
fn an_empty_file_is_refused() {
    let d = rejects::<ShadowSettings>("");
    assert_eq!(d.iter().count(), 1);
    assert_eq!(at(&errors(&d)), [("core/empty_document", "")]);
}

#[test]
fn a_root_that_is_no_object_is_refused() {
    assert_eq!(
        at(&errors(&rejects::<ShadowSettings>("[]"))),
        [("core/document_json", "")]
    );
}

#[test]
fn a_file_that_is_no_utf_8_is_a_syntax_error() {
    let d = ShadowSettings::parse(
        &bedrock_addon_core::pack_identity::PackPath::from_static("shadows/global.json"),
        &[0xff, 0xfe, 0x00],
        &LoadContext::detached(),
    )
    .unwrap_err()
    .diagnostics;
    assert_eq!(at(&errors(&d)), [("core/syntax", "")]);
}

#[test]
fn a_payload_that_is_no_object_is_a_type_error() {
    for payload in ["[]", "5", r#""x""#, "true"] {
        for key in [
            LIGHTING, WATER, ATMOSPHERE, GRADING, CUBEMAP, SHADOWS, PBR, LOCAL,
        ] {
            let json = format!(
                r#"{{"format_version": "{}", "{key}": {payload}}}"#,
                version_of(key)
            );
            let expected = finding("core/expected_object", key, "expected an object");
            let found = match key {
                LIGHTING => one_error::<LightingSettings>(&json),
                WATER => one_error::<WaterSettings>(&json),
                ATMOSPHERE => one_error::<AtmosphereSettings>(&json),
                GRADING => one_error::<ColorGradingSettings>(&json),
                CUBEMAP => one_error::<CubemapSettings>(&json),
                SHADOWS => one_error::<ShadowSettings>(&json),
                PBR => one_error::<PbrFallbackSettings>(&json),
                _ => one_error::<LocalLightSettings>(&json),
            };
            assert_eq!(found, expected, "{json}");
        }
    }
}

/// The newest version of the payload `key`.
fn version_of(key: &str) -> &'static str {
    match key {
        LIGHTING => "1.26.0",
        WATER | ATMOSPHERE => "1.26.20",
        GRADING => "1.21.90",
        CUBEMAP => "1.21.130",
        SHADOWS => "1.21.80",
        PBR => "1.21.40",
        _ => "1.21.120",
    }
}

#[test]
fn a_member_written_twice_keeps_its_last_value() {
    let document = loads::<ShadowSettings>(&doc(
        "1.21.80",
        SHADOWS,
        r#""texel_size": 4096, "texel_size": 8"#,
    ));
    assert_eq!(document.texel_size, Some(8));
    assert!(
        document.diagnostics().is_empty(),
        "{:?}",
        document.diagnostics()
    );
}

#[test]
fn an_unknown_member_is_kept_with_an_info() {
    // The game is silent: the log of a file that loads is dropped. We say so with an
    // information.
    let document = loads::<ShadowSettings>(&doc(
        "1.21.80",
        SHADOWS,
        r#""shadow_style": "soft_shadows", "mystery": {"a": [1, 2]}, "extra": 3"#,
    ));
    assert_eq!(
        infos(document.diagnostics()),
        [
            finding(
                "core/unrecognized_field",
                "minecraft:shadow_settings/mystery",
                "unrecognized field"
            ),
            finding(
                "core/unrecognized_field",
                "minecraft:shadow_settings/extra",
                "unrecognized field"
            ),
        ]
    );
    assert!(errors(document.diagnostics()).is_empty());
}

#[test]
fn a_deeply_nested_unknown_member_is_kept() {
    // Run once with full debug info too: the readers do not recurse on the depth of the text.
    let depth = 60;
    let nested = format!("{}1{}", "[".repeat(depth), "]".repeat(depth));
    let text = shadows(&format!(r#""texel_size": 8, "deep": {nested}"#));
    let document = loads::<ShadowSettings>(&text);
    assert_eq!(document.texel_size, Some(8));
    assert_eq!(infos(document.diagnostics()).len(), 1);
    assert_eq!(json(&document.to_json().unwrap()), json(&text));
}

#[test]
fn an_unknown_member_nested_beyond_the_reader_s_limit_is_a_syntax_error() {
    let depth = 600;
    let nested = format!("{}1{}", "[".repeat(depth), "]".repeat(depth));
    let d = rejects::<ShadowSettings>(&shadows(&format!(r#""deep": {nested}"#)));
    assert_eq!(at(&errors(&d)), [("core/syntax", "")]);
}

#[test]
fn an_unknown_number_beyond_a_double_is_kept_as_the_largest_finite_one_with_an_info() {
    // Ours: the kept value has no form for `1e999`, and an infinity has none in JSON.
    let text = doc("1.21.80", SHADOWS, BEYOND_A_DOUBLE);
    let document = loads::<ShadowSettings>(&text);
    let key = "minecraft:shadow_settings";
    // Each unknown member, and after it the numbers in it that were replaced, each at its own
    // place in the text.
    let found: Vec<(&str, String, &str)> = document
        .diagnostics()
        .iter()
        .map(|f| {
            let span = f.location.span.expect("a span");
            let (from, len) = (span.offset as usize, span.len as usize);
            (
                f.code.id(),
                f.location.json_path.to_string(),
                &text[from..from + len],
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            ("core/unrecognized_field", format!("{key}/zz"), "1e999"),
            ("core/invalid_value", format!("{key}/zz"), "1e999"),
            (
                "core/unrecognized_field",
                format!("{key}/yy"),
                r#"{"deep": [1, -1e999, {"n": 1e400}], "s": "1e999"}"#
            ),
            ("core/invalid_value", format!("{key}/yy/deep/1"), "-1e999"),
            ("core/invalid_value", format!("{key}/yy/deep/2/n"), "1e400"),
            ("core/unrecognized_field", format!("{key}/ok"), "1e39"),
        ]
    );
    // The three unknown members and the three replaced numbers are all informations of ours
    // (the game is silent on them).
    assert_eq!(warnings(document.diagnostics()).len(), 0);
    assert_eq!(infos(document.diagnostics()).len(), 6);
    assert_eq!(document.extra.get("zz"), Some(&Value::from(f64::MAX)));
    assert_eq!(
        document.extra.get("yy"),
        Some(&json(
            r#"{"deep": [1, -1.7976931348623157e308, {"n": 1.7976931348623157e308}], "s": "1e999"}"#
        ))
    );
    // A number a double holds is kept as written.
    assert_eq!(document.extra.get("ok"), Some(&Value::from(1e39_f64)));
}
