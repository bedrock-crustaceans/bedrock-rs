//! A member or component no struct of the block binds: a legacy document (below 1.26.20) keeps
//! it with a warning or an information, a cereal document (from 1.26.20) is refused for it.

use bedrock_addon_core::diagnostic::Code;
use bedrock_addon_core::diagnostic::Kind;
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Content;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_block_server::Block;
use bedrock_addon_family_block_server::component::ConnectionRule;
use bedrock_addon_family_block_server::component::MaterialInstanceEntry;
use bedrock_addon_family_block_server::component::MaterialInstances;
use std::fmt::Write as _;

#[allow(unused_imports)]
use crate::common::*;

/// The versions, oldest first: legacy slices, the last legacy one, the first cereal one and the
/// newest, and beta.
const VERSIONS: [&str; 6] = [
    "1.16.100", "1.21.90", "1.26.0", "1.26.20", "1.26.60", "beta",
];

/// What each version tells of `payload`: `version loaded|refused` then one line per finding
/// at information or above, `severity code path`. The beta document is read with the Beta APIs
/// toggle on, which its envelope needs.
fn told(payload: &str) -> String {
    let mut out = String::new();
    for version in VERSIONS {
        let mut context = LoadContext::detached();
        context.beta_apis = version == "beta";
        let path = PackPath::new("blocks/demo/x.json").unwrap();
        let text = format!(r#"{{"format_version": "{version}", "minecraft:block": {payload}}}"#);
        let (found, loaded) = match Block::parse(&path, text.as_bytes(), &context) {
            Ok(document) => (document.diagnostics().clone(), true),
            Err(rejected) => (rejected.diagnostics, false),
        };
        out.push_str(version);
        out.push_str(if loaded { " loaded\n" } else { " refused\n" });
        for finding in found.iter().filter(|f| f.severity >= Severity::Info) {
            let _ = writeln!(
                out,
                "  {:?} {} {}",
                finding.severity,
                finding.code.id(),
                finding.location.json_path
            );
        }
    }
    out
}

#[test]
fn an_unknown_root_member_is_graded_by_the_version() {
    let found =
        told(r#"{"description": {"identifier": "demo:x"}, "components": {}, "made_up": {}}"#);
    assert_eq!(
        found,
        r"1.16.100 loaded
  Warning core/unrecognized_field minecraft:block/made_up
1.21.90 loaded
  Warning core/unrecognized_field minecraft:block/made_up
1.26.0 loaded
  Warning core/unrecognized_field minecraft:block/made_up
1.26.20 refused
  Error core/unrecognized_field minecraft:block/made_up
1.26.60 refused
  Error core/unrecognized_field minecraft:block/made_up
beta refused
  Error core/no_parser_for_version format_version
",
        "\n{found}"
    );
}

#[test]
fn an_unknown_description_member_is_graded_by_the_version() {
    let found = told(r#"{"description": {"identifier": "demo:x", "note": 1}, "components": {}}"#);
    assert_eq!(
        found,
        r"1.16.100 loaded
  Warning core/unrecognized_field minecraft:block/description/note
1.21.90 loaded
  Warning core/unrecognized_field minecraft:block/description/note
1.26.0 loaded
  Warning core/unrecognized_field minecraft:block/description/note
1.26.20 refused
  Error core/unrecognized_field minecraft:block/description/note
1.26.60 refused
  Error core/unrecognized_field minecraft:block/description/note
beta refused
  Error core/no_parser_for_version format_version
",
        "\n{found}"
    );
}

#[test]
fn an_unknown_component_is_graded_by_the_version() {
    let found =
        told(r#"{"description": {"identifier": "demo:x"}, "components": {"demo:made_up": {}}}"#);
    assert_eq!(
        found,
        r"1.16.100 loaded
1.21.90 loaded
1.26.0 loaded
1.26.20 loaded
1.26.60 loaded
beta refused
  Error core/no_parser_for_version format_version
",
        "\n{found}"
    );
}

#[test]
fn an_unknown_member_of_a_component_is_graded_by_the_version() {
    let found = told(
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:destructible_by_explosion": {"explosion_resistance": 1, "zz": 1}}}"#,
    );
    assert_eq!(
        found,
        r"1.16.100 loaded
  Warning core/unrecognized_field minecraft:block/components/minecraft:destructible_by_explosion/zz
1.21.90 loaded
  Warning core/unrecognized_field minecraft:block/components/minecraft:destructible_by_explosion/zz
1.26.0 loaded
  Warning core/unrecognized_field minecraft:block/components/minecraft:destructible_by_explosion/zz
1.26.20 refused
  Error core/unrecognized_field minecraft:block/components/minecraft:destructible_by_explosion/zz
1.26.60 refused
  Error core/unrecognized_field minecraft:block/components/minecraft:destructible_by_explosion/zz
beta refused
  Error core/no_parser_for_version format_version
",
        "\n{found}"
    );
}

#[test]
fn an_unknown_member_of_a_permutation_is_graded_by_the_version() {
    let found = told(
        r#"{"description": {"identifier": "demo:x"}, "components": {}, "permutations": [{"condition": "1", "components": {}, "comment": 1}]}"#,
    );
    assert_eq!(
        found,
        r"1.16.100 loaded
  Warning core/unrecognized_field minecraft:block/permutations/0/comment
  Info core/molang_not_checked minecraft:block
1.21.90 loaded
  Warning core/unrecognized_field minecraft:block/permutations/0/comment
  Info core/molang_not_checked minecraft:block
1.26.0 loaded
  Warning core/unrecognized_field minecraft:block/permutations/0/comment
  Info core/molang_not_checked minecraft:block
1.26.20 refused
  Error core/unrecognized_field minecraft:block/permutations/0/comment
1.26.60 refused
  Error core/unrecognized_field minecraft:block/permutations/0/comment
beta refused
  Error core/no_parser_for_version format_version
",
        "\n{found}"
    );
}

/// The game says nothing of an unknown member of a material instance in a legacy document (the
/// crate tells it as an information, kept); the cereal document's is the slice's error.
#[test]
fn an_unknown_member_of_a_material_instance_is_an_information_in_a_legacy_document() {
    let found = told(
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:geometry": "geometry.x", "minecraft:material_instances": {"*": {"texture": "x", "zz": 1}}}}"#,
    );
    let at = "minecraft:block/components/minecraft:material_instances/*/zz";
    for (version, severity) in [
        ("1.21.90", "Info"),
        ("1.26.0", "Info"),
        ("1.26.20", "Error"),
        ("1.26.60", "Error"),
    ] {
        let line = format!("  {severity} core/unrecognized_field {at}\n");
        let block = found
            .split_inclusive('\n')
            .skip_while(|l| !l.starts_with(version))
            .skip(1)
            .take_while(|l| l.starts_with("  "))
            .collect::<String>();
        assert!(block.contains(&line), "{version}: {block}\nin\n{found}");
    }
}

/// An unknown component (`0x400`) of a cereal block rejects it too, in a permutation
/// as in the base.
#[test]
fn an_unknown_component_of_a_cereal_block_rejects_it() {
    let base = document(
        "1.26.20",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:no_such": {}}}"#,
    );
    let d = rejected(&base, &context());
    let found = found_at(&d, unrecognized_component, "components/minecraft:no_such");
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(found[0].severity, Severity::Error);
}

/// The legacy slice is the hand-written parser's, with the crate's reading: an unknown member
/// below 1.26.20 stays a warning and the block loads.
#[test]
fn an_unknown_member_of_a_legacy_block_stays_a_warning() {
    let text = document(
        "1.21.0",
        r#"{"description": {"identifier": "demo:x", "colour": 1}, "components": {}}"#,
    );
    let block = loads(&text, &context());
    let d = block.diagnostics();
    assert!(
        d.iter()
            .any(|f| unrecognized_field(&f.code) && f.severity == Severity::Warning),
        "{d:#?}"
    );
}

/// The members of ours are no members of the cereal document: `deprecated` and
/// `deprecated_event_handlers` are unknown (`0x4`), `ordered_v1_custom_components` is bound
/// and deprecated by name (`0x200`); each rejects a cereal block, in a permutation as at the
/// root.
#[test]
fn the_members_of_ours_reject_a_cereal_block() {
    let deprecated_member = |c: &Code| matches!(c.id(), "core/member_deprecated");
    for (member, code, path) in [
        (
            r#""deprecated": {}"#,
            unrecognized_field as fn(&Code) -> bool,
            "deprecated",
        ),
        (
            r#""deprecated_event_handlers": {}"#,
            unrecognized_field,
            "deprecated_event_handlers",
        ),
        (
            r#""ordered_v1_custom_components": []"#,
            deprecated_member,
            "ordered_v1_custom_components",
        ),
    ] {
        let root = document(
            "1.26.20",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{}}, {member}}}"#
            ),
        );
        let d = rejected(&root, &context());
        let found = found_at(&d, code, path);
        assert_eq!(found.len(), 1, "{member}: {d:#?}");
        assert_eq!(found[0].severity, Severity::Error, "{member}");
        if path == "deprecated_event_handlers" {
            continue;
        }
        let permutation = document(
            "1.26.20",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{}}, "permutations": [{{"condition": "1", "components": {{}}, {member}}}]}}"#
            ),
        );
        let d = rejected(&permutation, &context());
        let found = found_at(&d, code, &format!("permutations/0/{path}"));
        assert_eq!(found.len(), 1, "{member}: {d:#?}");
    }
}

