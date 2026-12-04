//! The legacy readers of the components 1.26.60 types first, which read them below 1.26.60
//! (schema readers from 1.15.0, lenient below it, and hand-written ones), a member or component
//! written `null`, and what the typed reader refuses in their place.

use bedrock_addon_core::diagnostic::Severity;

use crate::common::component::*;

/// A typed component whose value is itself `null` is absent: a member written `null` is read as
/// not found, so the entity loads without it, at the target version and below.
#[test]
fn a_typed_component_written_null_is_absent() {
    for (version, key) in [
        ("1.26.60", "minecraft:buoyant"),
        ("1.26.50", "minecraft:buoyant"),
        ("1.26.50", "minecraft:insomnia"),
        ("1.26.40", "minecraft:insomnia"),
    ] {
        let (components, found) = written_components(&wrapped(version, key, "null"));
        assert!(quiet(&found), "{version} {key}: {found:#?}");
        assert!(
            components.as_object().is_some_and(|c| c.get(key).is_none()),
            "{version} {key}: {components:?}"
        );
    }
}

/// From 1.15.0 the schema reader of a component validates the whole tree first and a value no
/// option takes fails it: the game parses nothing and loads the entity. The component is
/// written as its defaults.
#[test]
fn a_bad_nested_value_of_a_schema_reader_defaults_the_whole_component_from_1_15_0() {
    for (key, value, _, _) in SCHEMA_READER_NESTED {
        let (components, found) = written_components(&wrapped("1.26.50", key, value));
        let (defaults, _) = written_components(&wrapped("1.26.50", key, "{}"));
        assert_eq!(
            member(&components, key),
            member(&defaults, key),
            "{key}: the component keeps its defaults"
        );
        assert!(
            !found
                .iter()
                .any(|f| f.severity >= Severity::Warning && !f.kept),
            "{key}: {found:#?}"
        );
    }
}

/// Below 1.15.0 the reader is lenient: the value no option takes is taken out alone (the member
/// is removed), its element stays and the member takes its default.
#[test]
fn below_1_15_0_a_bad_nested_value_of_a_schema_reader_is_taken_out_alone() {
    let (components, found) = written_components(&wrapped(
        "1.14.0",
        SCHEMA_READER_NESTED[0].0,
        SCHEMA_READER_NESTED[0].1,
    ));
    let healable = member(&components, "minecraft:healable");
    assert_eq!(
        at(&healable, "items").and_then(|i| i.as_array().map(Vec::len)),
        Some(2)
    );
    assert_eq!(at(&healable, "items/1/heal_amount"), Some(json("4")));
    assert_eq!(
        at(&healable, "items/1/effects/0/amplifier"),
        Some(json("1"))
    );
    assert_eq!(at(&healable, "items/1/effects/0/chance"), Some(json("0.5")));
    assert!(
        !found
            .iter()
            .any(|f| f.severity >= Severity::Warning && !f.kept),
        "{found:#?}"
    );
    // Each of the five: the rest of the component is read (it is not its defaults).
    for (key, value, _, _) in SCHEMA_READER_NESTED {
        let (components, found) = written_components(&wrapped("1.14.0", key, value));
        let (defaults, _) = written_components(&wrapped("1.14.0", key, "{}"));
        assert_ne!(
            member(&components, key),
            member(&defaults, key),
            "{key}: the rest of the component is read"
        );
        assert!(
            !found
                .iter()
                .any(|f| f.severity >= Severity::Warning && !f.kept),
            "{key}: {found:#?}"
        );
    }
}

