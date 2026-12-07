//! Every scalar member of an atomic client entity, read from every JSON type: each line pins
//! what the load says (code, severity, path, span) and, when the document loads, the document
//! written back.

use std::fmt::Write as _;

use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_test_support::{assert_scalar_table, scalar_outcome, scalar_table};

use super::EntityClientAtomic;

/// Loads `text` as an atomic client entity file.
fn load(text: &str) -> Result<Document<EntityClientAtomic>, Rejected> {
    EntityClientAtomic::parse(
        &PackPath::from_static("atomic_client_entities/wisp.json"),
        text.as_bytes(),
        &LoadContext::detached(),
    )
}

/// The documents the table reads, `@@` standing for the value.
const PLACES: &[(&str, &str)] = &[
    (
        "aabb.width",
        r#"{"format_version": "beta", "minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"}, "components": {"minecraft:aabb_dimensions": {"width": @@, "height": 1}}}}"#,
    ),
    (
        "aabb.height",
        r#"{"format_version": "beta", "minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"}, "components": {"minecraft:aabb_dimensions": {"width": 1, "height": @@}}}}"#,
    ),
    (
        "avoidance.offsets[0][0]",
        r#"{"format_version": "beta", "minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"}, "components": {"minecraft:companion_block_avoidance": {"backup_anchor_offsets": [[@@, 0, 0]]}}}}"#,
    ),
    (
        "avoidance.require_hidden_before_fallback",
        r#"{"format_version": "beta", "minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"}, "components": {"minecraft:companion_block_avoidance": {"backup_anchor_offsets": [], "require_hidden_before_fallback": @@}}}}"#,
    ),
    (
        "avoidance.anchor_switch_cooldown",
        r#"{"format_version": "beta", "minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"}, "components": {"minecraft:companion_block_avoidance": {"backup_anchor_offsets": [], "anchor_switch_cooldown": @@}}}}"#,
    ),
    (
        "clipping.min_hidden_seconds",
        r#"{"format_version": "beta", "minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"}, "components": {"minecraft:companion_block_clipping": {"min_hidden_seconds": @@}}}}"#,
    ),
    (
        "clipping.reveal_boundary.margin",
        r#"{"format_version": "beta", "minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"}, "components": {"minecraft:companion_block_clipping": {"reveal_boundary": {"margin": @@}}}}}"#,
    ),
    (
        "scripts.initialize[0]",
        r#"{"format_version": "beta", "minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp", "scripts": {"initialize": [@@]}}}}"#,
    ),
];

#[test]
fn every_scalar_member_reads_as_pinned() {
    assert_scalar_table(
        &scalar_table(PLACES, |text| scalar_outcome(load(text))),
        EXPECTED,
    );
}

