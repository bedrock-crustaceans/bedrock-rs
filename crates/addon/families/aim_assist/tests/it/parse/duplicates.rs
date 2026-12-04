//! A member written twice: the last value stands, and findings follow it.

use bedrock_addon_core::id::EntityId;
use bedrock_addon_family_aim_assist::ExclusionSettings;

use crate::common::*;

/// The text of `text` that `span` covers.
fn spanned(text: &str, span: bedrock_addon_json::Span) -> &str {
    &text[span.offset as usize..(span.offset + span.len) as usize]
}

#[test]
fn of_a_member_written_twice_the_last_value_stands_whole() {
    // Two objects of one key are not merged member by member.
    let document = loads(preset(&preset_json(
        "1.21.120",
        r#""identifier": "test:p",
        "exclusion_settings": {"blocks": ["minecraft:stone"], "block_tags": ["wood"]},
        "exclusion_settings": {"entities": ["minecraft:pig"]},
        "hand_settings": "nonamespace", "hand_settings": "test:hand""#,
    )));
    assert_eq!(
        document.exclusion_settings,
        Some(ExclusionSettings {
            blocks: None,
            entities: Some(vec![EntityId::parse("minecraft:pig")]),
            block_tags: None,
            entity_type_families: None,
        })
    );
    assert_eq!(document.hand_settings().as_str(), "test:hand");
}

#[test]
fn the_last_of_two_values_is_the_one_checked() {
    let d = rejects(categories(&categories_json(
        "1.21.50",
        &category("test:c", r#""entity_default": 5, "entity_default": 200"#),
    )));
    assert_eq!(errors(&d).len(), 1);
    assert_eq!(errors(&d)[0].0, "core/outside_accepted_range");
}

#[test]
fn of_two_payloads_at_the_root_the_last_is_the_document() {
    let d = rejects(preset(
        r#"{"format_version": "1.21.120",
        "minecraft:aim_assist_preset": {"identifier": "test:first"},
        "minecraft:aim_assist_preset": {"identifier": "test:last", "bogus": 1}}"#,
    ));
    assert_eq!(
        errors(&d),
        [finding(
            "core/unrecognized_field_worded",
            &at_preset("bogus"),
            NOT_IN_SCHEMA
        )]
    );
    let document = loads(preset(
        r#"{"format_version": "1.21.120",
        "minecraft:aim_assist_preset": {"identifier": "test:first", "bogus": 1},
        "minecraft:aim_assist_preset": {"identifier": "test:last"}}"#,
    ));
    assert_eq!(document.identifier.as_str(), "test:last");
}

#[test]
fn a_finding_only_the_typed_parse_makes_is_the_same_beside_a_duplicate_member() {
    // The finding of the typed read is the finding as without the duplicate, at the same place.
    let plain = rejects(categories(&categories_json(
        "1.21.50",
        &category("test:c", r#""entity_default": 2, "block_default": 1.0"#),
    )));
    for priorities in [
        r#""entity_default": 1, "entity_default": 2, "block_default": 1.0"#,
        r#""block_default": 1.0, "entity_default": 1, "entity_default": 2"#,
        r#""entities": {"a": 1, "a": 2}, "block_default": 1.0"#,
    ] {
        let text = categories_json("1.21.50", &category("test:c", priorities));
        let doubled = rejects(categories(&text));
        assert_eq!(errors(&doubled), errors(&plain), "{priorities}");
        assert_eq!(
            errors(&doubled),
            [(
                "core/invalid_type",
                at_category("0/priorities/block_default"),
                errors(&plain)[0].2.clone()
            )]
        );
        let span = doubled
            .iter()
            .next()
            .unwrap()
            .location
            .span
            .expect("a span");
        assert_eq!(spanned(&text, span), "1.0", "{priorities}");
    }
}

#[test]
fn a_typed_finding_in_the_second_category_or_in_a_map_keeps_its_path_and_span() {
    let text = categories_json(
        "1.21.50",
        &format!(
            "{}, {}",
            category("test:a", r#""block_default": 3, "block_default": 4"#),
            category("test:b", r#""blocks": {"minecraft:stone": 2.5}"#)
        ),
    );
    let d = rejects(categories(&text));
    assert_eq!(errors(&d).len(), 1);
    assert_eq!(
        (errors(&d)[0].0, errors(&d)[0].1.clone()),
        (
            "core/invalid_type",
            at_category("1/priorities/blocks/minecraft:stone")
        )
    );
    let span = d.iter().next().unwrap().location.span.unwrap();
    assert_eq!(spanned(&text, span), "2.5");
}

#[test]
fn a_bad_first_value_only_the_typed_parse_refuses_is_replaced_by_a_good_last_one() {
    // Of a member written twice the last value is the one read, also when the first would fail
    // only the typed parse (a real where an integer is wanted): the file loads with the last
    // value and no finding about the first.
    for (members, entity_default, block_default) in [
        (r#""block_default": 1.0, "block_default": 2"#, None, Some(2)),
        (
            r#""entity_default": 2.5, "entity_default": 7"#,
            Some(7),
            None,
        ),
        (
            r#""block_default": "1", "block_default": 3, "entity_default": 4"#,
            Some(4),
            Some(3),
        ),
    ] {
        let text = categories_json("1.21.50", &category("test:c", members));
        let document = loads(categories(&text));
        assert!(
            document.diagnostics().is_empty(),
            "{members}: {:#?}",
            document.diagnostics()
        );
        let priorities = &document.categories[0].priorities;
        assert_eq!(priorities.entity_default, entity_default, "{members}");
        assert_eq!(priorities.block_default, block_default, "{members}");
    }
}

#[test]
fn the_span_of_a_member_written_twice_with_the_bad_value_last_is_the_last_value() {
    // The finding is at the member, with the span of the last value in the file, not the first.
    for (members, bad) in [
        (r#""block_default": 2, "block_default": 1.0"#, "1.0"),
        (r#""block_default": 1.5, "block_default": 2.5"#, "2.5"),
    ] {
        let text = categories_json("1.21.50", &category("test:c", members));
        let d = rejects(categories(&text));
        assert_eq!(errors(&d).len(), 1, "{members}");
        assert_eq!(
            (errors(&d)[0].0, errors(&d)[0].1.clone()),
            (
                "core/invalid_type",
                at_category("0/priorities/block_default")
            ),
            "{members}"
        );
        let span = d.iter().next().unwrap().location.span.expect("a span");
        assert_eq!(spanned(&text, span), bad, "{members}");
        assert_eq!(
            span.offset as usize,
            text.rfind(bad).unwrap(),
            "{members}: the span is the last value's"
        );
    }
}
