//! Whole documents carried through the chain to the newest struct: what an older document
//! becomes, compared with snapshots, and the upgrade of a document read as written.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::{Content, JsonDocument};
use bedrock_addon_core::version::{FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::Loaded;
use bedrock_addon_family_entity_server::Entity;
use bedrock_addon_json::Value;

use crate::common::{codes, cx, doc, fixture, fixtures, json, outcome, stable};

const MINIMAL: &str = r#"{ "description": { "identifier": "demo:x" }, "components": {} }"#;

fn v(text: &str) -> FormatVersion {
    FormatVersionInput::parse(text).unwrap().version.unwrap()
}

#[test]
fn a_1_8_0_document_is_upgraded_to_the_newest_struct() {
    let outcome = outcome(&doc("1.8.0", MINIMAL), &cx());
    assert!(matches!(outcome.value, Some(Loaded::Stable(_))));
    assert!(outcome.version.upgraded);
    assert_eq!(outcome.version.parsed_as, v("1.8.0"));
    assert_eq!(outcome.original_version, v("1.8.0"));
}

#[test]
fn a_document_read_as_written_then_upgraded_equals_its_load() {
    let path = bedrock_addon_core::pack_identity::PackPath::new("entities/x.json").unwrap();
    for version in ["1.12.0", "1.20.0", "1.26.50"] {
        let text = doc(version, MINIMAL);
        let written = Entity::parse_as_written(&path, text.as_bytes(), &cx()).unwrap();
        assert_eq!(written.parsed_version(), v(version));
        let upgraded = Entity::upgrade(written, &cx()).unwrap();
        let direct = Entity::parse(&path, text.as_bytes(), &cx()).unwrap();
        assert_eq!(upgraded.value(), direct.value(), "{version}");
        assert_eq!(upgraded.version(), direct.version(), "{version}");
        assert_eq!(upgraded.diagnostics(), direct.diagnostics(), "{version}");
    }
}

#[test]
fn the_upgrade_of_a_document_read_as_written_keeps_the_unknown_members_its_load_keeps() {
    let path = bedrock_addon_core::pack_identity::PackPath::new("entities/x.json").unwrap();
    // The description keeps `is_experimental`; the payload's own member is told, and taken
    // by a step of the upgrade.
    let older = r#"{ "description": { "identifier": "demo:x", "is_experimental": false },
        "components": { "minecraft:health": { "value": 10 } }, "zz_payload": 3 }"#;
    // A 1.26.40 ranged attack's radius is an unknown member of the goal, which the 1.26.50
    // step takes into `attack_range`.
    let ranged = r#"{ "description": { "identifier": "demo:x" }, "components": {
        "minecraft:behavior.ranged_attack": { "priority": 2, "attack_radius": 15 } } }"#;
    // The newest struct's description keeps `is_experimental` as written.
    let newest = r#"{ "description": { "identifier": "demo:x", "is_experimental": false },
        "components": {} }"#;
    for (version, payload) in [
        ("1.26.60", newest),
        ("1.12.0", older),
        ("1.20.0", older),
        ("1.21.50", older),
        ("1.26.40", ranged),
    ] {
        let text = doc(version, payload);
        let direct = Entity::parse(&path, text.as_bytes(), &cx()).unwrap();
        let written = Entity::parse_as_written(&path, text.as_bytes(), &cx()).unwrap();
        let upgraded = Entity::upgrade(written, &cx()).unwrap();
        assert_eq!(upgraded.value(), direct.value(), "{version}");
        assert_eq!(upgraded.unknown(), direct.unknown(), "{version}");
        assert_eq!(upgraded.diagnostics(), direct.diagnostics(), "{version}");
    }
}

#[test]
fn a_1_16_0_document_upgrades_to_its_snapshot_and_tells_what_it_drops() {
    let found = snapshot("zombieish_1_16_0");
    // `move_towards_restriction` without `dweller` and `controlling_seat` are
    // dropped with the crate's texts; the root filter of `demo:killed` is ignored below 1.19.20.
    // The two removals are informations (the game drops them without a word),
    // and so is the ignored root filter.
    assert!(codes(&found, Severity::Warning).is_empty(), "{found:#?}");
    assert_eq!(
        crate::common::step::removed(&found),
        [
            "entity_server/component_removed_by_upgrade",
            "entity_server/member_removed_by_upgrade"
        ],
        "{found:#?}"
    );
}

#[test]
fn documents_of_1_8_0_to_1_13_0_upgrade_to_their_snapshots_without_an_error() {
    for name in [
        "cloud_1_8_0",
        "pearl_1_12_0",
        "cave_spider_1_13_0",
        "enderman_1_13_0",
    ] {
        let found = snapshot(name);
        assert!(
            codes(&found, Severity::Error).is_empty(),
            "{name}: {found:#?}"
        );
    }
}

