//! The bounds where the rules of the slices change: the null rule and the strict mask start at
//! 1.26.30 (`FIRST_MODERN_SLICE`); the sound members take any name from 1.26.50.

use bedrock_addon_core::diagnostic::Severity;

use crate::item::common::*;

#[test]
fn a_null_member_refuses_an_item_from_1_26_30() {
    let null = r#""minecraft:use_modifiers": {"use_duration": 1.0, "start_sound": null}"#;
    loads(&item("1.26.29", "demo:x", null), &third_party());
    let d = rejects(&item("1.26.30", "demo:x", null), &third_party());
    assert!(
        error_at(
            &d,
            "core/invalid_type",
            "minecraft:item/components/minecraft:use_modifiers/start_sound"
        ),
        "{d:#?}"
    );
}

#[test]
fn an_unknown_member_refuses_an_item_from_1_26_30() {
    let unknown = r#""minecraft:tags": {"tags": ["demo:a"], "note": 1}"#;
    let older = loads(&item("1.26.29", "demo:x", unknown), &third_party());
    assert!(
        older
            .diagnostics()
            .iter()
            .any(|f| f.severity == Severity::Warning
                && f.code.id() == "core/unrecognized_field"
                && f.location.json_path.to_string()
                    == "minecraft:item/components/minecraft:tags/note"),
        "{:#?}",
        older.diagnostics()
    );
    let d = rejects(&item("1.26.30", "demo:x", unknown), &third_party());
    assert!(
        error_at(
            &d,
            "core/unrecognized_field",
            "minecraft:item/components/minecraft:tags/note"
        ),
        "{d:#?}"
    );
}

#[test]
fn a_sound_member_takes_any_name_from_1_26_50() {
    let sound = r#""minecraft:use_modifiers": {"use_duration": 1.0, "start_sound": "demo.custom"}"#;
    let d = rejects(&item("1.26.49", "demo:x", sound), &third_party());
    assert!(
        error_at(
            &d,
            "core/invalid_enum_value",
            "minecraft:item/components/minecraft:use_modifiers/start_sound"
        ),
        "{d:#?}"
    );
    loads(&item("1.26.50", "demo:x", sound), &third_party());
}