/// In a legacy document they are silent unknown members (their only binds are the 1.26.20
/// ones): kept as unknown JSON, an information of ours.
#[test]
fn base_game_members_of_a_legacy_block_are_kept_as_unknown_members() {
    let components = BASE_GAME_MEMBERS;
    let unknown = |c: &Code| matches!(c.id(), "core/unrecognized_field");
    let loaded = loads(
        &document(
            "1.21.60",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {components}}}"#
            ),
        ),
        &ucf(),
    );
    let Some(MaterialInstanceEntry::Instance(instance)) = loaded
        .components
        .get::<MaterialInstances>()
        .and_then(|m| m.0.get("*"))
    else {
        panic!()
    };
    let components_at = bedrock_addon_json::JsonPath::of_keys(["minecraft:block", "components"]);
    let instance_at = components_at
        .child("minecraft:material_instances")
        .child("*");
    assert!(
        instance.dithering.is_none() && loaded.unknown().get(&instance_at, "dithering").is_some()
    );
    let rule = loaded.components.get::<ConnectionRule>().unwrap();
    let rule_at = components_at.child("minecraft:connection_rule");
    assert!(
        rule.vanilla_connections_from.is_none()
            && loaded
                .unknown()
                .get(&rule_at, "vanilla_connections_from")
                .is_some()
    );
    assert!(has_at(
        loaded.diagnostics(),
        unknown,
        Severity::Info,
        "*/dithering"
    ));
    assert!(has_at(
        loaded.diagnostics(),
        unknown,
        Severity::Info,
        "vanilla_connections_from"
    ));
}

