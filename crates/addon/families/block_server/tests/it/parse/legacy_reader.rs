//! The hand-written reader of a document below 1.26.20: how it reads a scalar of another JSON
//! type than the member's, the shapes it refuses and how it says it, a component written twice,
//! and the components it has no description for.
//!
//! The game reads the `components` of such a document through its non-strict schema reader:
//! every cereal-registered description, the material instances among them, is registered with
//! the strict flag clear. That reader's float read takes a JSON bool as `0.0` or `1.0` and fails
//! every other type but a number with `errc` 22; the strict reader's float read takes numbers
//! only. The game's own tests load `"ambient_occlusion": false` in a `1.20.0` block and expect
//! it to read as `0.0`.

use bedrock_addon_core::diagnostic::Code;
use bedrock_addon_core::diagnostic::Kind;
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_block_server::component::Friction;
use bedrock_addon_family_block_server::component::LightEmission;
use bedrock_addon_family_block_server::component::MaterialInstances;
use std::fmt::Write as _;

#[allow(unused_imports)]
use crate::common::*;

/// A block `demo:x` of `version` whose instance `*` has `instance`.
fn with_instance(version: &str, instance: &str) -> String {
    document(
        version,
        &format!(
            r#"{{"description": {{"identifier": "demo:x"}}, "components": {{"minecraft:geometry": "geometry.x", "minecraft:material_instances": {{"*": {instance}}}}}}}"#
        ),
    )
}