/// The table as the members read it.
const EXPECTED: &str = r#"aabb.width "x" => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:aabb_dimensions/width 160+3]
aabb.width "5" => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:aabb_dimensions/width 160+3]
aabb.width 5 => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"},"components": {"minecraft:aabb_dimensions": {"width": 5.0,"height": 1.0}}}} []
aabb.width 0.5 => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"},"components": {"minecraft:aabb_dimensions": {"width": 0.5,"height": 1.0}}}} []
aabb.width -1 => rejected [entity_client_atomic/not_negative_text Error minecraft:atomic_client_entity/components/minecraft:aabb_dimensions/width -]
aabb.width true => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:aabb_dimensions/width 160+4]
aabb.width null => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:aabb_dimensions/width 160+4]
aabb.width 1e39 => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"},"components": {"minecraft:aabb_dimensions": {"width": 3.4028235e38,"height": 1.0}}}} [core/invalid_value Info minecraft:atomic_client_entity/components/minecraft:aabb_dimensions/width 160+4]
aabb.width 18446744073709551616 => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"},"components": {"minecraft:aabb_dimensions": {"width": 1.8446744e19,"height": 1.0}}}} []
aabb.width [] => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:aabb_dimensions/width 160+2]
aabb.width {} => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:aabb_dimensions/width 160+2]
aabb.height "x" => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:aabb_dimensions/height 173+3]
aabb.height "5" => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:aabb_dimensions/height 173+3]
aabb.height 5 => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"},"components": {"minecraft:aabb_dimensions": {"width": 1.0,"height": 5.0}}}} []
aabb.height 0.5 => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"},"components": {"minecraft:aabb_dimensions": {"width": 1.0,"height": 0.5}}}} []
aabb.height -1 => rejected [entity_client_atomic/not_negative_text Error minecraft:atomic_client_entity/components/minecraft:aabb_dimensions/height -]
aabb.height true => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:aabb_dimensions/height 173+4]
aabb.height null => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:aabb_dimensions/height 173+4]
aabb.height 1e39 => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"},"components": {"minecraft:aabb_dimensions": {"width": 1.0,"height": 3.4028235e38}}}} [core/invalid_value Info minecraft:atomic_client_entity/components/minecraft:aabb_dimensions/height 173+4]
aabb.height 18446744073709551616 => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"},"components": {"minecraft:aabb_dimensions": {"width": 1.0,"height": 1.8446744e19}}}} []
aabb.height [] => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:aabb_dimensions/height 173+2]
aabb.height {} => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:aabb_dimensions/height 173+2]
avoidance.offsets[0][0] "x" => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/backup_anchor_offsets/0/0 188+3]
avoidance.offsets[0][0] "5" => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/backup_anchor_offsets/0/0 188+3]
avoidance.offsets[0][0] 5 => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"},"components": {"minecraft:companion_block_avoidance": {"backup_anchor_offsets": [[5.0,0.0,0.0]]}}}} []
avoidance.offsets[0][0] 0.5 => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"},"components": {"minecraft:companion_block_avoidance": {"backup_anchor_offsets": [[0.5,0.0,0.0]]}}}} []
avoidance.offsets[0][0] -1 => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"},"components": {"minecraft:companion_block_avoidance": {"backup_anchor_offsets": [[-1.0,0.0,0.0]]}}}} []
avoidance.offsets[0][0] true => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/backup_anchor_offsets/0/0 188+4]
avoidance.offsets[0][0] null => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/backup_anchor_offsets/0/0 188+4]
avoidance.offsets[0][0] 1e39 => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/backup_anchor_offsets/0/0 188+4]
avoidance.offsets[0][0] 18446744073709551616 => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"},"components": {"minecraft:companion_block_avoidance": {"backup_anchor_offsets": [[1.8446744e19,0.0,0.0]]}}}} []
avoidance.offsets[0][0] [] => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/backup_anchor_offsets/0/0 188+2]
avoidance.offsets[0][0] {} => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/backup_anchor_offsets/0/0 188+2]
avoidance.require_hidden_before_fallback "x" => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/require_hidden_before_fallback 224+3]
avoidance.require_hidden_before_fallback "5" => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/require_hidden_before_fallback 224+3]
avoidance.require_hidden_before_fallback 5 => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/require_hidden_before_fallback 224+1]
avoidance.require_hidden_before_fallback 0.5 => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/require_hidden_before_fallback 224+3]
avoidance.require_hidden_before_fallback -1 => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/require_hidden_before_fallback 224+2]
avoidance.require_hidden_before_fallback true => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"},"components": {"minecraft:companion_block_avoidance": {"backup_anchor_offsets": [],"require_hidden_before_fallback": true}}}} []
avoidance.require_hidden_before_fallback null => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/require_hidden_before_fallback 224+4]
avoidance.require_hidden_before_fallback 1e39 => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/require_hidden_before_fallback 224+4]
avoidance.require_hidden_before_fallback 18446744073709551616 => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/require_hidden_before_fallback 224+20]
avoidance.require_hidden_before_fallback [] => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/require_hidden_before_fallback 224+2]
avoidance.require_hidden_before_fallback {} => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/require_hidden_before_fallback 224+2]
avoidance.anchor_switch_cooldown "x" => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/anchor_switch_cooldown 216+3]
avoidance.anchor_switch_cooldown "5" => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/anchor_switch_cooldown 216+3]
avoidance.anchor_switch_cooldown 5 => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"},"components": {"minecraft:companion_block_avoidance": {"backup_anchor_offsets": [],"anchor_switch_cooldown": 5}}}} []
avoidance.anchor_switch_cooldown 0.5 => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/anchor_switch_cooldown 216+3]
avoidance.anchor_switch_cooldown -1 => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/anchor_switch_cooldown 216+2]
avoidance.anchor_switch_cooldown true => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/anchor_switch_cooldown 216+4]
avoidance.anchor_switch_cooldown null => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/anchor_switch_cooldown 216+4]
avoidance.anchor_switch_cooldown 1e39 => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/anchor_switch_cooldown 216+4]
avoidance.anchor_switch_cooldown 18446744073709551616 => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/anchor_switch_cooldown 216+20]
avoidance.anchor_switch_cooldown [] => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/anchor_switch_cooldown 216+2]
avoidance.anchor_switch_cooldown {} => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_avoidance/anchor_switch_cooldown 216+2]
clipping.min_hidden_seconds "x" => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_clipping/min_hidden_seconds 182+3]
clipping.min_hidden_seconds "5" => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_clipping/min_hidden_seconds 182+3]
clipping.min_hidden_seconds 5 => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"},"components": {"minecraft:companion_block_clipping": {"min_hidden_seconds": 5.0}}}} []
clipping.min_hidden_seconds 0.5 => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"},"components": {"minecraft:companion_block_clipping": {"min_hidden_seconds": 0.5}}}} []
clipping.min_hidden_seconds -1 => rejected [entity_client_atomic/not_negative_text Error minecraft:atomic_client_entity/components/minecraft:companion_block_clipping/min_hidden_seconds -]
clipping.min_hidden_seconds true => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_clipping/min_hidden_seconds 182+4]
clipping.min_hidden_seconds null => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_clipping/min_hidden_seconds 182+4]
clipping.min_hidden_seconds 1e39 => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"},"components": {"minecraft:companion_block_clipping": {"min_hidden_seconds": 3.4028235e38}}}} [core/invalid_value Info minecraft:atomic_client_entity/components/minecraft:companion_block_clipping/min_hidden_seconds 182+4]
clipping.min_hidden_seconds 18446744073709551616 => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"},"components": {"minecraft:companion_block_clipping": {"min_hidden_seconds": 1.8446744e19}}}} []
clipping.min_hidden_seconds [] => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_clipping/min_hidden_seconds 182+2]
clipping.min_hidden_seconds {} => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_clipping/min_hidden_seconds 182+2]
clipping.reveal_boundary.margin "x" => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_clipping/reveal_boundary/margin 190+3]
clipping.reveal_boundary.margin "5" => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_clipping/reveal_boundary/margin 190+3]
clipping.reveal_boundary.margin 5 => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"},"components": {"minecraft:companion_block_clipping": {"reveal_boundary": {"margin": 5.0}}}}} []
clipping.reveal_boundary.margin 0.5 => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"},"components": {"minecraft:companion_block_clipping": {"reveal_boundary": {"margin": 0.5}}}}} []
clipping.reveal_boundary.margin -1 => rejected [entity_client_atomic/not_negative_text Error minecraft:atomic_client_entity/components/minecraft:companion_block_clipping/reveal_boundary/margin -]
clipping.reveal_boundary.margin true => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_clipping/reveal_boundary/margin 190+4]
clipping.reveal_boundary.margin null => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_clipping/reveal_boundary/margin 190+4]
clipping.reveal_boundary.margin 1e39 => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"},"components": {"minecraft:companion_block_clipping": {"reveal_boundary": {"margin": 3.4028235e38}}}}} [core/invalid_value Info minecraft:atomic_client_entity/components/minecraft:companion_block_clipping/reveal_boundary/margin 190+4]
clipping.reveal_boundary.margin 18446744073709551616 => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"},"components": {"minecraft:companion_block_clipping": {"reveal_boundary": {"margin": 1.8446744e19}}}}} []
clipping.reveal_boundary.margin [] => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_clipping/reveal_boundary/margin 190+2]
clipping.reveal_boundary.margin {} => rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_clipping/reveal_boundary/margin 190+2]
scripts.initialize[0] "x" => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp","scripts": {"initialize": ["x"]}}}} [core/molang_not_checked Info minecraft:atomic_client_entity -]
scripts.initialize[0] "5" => loaded {"format_version": "beta","minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp","scripts": {"initialize": ["5"]}}}} [core/molang_not_checked Info minecraft:atomic_client_entity -]
scripts.initialize[0] 5 => rejected [core/invalid_type Error minecraft:atomic_client_entity/description/scripts/initialize/0 132+1]
scripts.initialize[0] 0.5 => rejected [core/invalid_type Error minecraft:atomic_client_entity/description/scripts/initialize/0 132+3]
scripts.initialize[0] -1 => rejected [core/invalid_type Error minecraft:atomic_client_entity/description/scripts/initialize/0 132+2]
scripts.initialize[0] true => rejected [core/invalid_type Error minecraft:atomic_client_entity/description/scripts/initialize/0 132+4]
scripts.initialize[0] null => rejected [core/invalid_type Error minecraft:atomic_client_entity/description/scripts/initialize/0 132+4]
scripts.initialize[0] 1e39 => rejected [core/invalid_type Error minecraft:atomic_client_entity/description/scripts/initialize/0 132+4]
scripts.initialize[0] 18446744073709551616 => rejected [core/invalid_type Error minecraft:atomic_client_entity/description/scripts/initialize/0 132+20]
scripts.initialize[0] [] => rejected [core/invalid_type Error minecraft:atomic_client_entity/description/scripts/initialize/0 132+2]
scripts.initialize[0] {} => rejected [core/invalid_type Error minecraft:atomic_client_entity/description/scripts/initialize/0 132+2]
"#;