#[test]
fn internal_vanilla_data_is_an_unknown_member_outside_the_base_game() {
    let d = rejected(
        &block(
            r#", "internal_vanilla_data": {"block_id": 7, "material": "plant"}"#,
            "{}",
        ),
        &context(),
    );
    assert!(has_at(
        &d,
        |c| matches!(c.id(), "core/unrecognized_field"),
        Severity::Error,
        "internal_vanilla_data"
    ));
}

/// The legacy description loader reads by name and says nothing of `internal_vanilla_data`: it
/// is kept as an unknown member, with an information of ours.
#[test]
fn internal_vanilla_data_of_a_legacy_block_is_kept_as_an_unknown_member() {
    let text = document(
        "1.21.0",
        r#"{"description": {"identifier": "demo:x", "internal_vanilla_data": {"block_id": 7, "material": "plant"}}, "components": {}}"#,
    );
    let loaded = loads(&text, &context());
    assert!(loaded.description.internal_vanilla_data.is_none());
    let description = bedrock_addon_json::JsonPath::of_keys(["minecraft:block", "description"]);
    assert!(
        loaded
            .unknown()
            .get(&description, "internal_vanilla_data")
            .is_some()
    );
    assert!(has_at(
        loaded.diagnostics(),
        |c| matches!(c.id(), "core/unrecognized_field"),
        Severity::Info,
        "internal_vanilla_data"
    ));
}