#[test]
fn a_legacy_ambient_occlusion_bool_reads_as_zero_or_one() {
    for version in ["1.19.40", "1.21.40", "1.21.120", "1.26.0"] {
        for (written, expected) in [("false", 0.0), ("true", 1.0)] {
            let text = with_instance(
                version,
                &format!(r#"{{"texture": "x", "ambient_occlusion": {written}}}"#),
            );
            let block = loads(&text, &context());
            let read = block
                .components
                .get::<MaterialInstances>()
                .and_then(|m| m.resolve("*"))
                .and_then(|i| i.ambient_occlusion);
            assert_eq!(
                read,
                Some(expected),
                "{version} {written}: {:#?}",
                block.diagnostics()
            );
            assert!(
                block
                    .diagnostics()
                    .at_least(bedrock_addon_core::diagnostic::Severity::Warning)
                    .next()
                    .is_none(),
                "{version} {written}: {:#?}",
                block.diagnostics()
            );
        }
    }
}

#[test]
fn a_legacy_ambient_occlusion_string_still_rejects_the_block() {
    let text = with_instance("1.21.40", r#"{"texture": "x", "ambient_occlusion": "1"}"#);
    let d = rejected(&text, &context());
    assert!(
        d.iter().any(|f| matches!(f.code.id(), "core/invalid_type")),
        "{d:#?}"
    );
}

#[test]
fn a_cereal_ambient_occlusion_bool_is_not_taken() {
    let text = with_instance("1.26.20", r#"{"texture": "x", "ambient_occlusion": false}"#);
    let d = rejected(&text, &context());
    assert!(
        d.iter().any(|f| matches!(f.code.id(), "core/invalid_type")),
        "{d:#?}"
    );
}

/// A block `demo:x` of `version` with the one component `name`.
fn with_component(version: &str, name: &str, value: &str) -> String {
    document(
        version,
        &format!(
            r#"{{"description": {{"identifier": "demo:x"}}, "components": {{"{name}": {value}}}}}"#
        ),
    )
}

/// The non-strict reader's bool read takes a number as `value != 0` (an integer
/// token by its 64 bits, a double by `fabs(x) != 0.0`) and a bool as itself.
#[test]
fn a_legacy_bool_member_takes_a_number_as_nonzero() {
    for (written, expected) in [
        ("0", false),
        ("1", true),
        ("2", true),
        ("-1", true),
        ("0.0", false),
        ("0.5", true),
    ] {
        let text = with_instance(
            "1.21.40",
            &format!(r#"{{"texture": "x", "face_dimming": {written}}}"#),
        );
        let block = loads(&text, &context());
        let read = block
            .components
            .get::<MaterialInstances>()
            .and_then(|m| m.resolve("*"))
            .and_then(|i| i.face_dimming);
        assert_eq!(
            read,
            Some(expected),
            "{written}: {:#?}",
            block.diagnostics()
        );
    }
}

/// The non-strict reader's unsigned 8-bit read: a bool is `0` or `1`, an integer token its
/// low 8 bits (no range check), a double the truncation toward zero.
#[test]
fn a_legacy_integer_member_wraps_and_truncates() {
    for (written, expected) in [
        ("true", 1),
        ("false", 0),
        ("7", 7),
        ("257", 1),
        ("7.9", 7),
        ("3.0", 3),
    ] {
        let text = with_component("1.21.40", "minecraft:light_emission", written);
        let block = loads(&text, &context());
        assert_eq!(
            block.components.get::<LightEmission>().map(|l| l.0),
            Some(expected),
            "{written}: {:#?}",
            block.diagnostics()
        );
    }
}

#[test]
fn a_cereal_integer_member_takes_the_integer_tokens_only() {
    for written in ["true", "3.0", "257"] {
        let text = with_component("1.26.20", "minecraft:light_emission", written);
        let d = rejected(&text, &context());
        assert!(
            d.iter()
                .any(|f| matches!(f.code.kind(), Kind::WrongType | Kind::InvalidValue)),
            "{written}: {d:#?}"
        );
    }
}

#[test]
fn a_legacy_integer_member_still_rejects_a_string() {
    let text = with_component("1.21.40", "minecraft:light_emission", r#""3""#);
    let d = rejected(&text, &context());
    assert!(
        d.iter().any(|f| matches!(f.code.id(), "core/invalid_type")),
        "{d:#?}"
    );
}

/// What the non-strict reader reads is then held to the member's range: `Brightness` is
/// `[0, 15]`, and the game's numeric range constraint logs "the input
/// is outside of the accepted range [0, 15]" with code 0x40, which is in the lenient mask 0xfbf8:
/// the load fails and the block is refused. No clamp.
/// `-1`, `1e39` and `-2147483649` read as 255.
#[test]
fn a_legacy_light_emission_out_of_range_after_the_read_rejects_the_block() {
    for written in ["-1", "1e39", "-2147483649", "16"] {
        let text = with_component("1.21.40", "minecraft:light_emission", written);
        let d = rejected(&text, &context());
        assert!(
            d.iter().any(|f| f.code.kind() == Kind::InvalidValue
                && f.location
                    .json_path
                    .to_string()
                    .ends_with("minecraft:light_emission")),
            "{written}: {d:#?}"
        );
    }
}

/// `friction` is `range(0.0, 0.9f, inclusive)`: `true` reads as 1.0 and is out of
/// it, which refuses the block as above.
#[test]
fn a_legacy_friction_out_of_range_after_the_read_rejects_the_block() {
    for written in ["true", "0.95"] {
        let text = with_component("1.21.40", "minecraft:friction", written);
        let d = rejected(&text, &context());
        assert!(
            d.iter().any(|f| f.code.kind() == Kind::InvalidValue
                && f.location
                    .json_path
                    .to_string()
                    .ends_with("minecraft:friction")),
            "{written}: {d:#?}"
        );
    }
}

/// What a `1.20.0` document of `payload` gives: `loaded|refused`, then one line per finding at
/// information or above, `severity kept code path`.
fn told(payload: &str) -> String {
    let (found, loaded) = match load(&document("1.20.0", payload), &context()) {
        Ok(document) => (document.diagnostics().clone(), true),
        Err(rejected) => (rejected.diagnostics, false),
    };
    let mut out = String::from(if loaded { "loaded\n" } else { "refused\n" });
    for finding in found.iter().filter(|f| f.severity >= Severity::Info) {
        let _ = writeln!(
            out,
            "  {:?}{} {} {}",
            finding.severity,
            if finding.kept { " kept" } else { "" },
            finding.code.id(),
            finding.location.json_path
        );
    }
    out
}

#[test]
fn the_legacy_reader_refuses_each_shape_in_its_own_words() {
    let cases = [
        r#"{"components": {}}"#,
        r#"{"description": [], "components": {}}"#,
        r#"{"description": null, "components": {}}"#,
        r#"{"description": {"identifier": "demo:x", "states": [1]}, "components": {}}"#,
        r#"{"description": {"identifier": "demo:x"}, "components": []}"#,
        r#"{"description": {"identifier": "demo:x"}, "components": {}, "permutations": {}}"#,
        r#"{"description": {"identifier": "demo:x"}, "components": {}, "permutations": [{"condition": "1", "components": {}}, 2]}"#,
        r#"{"description": {"identifier": "demo:x"}, "components": {}, "permutations": [{"condition": "1", "components": null}]}"#,
        r#"{"description": {"identifier": "demo:x"}, "components": {}, "permutations": [{"ordered_v1_custom_components": 3, "condition": "1"}]}"#,
        r#"{"components": {"minecraft:friction": 0.5, "minecraft:friction": 0.8}, "description": 1}"#,
    ];
    let mut out = String::new();
    for payload in cases {
        let _ = write!(out, "{payload}\n{}", told(payload));
    }
    assert_eq!(
        out,
        r#"{"components": {}}
refused
  Error block_server/member_missing minecraft:block/description
{"description": [], "components": {}}
refused
  Error block_server/member_missing minecraft:block/description
{"description": null, "components": {}}
refused
  Error block_server/member_missing minecraft:block/description
{"description": {"identifier": "demo:x", "states": [1]}, "components": {}}
refused
  Error block_server/states_object minecraft:block/description/states
  Error block_server/parse_block_failed minecraft:block/description
{"description": {"identifier": "demo:x"}, "components": []}
refused
  Error block_server/components_object minecraft:block/components
{"description": {"identifier": "demo:x"}, "components": {}, "permutations": {}}
refused
  Error block_server/permutations_array minecraft:block/permutations
  Error block_server/permutations_array_object minecraft:block/permutations
{"description": {"identifier": "demo:x"}, "components": {}, "permutations": [{"condition": "1", "components": {}}, 2]}
refused
  Error block_server/permutation_object minecraft:block/permutations/1
  Error block_server/permutations_objects minecraft:block/permutations/1
{"description": {"identifier": "demo:x"}, "components": {}, "permutations": [{"condition": "1", "components": null}]}
refused
  Error block_server/permutation_object minecraft:block/permutations/0
{"description": {"identifier": "demo:x"}, "components": {}, "permutations": [{"ordered_v1_custom_components": 3, "condition": "1"}]}
refused
  Info core/invalid_type minecraft:block/permutations/0/ordered_v1_custom_components
  Error block_server/permutation_object minecraft:block/permutations/0
{"components": {"minecraft:friction": 0.5, "minecraft:friction": 0.8}, "description": 1}
refused
  Error kept block_server/duplicate_component minecraft:block/components/minecraft:friction
  Error block_server/member_missing minecraft:block/description
"#,
        "\n{out}"
    );
}

#[test]
fn the_legacy_reader_keeps_the_first_component_of_two_and_reads_on() {
    let found = told(
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:friction": 0.5, "minecraft:friction": 0.8},
            "permutations": [{"condition": "1", "components": {"minecraft:light_dampening": 1, "minecraft:light_dampening": 2}, "ordered_v1_custom_components": ["a", 1]}],
            "ordered_v1_custom_components": "a", "made_up": 1}"#,
    );
    assert_eq!(
        found,
        r"loaded
  Error kept block_server/duplicate_component minecraft:block/components/minecraft:friction
  Error kept block_server/duplicate_component minecraft:block/permutations/0/components/minecraft:light_dampening
  Info core/invalid_type minecraft:block/permutations/0/ordered_v1_custom_components/1
  Info core/invalid_type minecraft:block/ordered_v1_custom_components
  Warning core/unrecognized_field minecraft:block/made_up
  Info core/molang_not_checked minecraft:block
",
        "\n{found}"
    );
}

#[test]
fn a_duplicate_legacy_component_keeps_the_first_with_a_kept_error() {
    let text = document(
        "1.21.0",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:friction": 0.5, "minecraft:friction": 0.8}}"#,
    );
    let loaded = loads(&text, &context());
    assert_eq!(loaded.components.get::<Friction>(), Some(&Friction(0.5)));
    assert!(loaded.diagnostics().iter().any(|f| matches!(f.code.id(), "block_server/duplicate_component") && f.severity == Severity::Error
        && f.kept
        && f.code.to_string()
            == "Duplicate component minecraft:friction found. Please remove one of the duplicates."));
}

#[test]
fn the_legacy_reader_refuses_a_wrong_shape_in_its_own_words() {
    let invalid_type = |c: &Code| c.kind() == Kind::WrongType;
    let cases: [(&str, &str); 8] = [
        (
            r#"{"components": {}}"#,
            " -> minecraft:block:  missing required field",
        ),
        (
            r#"{"description": {"identifier": "demo:x"}, "components": []}"#,
            " -> minecraft:block:  the 'components' member should be an object",
        ),
        (
            r#"{"description": {"identifier": "demo:x"}, "components": {}, "permutations": {}}"#,
            " -> minecraft:block:  the 'permutations' member should be an array",
        ),
        (
            r#"{"description": {"identifier": "demo:x"}, "components": {}, "permutations": {}}"#,
            "Permutations requires an array object",
        ),
        (
            r#"{"description": {"identifier": "demo:x"}, "components": {}, "permutations": [{"condition": "1"}]}"#,
            " -> minecraft:block -> permutations:  every permutation should be an object containing a 'components' member object",
        ),
        (
            r#"{"description": {"identifier": "demo:x"}, "components": {}, "permutations": [1]}"#,
            "Permutations requires an array of objects",
        ),
        (
            r#"{"description": {"identifier": "demo:x", "states": []}, "components": {}}"#,
            "Block description states must be an object",
        ),
        (
            r#"{"description": {"identifier": "demo:x", "states": []}, "components": {}}"#,
            "Failed to parse block 'demo:x' ",
        ),
    ];
    for (payload, text) in cases {
        let d = rejected(&document("1.21.0", payload), &context());
        assert!(
            d.iter().any(|f| invalid_type(&f.code)
                && f.severity == Severity::Error
                && f.code.to_string() == text),
            "{text}: {d:#?}"
        );
    }
}

/// An event `condition` that is no string refuses an allow-listed legacy block, in the legacy
/// reader's words.
#[test]
fn a_legacy_event_condition_that_is_no_string_refuses_the_block() {
    let invalid_type = |c: &Code| c.kind() == Kind::WrongType;
    let d = rejected(
        &document(
            "1.21.0",
            r#"{"description": {"identifier": "demo:x"}, "components": {}, "events": {"e": {"condition": 1}}}"#,
        ),
        &allow_listed(),
    );
    assert!(
        d.iter()
            .any(|f| invalid_type(&f.code) && f.code.to_string() == "Invalid, nonstring Json ")
    );
}

/// No legacy description exists for `enchantment_power_transmitter` or `neighbor_change`: the
/// game's schema of a document below 1.26.20 has no child for them, so it logs "child '%s' not
/// valid here." at level 3 and the block is refused.
#[test]
fn the_legacy_reader_and_the_new_components() {
    let legacy = |components: &str| {
        document(
            "1.21.0",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{{components}}}}}"#
            ),
        )
    };
    // The game's schema for the legacy document has no child for them: it logs
    // "child '%s' not valid here." at level 3, validation fails and the block is refused.
    for name in [
        "minecraft:enchantment_power_transmitter\": true",
        "minecraft:neighbor_change\": {}",
    ] {
        let d = rejected(&legacy(&format!("\"{name}")), &ucf());
        let key = name.split('"').next().unwrap();
        assert!(
            d.iter().any(|f| unrecognized_component(&f.code)
                && f.severity == Severity::Error
                && f.code.to_string() == format!("child '{key}' not valid here.")
                && f.location.json_path.to_string().ends_with(key)),
            "{name}: {d:#?}"
        );
    }
}

/// `block_entity` and `instrument_sound` have no legacy description: no child of the game's
/// schema, so a document below 1.26.20 with them is refused.
#[test]
fn the_legacy_reader_refuses_block_entity_and_instrument_sound() {
    let legacy = |components: &str| {
        document(
            "1.21.0",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{{components}}}}}"#
            ),
        )
    };
    for name in ["minecraft:block_entity", "minecraft:instrument_sound"] {
        let value = if name.ends_with("entity") {
            "{}"
        } else {
            r#"{"up": "note.bit"}"#
        };
        let d = rejected(&legacy(&format!(r#""{name}": {value}"#)), &context());
        assert!(
            d.iter().any(|f| unrecognized_component(&f.code)
                && f.severity == Severity::Error
                && f.location.json_path.to_string().ends_with(name)),
            "{name}: {d:#?}"
        );
    }
}
