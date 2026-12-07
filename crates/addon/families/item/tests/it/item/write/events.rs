//! An item's `events` as written: kept as the file has them, numbers as authored.

use bedrock_addon_json::Value;

use super::super::common::*;

/// The documents with `@` where a number stands, and the members down to the number from the
/// item: event conditions and the `shoot` members.
fn beyond_f32_cases() -> [(String, &'static [&'static str]); 4] {
    [
        (
            with_events(r#""demo:e": {"condition": @}"#, ""),
            &["events", "demo:e", "condition"],
        ),
        (
            with_events(r#""demo:e": {"condition": [@]}"#, ""),
            &["events", "demo:e", "condition", "0"],
        ),
        (
            with_events(
                r#""demo:fire": {"shoot": {"projectile": "minecraft:arrow", "launch_power": @}}"#,
                "",
            ),
            &["events", "demo:fire", "shoot", "launch_power"],
        ),
        (
            with_events(
                r#""demo:fire": {"shoot": {"projectile": "minecraft:arrow", "angle_offset": @}}"#,
                "",
            ),
            &["events", "demo:fire", "shoot", "angle_offset"],
        ),
    ]
}

/// The numbers beyond `f32` each case is read with, as written and as read.
const BEYOND_F32: [(&str, f64); 3] = [("1e39", 1e39_f64), ("-1e39", -1e39), ("4e38", 4e38)];

/// The document keeps the JSON of a legacy expression and writes a number beyond `f32` as
/// authored: nothing is clamped in what is written. `events` and the side-car are no members of
/// the 1.26.50 format: the newest writer writes the item at 1.26.0, and the number reads back
/// so.
#[test]
fn a_legacy_expression_beyond_f32_is_written_as_authored() {
    for (text, members) in &beyond_f32_cases() {
        for (wide, number) in BEYOND_F32 {
            let case = format!("{} = {wide}", members.join("/"));
            let document = loads(&text.replace('@', wide), &third_party());
            let written = written_at_1_26_0(&document.to_json());
            let read = |text: &str| {
                let root: Value = bedrock_addon_json::from_str_jsonc(text).unwrap();
                let mut value = root
                    .as_object()
                    .and_then(|root| root.get("minecraft:item"))
                    .cloned()
                    .expect("the item");
                for member in *members {
                    value = match member.parse::<usize>() {
                        Ok(index) => value.as_array().and_then(|a| a.get(index)).cloned(),
                        Err(_) => value.as_object().and_then(|o| o.get(member)).cloned(),
                    }
                    .unwrap_or_else(|| panic!("{case}: no {member} in\n{text}"));
                }
                value.as_f64()
            };
            assert_eq!(read(&written), Some(number), "{case}\n{written}");
            assert!(!written.contains("3.4028235e38"), "{case}\n{written}");
            assert_eq!(written_as_read(&written, &third_party()), written, "{case}");
        }
    }
}

/// An event with both `randomize` and `sequence` is kept as written.
#[test]
fn an_item_event_with_randomize_and_sequence_is_kept_as_written() {
    let both = with_events(
        r#""demo:e": {"randomize": [{"weight": 1, "swing": {}}], "sequence": [{"swing": {}}]},
           "demo:ok": {"sequence": [{"swing": {}}]},
           "demo:nested": {"sequence": [{"randomize": [{"swing": {}}], "sequence": [{"swing": {}}]}]}"#,
        "",
    );
    assert!(written_as_read(&both, &third_party()).contains(r#""randomize""#));
}

/// An event's `swing` response is kept as written, the `hand` that 1.26.70 gave it included.
#[test]
fn an_item_event_swing_response_keeps_its_hand_as_written() {
    let json = with_events(
        r#""demo:e": {"sequence": [{"swing": {"hand": "offhand"}}]}"#,
        "",
    );
    let written = written_as_read(&json, &third_party());
    assert!(written.contains(r#""hand": "offhand""#), "{written}");
}

/// An event condition that does not compile is kept as written: `events` is no member of the
/// newest format, whose writer refuses it; the as-written writer keeps it.
#[cfg(feature = "molang")]
#[test]
fn an_event_condition_that_does_not_compile_is_kept_as_written() {
    let mut cx = third_party();
    cx.molang = Some(std::sync::Arc::new(
        bedrock_addon_core::molang::MolangCheck::new(),
    ));
    let json = with_events(
        r#""demo:e": {"sequence": [{"condition": "'a' + 1", "run_command": {"command": ["say hi"]}}]}"#,
        "",
    );
    let document = loads(&json, &cx);
    assert!(refused_at(&document.to_json(), "minecraft:item/events"));
    let written = written_as_read(&json, &cx);
    assert!(written.contains("'a' + 1"), "{written}");
}