/// A struct that says nothing reports its unknown members and holds none for the write-back,
/// where the structs around it keep theirs: the range of an offset axis is read beside the axis.
#[test]
fn an_unknown_member_of_a_range_is_reported_where_its_axis_keeps_its_own() {
    let loaded = loads(
        &document(
            "1.21.120",
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:random_offset": {"x": {"range": {"min": 0, "max": 1, "zz": 1}, "yy": 2}}}}"#,
        ),
        &ucf(),
    );
    let axis_at = bedrock_addon_json::JsonPath::of_keys([
        "minecraft:block",
        "components",
        "minecraft:random_offset",
        "x",
    ]);
    assert!(
        loaded.unknown().get(&axis_at, "yy").is_some(),
        "the axis keeps"
    );
    assert!(
        loaded
            .unknown()
            .get(&axis_at.child("range"), "zz")
            .is_none(),
        "the range reports"
    );
}

/// `events` is the JSON name of the deprecated handlers in a 1.26.20 document,
/// bound and deprecated by name (`deprecateName`): cereal's 0x200
/// `member "events" is deprecated`, an error in both masks that rejects the block.
#[test]
fn events_of_a_1_26_20_document_reject_the_block() {
    let text = document(
        "1.26.20",
        r#"{"description": {"identifier": "demo:x"}, "components": {},
            "events": {"hiss": {"condition": "q.block_state('demo:a')", "responses": [{"run_command": {"command": ["say hi"]}}], "note": 1}}}"#,
    );
    let d = rejected(&text, &context());
    assert!(
        d.iter()
            .any(|f| matches!(f.code.id(), "core/member_deprecated")
                && f.severity == Severity::Error
                && f.code.to_string() == "member \"events\" is deprecated"
                && f.location.json_path.to_string().ends_with("events")),
        "{d:#?}"
    );
}

/// The game checks that a member is deprecated before it
/// reads it and then skips the value, so `"events": null` gets the
/// deprecation alone, not also the null rule's type error.
#[test]
fn a_null_events_member_of_a_1_26_20_document_is_told_as_deprecated_alone() {
    let text = document(
        "1.26.20",
        r#"{"description": {"identifier": "demo:x"}, "components": {}, "events": null}"#,
    );
    let d = rejected(&text, &context());
    let at_events: Vec<String> = d
        .iter()
        .filter(|f| f.location.json_path.to_string().ends_with("events"))
        .map(|f| format!("{:?} {}", f.severity, f.code))
        .collect();
    assert_eq!(
        at_events,
        ["Error member \"events\" is deprecated"],
        "{d:#?}"
    );
}

/// `entity_storage` is no member of the 1.26.20 component.
#[test]
fn entity_storage_is_unknown_in_a_1_26_20_document() {
    let older = document(
        "1.26.20",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:block_entity": {"entity_storage": true}}}"#,
    );
    let d = rejected(&older, &ucf());
    assert_eq!(
        found_at(
            &d,
            unrecognized_field,
            "components/minecraft:block_entity/entity_storage"
        )
        .len(),
        1,
        "{d:#?}"
    );
}

/// `internal_vanilla_data` is the base game's: elsewhere the load fails (`loader-10`).
#[test]
fn internal_vanilla_data_outside_the_base_game_refuses_the_block() {
    let d = rejected(&game_test_document("loader-10"), &context());
    assert!(
        found_at(&d, unrecognized_field, "description/internal_vanilla_data")
            .iter()
            .any(|f| f.severity == Severity::Error),
        "{d:#?}"
    );
}

