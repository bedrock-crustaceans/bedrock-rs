//! Molang: the AI goals. The Molang members of a goal the walk finds, their spec (version,
//! reader, failure) and how the read mode changes them.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::molang::{
    self, MolangFailure, MolangFieldMut, MolangVersion, MolangVersionSource, ReaderKind,
};
use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_family_entity_server::goal;

use crate::common::goal::{assert_finding, goal, lenient};

/// The Molang members found by the pass-1 walk: `(path, version source, string-only)`.
fn molang_fields<T: molang::MolangFields>(
    value: &mut T,
) -> Vec<(String, MolangVersionSource, bool)> {
    let mut found = Vec::new();
    molang::visit_fields(value, &bedrock_addon_json::JsonPath::new(), |field| {
        let source = matches!(field.value, MolangFieldMut::Source(_));
        found.push((field.path.to_string(), field.spec.version, source));
    });
    found
}

/// The Molang members found by the pass-1 walk: `(path, reader, severity, failure,
/// string-only)`.
fn molang_specs<T: molang::MolangFields>(
    value: &mut T,
) -> Vec<(String, ReaderKind, Severity, MolangFailure, bool)> {
    let mut found = Vec::new();
    molang::visit_fields(value, &bedrock_addon_json::JsonPath::new(), |field| {
        let source = matches!(field.value, MolangFieldMut::Source(_));
        found.push((
            field.path.to_string(),
            field.spec.reader,
            field.spec.error_severity,
            field.spec.on_failure,
            source,
        ));
    });
    found
}

const EAT_BLOCK: &str = "minecraft:behavior.eat_block";

/// `eat_block.success_chance` is a Molang value at the pack's version.
#[test]
fn eat_block_success_chance_is_molang_at_the_pack_version() {
    let (g, d) = goal::<goal::EatBlock>(
        EAT_BLOCK,
        r#"{"success_chance": "query.is_baby ? 0.02 : 0.001"}"#,
        ConvertMode::Strict,
    );
    assert!(d.is_empty(), "{d:?}");
    let mut g = g.expect("kept");
    assert_eq!(
        molang_fields(&mut g),
        [(
            "success_chance".to_owned(),
            MolangVersionSource::Pack,
            false
        )]
    );
}

/// `eat_block.success_chance` reads its object form at or above 1.26.40.
#[test]
fn eat_block_success_chance_reads_the_object_form_strictly() {
    let (g, d) = goal::<goal::EatBlock>(
        EAT_BLOCK,
        r#"{"success_chance": {"expression": "0.5", "version": 12}}"#,
        ConvertMode::Strict,
    );
    assert!(
        d.is_empty(),
        "the object form reads at or above 1.26.40: {d:?}"
    );
    assert!(g.expect("kept").success_chance.is_some());
}

/// In the lenient conversion the object form of `eat_block.success_chance` is an
/// `InvalidType` information and the member takes its default.
#[test]
fn eat_block_success_chance_object_form_takes_its_default_leniently() {
    let (g, d) = goal::<goal::EatBlock>(
        EAT_BLOCK,
        r#"{"success_chance": {"expression": "0.5", "version": 12}}"#,
        ConvertMode::Lenient,
    );
    assert_finding(&d, "core/invalid_type", "success_chance", Severity::Info);
    assert!(g.expect("kept").success_chance.is_none());
}

/// `eat_block.success_chance` read by the lenient conversion is schema-validated, and a
/// rejected expression gives the default; the strict read is versioned.
#[test]
fn eat_block_success_chance_is_schema_validated_in_the_lenient_conversion() {
    let json = r#"{"success_chance": "query.is_baby ? 0.1 : 0.01"}"#;
    let (g, _) = goal::<goal::EatBlock>(EAT_BLOCK, json, ConvertMode::Lenient);
    let mut g = g.expect("kept");
    assert!(g.converted);
    assert_eq!(
        molang_specs(&mut g),
        [(
            "success_chance".to_owned(),
            ReaderKind::SchemaValidated,
            Severity::Error,
            MolangFailure::ReplaceWith(0.02),
            false
        )]
    );
    let (g, _) = goal::<goal::EatBlock>(EAT_BLOCK, json, ConvertMode::Strict);
    let mut g = g.expect("kept");
    assert!(!g.converted);
    assert_eq!(molang_specs(&mut g)[0].1, ReaderKind::StrictVersioned);
}

/// A descriptor's `tags` in a typed goal is a string-only Molang member at the constant
/// version 13.
#[test]
fn descriptor_tags_in_a_goal_are_string_only_molang_at_version_13() {
    let (g, d) = goal::<goal::AvoidBlock>(
        "minecraft:behavior.avoid_block",
        r#"{"target_blocks": ["minecraft:magma", {"tags": "query.any_tag('stone')"}]}"#,
        ConvertMode::Strict,
    );
    assert!(d.is_empty(), "{d:?}");
    let mut g = g.expect("kept");
    assert_eq!(
        molang_fields(&mut g),
        [(
            "target_blocks/1/tags".to_owned(),
            MolangVersionSource::Constant(MolangVersion::V13),
            true
        )]
    );
    let (g, d) = goal::<goal::PlaceBlock>(
        "minecraft:behavior.place_block",
        r#"{"randomly_placeable_blocks": [{"block": {"tags": "query.any_tag('dirt')"}, "weight": 2}]}"#,
        ConvertMode::Strict,
    );
    assert!(d.is_empty(), "{d:?}");
    let fields = molang_fields(&mut g.expect("kept"));
    assert_eq!(fields.len(), 1);
    assert_eq!(fields[0].0, "randomly_placeable_blocks/0/block/tags");
}

/// A legacy trigger `condition` (kept in the trigger's `extra`) is a Molang member:
/// `LenientVersioned`, a rejected expression kept and logged; a second walk (pass 2) sees the
/// same value, and a condition in a trigger list is found at its index.
#[test]
fn a_legacy_trigger_condition_is_walked_as_molang() {
    let (g, _) = goal::<goal::Dig>(
        "minecraft:behavior.dig",
        r#"{"on_start": {"event": "x:dig", "condition": "query.is_baby"}}"#,
        ConvertMode::Lenient,
    );
    let mut g = g.expect("kept");
    let fields = molang_specs(&mut g);
    assert_eq!(
        fields,
        [(
            "on_start/condition".to_owned(),
            ReaderKind::LenientVersioned,
            Severity::Error,
            MolangFailure::KeepLogged,
            false
        )]
    );
    assert_eq!(molang_specs(&mut g).len(), 1);
    let json = r#"{"on_start": {"event": "x:dig", "condition": "query.is_baby"},
        "on_escape": [{"event": "x:a"}, {"event": "x:b", "condition": 1}]}"#;
    let (g, _) =
        goal::<goal::AvoidBlock>("minecraft:behavior.avoid_block", json, ConvertMode::Lenient);
    let paths: Vec<String> = molang_specs(&mut g.expect("kept"))
        .into_iter()
        .map(|f| f.0)
        .collect();
    assert_eq!(paths, ["on_escape/1/condition"]);
}

/// The component enum forwards the Molang walk to every goal row with triggers.
#[test]
fn the_component_enum_forwards_the_molang_walk_to_a_goal() {
    let (component, _) = lenient(
        "minecraft:behavior.dig",
        r#"{"on_start": {"event": "x:dig", "condition": "query.is_baby"}}"#,
    );
    let mut component = component.expect("kept");
    assert_eq!(molang_specs(&mut component).len(), 1);
}