/// Documents with a struct member written `null`: what the slice's null rule makes of it,
/// told once (rejected where the input rejects nulls, read as its defaults elsewhere).
const NULL_STRUCTS: &[&str] = &[
    r#"{"format_version": "beta", "minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"}, "components": {"minecraft:aabb_dimensions": null}}}"#,
    r#"{"format_version": "beta", "minecraft:atomic_client_entity": {"description": {"identifier": "demo:wisp"}, "components": {"minecraft:companion_block_clipping": {"reveal_boundary": null}}}}"#,
];

#[test]
fn a_null_struct_member_reads_as_pinned() {
    let mut table = String::new();
    for text in NULL_STRUCTS {
        let _ = writeln!(table, "{}", scalar_outcome(load(text)));
    }
    assert!(
        table == NULL_STRUCTS_EXPECTED,
        "--- actual ---\n{table}--- end ---"
    );
}

/// The null struct table.
const NULL_STRUCTS_EXPECTED: &str = r"rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:aabb_dimensions 150+4]
rejected [core/invalid_type Error minecraft:atomic_client_entity/components/minecraft:companion_block_clipping/reveal_boundary 179+4]
";

/// The statements of `initialize` and `pre_animation` are the Molang fields of the family. The
/// render controllers are names (the object form is refused on read, so the walk of even a
/// hand-built condition visits nothing) and an `animate` entry's two expressions compile only
/// in the client entity the game converts it into.
#[test]
fn the_molang_walk_visits_the_scripts_alone() {
    use bedrock_addon_core::id::EntityClientAtomicId;
    use bedrock_addon_core::molang::{Molang, MolangFieldSpec, MolangSource, visit_fields_under};
    use bedrock_addon_json::JsonPath;
    use bedrock_addon_shared_visual::ControllerUse;

    let mut entity = EntityClientAtomic::new(EntityClientAtomicId::parse("demo:wisp"));
    let mut condition = indexmap::IndexMap::new();
    condition.insert("controller.render.wisp".to_owned(), Molang::Const(1.0));
    entity.description.render_controllers = Some(vec![ControllerUse::Conditional(condition)]);
    entity.description.scripts = Some(super::AtomicScripts {
        initialize: Some(vec![MolangSource::string_without_context("v.x = 1;")]),
        pre_animation: None,
        animate: Some(vec![super::AnimateEntry::Conditional(
            super::ConditionalAnimateEntry {
                name: "idle".to_owned(),
                blend_weight: Some(Molang::Const(0.5)),
                condition: Some(Molang::Expr(MolangSource::string_without_context("v.on"))),
            },
        )]),
    });
    let mut seen = Vec::new();
    visit_fields_under(
        &mut entity,
        &JsonPath::new(),
        &MolangFieldSpec::DEFAULT,
        |field| seen.push(field.path.to_string()),
    );
    assert_eq!(seen, ["description/scripts/initialize/0"]);
}