/// `description.use_beta_features` is no member of 1.26.60: no beta gate; the member is an
/// unknown one, a warning of the legacy reader.
#[test]
fn use_beta_features_of_a_legacy_block_is_an_unknown_member() {
    let beta = loads(
        &document(
            "1.21.0",
            r#"{"description": {"identifier": "demo:x", "use_beta_features": true}, "components": {}}"#,
        ),
        &context(),
    );
    let d = beta.diagnostics();
    assert!(
        !d.iter()
            // By kind: the definitions that were `BetaFeaturesNotEnabled` and their neighbours.
            .any(|f| f.code.kind() == Kind::Toggle),
        "{d:#?}"
    );
    assert!(
        d.iter()
            .any(|f| matches!(f.code.id(), "core/unrecognized_field")
                && f.severity == Severity::Warning
                && f.location.json_path.to_string()
                    == "minecraft:block/description/use_beta_features"),
        "{d:#?}"
    );
}

/// In a cereal document `use_beta_features` is unknown, `0x4` in a strict slice: the block is
/// not loaded, whatever its value and the Beta APIs.
#[test]
fn use_beta_features_of_a_cereal_block_refuses_it() {
    let mut beta = allow_listed();
    beta.beta_apis = true;
    for (value, cx) in [("true", &beta), ("false", &context()), ("7", &context())] {
        let payload = format!(
            r#"{{"description": {{"identifier": "demo:x", "use_beta_features": {value}}}, "components": {{}}}}"#
        );
        let d = rejected(&document("1.26.20", &payload), cx);
        assert!(
            d.iter()
                .any(|f| matches!(f.code.id(), "core/unrecognized_field")
                    && f.severity == Severity::Error
                    && f.location.json_path.to_string()
                        == "minecraft:block/description/use_beta_features"),
            "{d:#?}"
        );
    }
}

/// The newest format has no such member: a cereal document that holds it is refused (an unknown
/// member of a strict slice).
#[test]
fn deprecated_event_handlers_of_a_cereal_document_refuses_it() {
    let d = rejected(
        &document(
            "1.26.20",
            r#"{"description": {"identifier": "demo:x"}, "components": {}, "deprecated_event_handlers": {"e": {}}}"#,
        ),
        &allow_listed(),
    );
    assert!(
        d.iter()
            .any(|f| matches!(f.code.id(), "core/unrecognized_field")
                && f.severity == Severity::Error
                && f.location.json_path.to_string() == "minecraft:block/deprecated_event_handlers"),
        "{d:#?}"
    );
}

/// The newest format has no such member: the document is refused at it.
#[test]
fn deprecated_event_handlers_of_a_cereal_document_is_refused_at_the_member() {
    let d = rejected(
        &document(
            "1.26.20",
            r#"{"description": {"identifier": "demo:x"}, "components": {}, "deprecated_event_handlers": {"e": {"sequence": [{"probability": "x"}]}}}"#,
        ),
        &allow_listed(),
    );
    assert!(
        d.iter()
            .any(|f| matches!(f.code.id(), "core/unrecognized_field")
                && f.severity == Severity::Error),
        "{d:#?}"
    );
}

/// Unknown members of a cereal document refuse it, each told where it is (strict slice).
#[test]
fn unknown_members_of_a_cereal_document_are_each_refused_where_they_are() {
    let strict = document(
        "1.26.20",
        r#"{"description": {"identifier": "demo:x", "note": 1}, "components": {
            "minecraft:material_instances": {"*": {"texture": "x", "shininess": 2}}},
          "permutations": [{"condition": "1", "components": {}, "comment": "hi"}], "author": "me"}"#,
    );
    let d = rejected(&strict, &context());
    for member in [
        "description/note",
        "components/minecraft:material_instances/*/shininess",
        "permutations/0/comment",
        "author",
    ] {
        assert!(
            d.iter().any(
                |f| f.severity == bedrock_addon_core::diagnostic::Severity::Error
                    && f.location.json_path.to_string() == format!("minecraft:block/{member}")
            ),
            "{member}: {d:#?}"
        );
    }
}