/// Every legacy reader of these ranges reads an object's `range_min` / `range_max` only:
/// `timer.time`, `movement.jump.jump_delay`, `attack.damage` and
/// `economy_trade_table.cured_discount`. A `{min, max}` object keeps the range's defaults.
#[test]
fn a_legacy_range_object_reads_only_range_min_and_range_max() {
    for (key, member_key, beside) in LEGACY_RANGES {
        let (components, found) = legacy_range(key, member_key, r#"{"min": 1, "max": 3}"#, beside);
        let (plain, _) = legacy_range(key, member_key, "{}", beside);
        let held = at(&member(&components, key), member_key);
        let defaults = at(&member(&plain, key), member_key);
        assert_eq!(held, defaults, "{key}: {components:#?}");
        assert!(
            !found.iter().any(|f| f.severity >= Severity::Warning),
            "{key}: {found:#?}"
        );
    }
}

/// A legacy range bound that is no number reads as the game's float / integer conversion reads
/// it: a string is 0.
#[test]
fn a_legacy_range_bound_that_is_no_number_reads_as_zero() {
    let (components, found) = written_components(&wrapped(
        "1.26.50",
        "minecraft:timer",
        r#"{"time": {"range_min": "bad", "range_max": 3}, "time_down_event": {"event": "demo:go"}}"#,
    ));
    let timer = member(&components, "minecraft:timer");
    assert_eq!(at(&timer, "time/max"), Some(json("3")));
    assert_eq!(at(&timer, "time/min"), Some(json("0")));
    assert!(
        !found.iter().any(|f| f.severity >= Severity::Warning),
        "{found:#?}"
    );
}

/// The hand-written legacy readers read member by member with defaults and keep the element
/// (`spell_effects` pushes each effect after its members are read; so do `transformation` and
/// `movement.jump`).
#[test]
fn the_hand_written_legacy_readers_keep_the_element() {
    for (key, value, kept_at, kept, _) in HAND_WRITTEN_LEGACY {
        let (components, found) = written_components(&wrapped("1.26.50", key, value));
        let component = member(&components, key);
        assert_eq!(
            at(&component, kept_at),
            Some(json(kept)),
            "{key}: {component:?}"
        );
        assert!(!found.iter().any(|f| f.kept), "{key}: {found:#?}");
    }
}

/// The 1.26.60 counterpart of the test above: the typed read refuses the
/// same nested values, each an `InvalidType` error at the member (the game's type error).
#[test]
fn a_bad_nested_value_is_refused_at_1_26_60() {
    for (key, value, tail) in [
        (
            "minecraft:healable",
            r#"{"items": [{"item": "minecraft:apple", "effects": [{"name": "regeneration", "amplifier": "bad"}]}]}"#,
            "items/0/effects/0/amplifier",
        ),
        (
            "minecraft:transformation",
            r#"{"delay": {"value": 5, "block_radius": "far"}}"#,
            "delay/block_radius",
        ),
        (
            "minecraft:rideable",
            r#"{"seats": [{"min_rider_count": "two"}]}"#,
            "seats/0/min_rider_count",
        ),
        (
            "minecraft:shareables",
            r#"{"items": [{"item": "minecraft:apple", "priority": "high"}]}"#,
            "items/0/priority",
        ),
    ] {
        assert_error_at("1.26.60", key, value, tail, "core/invalid_type");
    }
}

/// A legacy integer range (`IntRange`) reads each bound with the game's integer conversion,
/// which truncates a real toward zero.
#[test]
fn a_real_bound_of_a_legacy_integer_range_is_truncated() {
    let (components, found) = written_components(&wrapped(
        "1.26.50",
        "minecraft:economy_trade_table",
        r#"{"table": "trading/x.json", "cured_discount": {"range_min": -25.7, "range_max": -20}}"#,
    ));
    assert!(quiet(&found), "{found:#?}");
    let table = member(&components, "minecraft:economy_trade_table");
    assert_eq!(at(&table, "cured_discount/min"), Some(json("-25")));
    assert_eq!(at(&table, "cured_discount/max"), Some(json("-20")));
}

/// At its typed version a component's range binds only `min` / `max`
/// (the integer range has the same shape): a
/// `{range_min, range_max}` range is two unknown members, an error at each.
#[test]
fn a_typed_component_range_refuses_the_legacy_range_spelling() {
    for (key, value, at) in [
        (
            "minecraft:timer",
            r#"{"time": {"range_min": 1, "range_max": 3}}"#,
            "time",
        ),
        (
            "minecraft:attack",
            r#"{"damage": {"range_min": 1, "range_max": 3}}"#,
            "damage",
        ),
        (
            "minecraft:movement.jump",
            r#"{"jump_delay": {"range_min": 1, "range_max": 3}}"#,
            "jump_delay",
        ),
        (
            "minecraft:economy_trade_table",
            r#"{"table": "x.json", "cured_discount": {"range_min": -3, "range_max": -1}}"#,
            "cured_discount",
        ),
    ] {
        for end in ["range_min", "range_max"] {
            assert_error_at(
                "1.26.60",
                key,
                value,
                &format!("{at}/{end}"),
                "core/unrecognized_field",
            );
        }
    }
}