#[test]
fn a_1_8_0_document_without_components_gets_no_fixer_op() {
    // at or below 1.8.0 without `components`, vanilla runs neither fixer section.
    let text = r#"{"format_version": "1.8.0", "minecraft:entity": {"description": {"identifier": "minecraft:wither"}}}"#;
    let (entity, found) = stable(text, &cx());
    // The 1.26.50 step's cereal upgrader is no fixer op: it sets `uses_legacy_ambient_sounds`
    // on every document it upgrades, and the wither is one of the freezing-immune mobs.
    let written = json(&entity.to_json().unwrap());
    assert_eq!(
        written
            .as_object()
            .and_then(|d| d.get("minecraft:entity"))
            .and_then(Value::as_object)
            .and_then(|p| p.get("components")),
        Some(&json(
            r#"{"minecraft:uses_legacy_ambient_sounds": {}, "minecraft:freezing_immune": {}}"#
        ))
    );
    assert!(found.is_empty(), "{found:#?}");
    // With `components`, the same document gets the 1.10.0 boss members and the later ops.
    let text = r#"{"format_version": "1.8.0", "minecraft:entity": {"description": {"identifier": "minecraft:wither"}, "components": {}}}"#;
    let (entity, _) = stable(text, &cx());
    assert!(!entity.components.is_empty());
}

/// A 1.20.0 vanilla cow with `do_not_upgrade`.
const COW_NOT_UPGRADED: &str = r#"{"format_version": "1.20.0", "minecraft:entity": {"description": {"identifier": "minecraft:cow"},
        "do_not_upgrade": true,
        "components": {"minecraft:behavior.panic": {"speed_multiplier": 1.25}, "minecraft:pushable": {"is_pushable": true, "is_pushable_by_piston": false}}}}"#;

/// With `do_not_upgrade` the fixer's section A is skipped (no `spawn_category`, no
/// `uses_legacy_friction`), sections B and C still run (`panic.damage_sources`); without the key
/// the same document gets the section-A ops.
#[test]
fn do_not_upgrade_skips_the_fixer_s_section_a() {
    let (entity, found) = stable(COW_NOT_UPGRADED, &cx());
    assert!(codes(&found, Severity::Warning).is_empty(), "{found:#?}");
    assert_eq!(entity.description.spawn_category, None);
    let written = json(&entity.to_json().unwrap());
    let components = written
        .as_object()
        .and_then(|d| d.get("minecraft:entity"))
        .and_then(Value::as_object)
        .and_then(|p| p.get("components"))
        .cloned()
        .unwrap();
    assert_eq!(
        components,
        json(
            r#"{"minecraft:behavior.panic": {"speed_multiplier": 1.25, "damage_sources": ["all"]}, "minecraft:pushable_by_entity": {"presets": [], "use_default_with_overlap_check": false}, "minecraft:uses_legacy_ambient_sounds": {}}"#
        )
    );
    let text = COW_NOT_UPGRADED.replace(r#""do_not_upgrade": true,"#, "");
    let (entity, _) = stable(&text, &cx());
    assert!(entity.description.spawn_category.is_some());
}

/// `do_not_upgrade` is a flag of the chain, not a member written back.
#[test]
fn do_not_upgrade_is_not_kept() {
    let (_, found) = stable(COW_NOT_UPGRADED, &cx());
    let payload = bedrock_addon_json::JsonPath::of_keys(["minecraft:entity"]);
    assert!(found.unknown().get(&payload, "do_not_upgrade").is_none());
}

/// Loads `chain/<name>.json` to the newest struct and compares its JSON with the snapshot.
fn snapshot(name: &str) -> bedrock_addon_core::diagnostic::Diagnostics {
    let text = fixture(&format!("chain/{name}.json"));
    let (entity, found) = stable(&text, &cx());
    // With the unknown members the load kept, as the document writes them.
    let mut written = Vec::new();
    entity
        .write_json_with(
            found.unknown(),
            &mut written,
            bedrock_addon_json::WriteStyle::default(),
        )
        .expect("the entity writes");
    let written = String::from_utf8(written).unwrap();
    let path = fixtures().join(format!("chain/{name}.latest.json"));
    if std::env::var_os("ENTITY_BLESS").is_some() {
        std::fs::write(&path, &written).unwrap();
    }
    let expected = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e} (run with ENTITY_BLESS=1)", path.display()));
    assert_eq!(
        json(&written),
        json(&expected),
        "{name}: the snapshot differs"
    );
    // The snapshot is the newest struct: reading it gives the same value.
    let (again, _) = stable(&expected, &cx());
    assert_eq!(again, entity, "{name}: the snapshot does not read back");
    found
}
