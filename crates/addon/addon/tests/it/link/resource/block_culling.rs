//! The culling rules a block's `minecraft:geometry` names against the culling rules of the
//! resource stack, and the culling layer a `same_culling_layer` rule needs.

use bedrock_addon::diagnostic::{Diagnostic, Diagnostics, Phase, ReferenceHint, Severity};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::common::{Told, hint, told};
#[cfg(feature = "molang")]
use crate::link::common::{behavior_pack, resource_pack, stacks_of};
use crate::link::common::{hosted, link, link_with};

pub(super) const BLOCK: &str = "blocks/lamp.json";
pub(super) const RULES: &str = "block_culling/lamp.json";
pub(super) const GEOMETRY_FILE: &str = "models/blocks/lamp.geo.json";
const CULLING: &str = "minecraft:block/components/minecraft:geometry/culling";

/// A block `demo:lamp` whose `minecraft:geometry` is `geometry.lamp` with `members` added,
/// and with `more` after the block's components.
pub(super) fn block_with(members: &str, more: &str) -> String {
    format!(
        r#"{{"format_version": "1.26.20", "minecraft:block": {{"description": {{"identifier": "demo:lamp"}}, "components": {{"minecraft:geometry": {{"identifier": "geometry.lamp"{members}}}, "minecraft:material_instances": {{"*": {{"texture": "lamp"}}}}}}{more}}}}}"#
    )
}

pub(super) fn block(members: &str) -> String {
    block_with(members, "")
}

/// `geometry.lamp`: the bone `body` with two cubes and the bone `Arm` with none.
pub(super) const GEOMETRY: &str = r#"{"format_version": "1.21.0", "minecraft:geometry": [{"description": {"identifier": "geometry.lamp", "texture_width": 16, "texture_height": 16}, "bones": [{"name": "body", "cubes": [{"origin": [0, 0, 0], "size": [1, 1, 1], "uv": [0, 0]}, {"origin": [1, 0, 0], "size": [1, 1, 1], "uv": [0, 0]}]}, {"name": "Arm"}]}]}"#;

/// The culling rules `id` at 1.21.80 with `rules`.
fn culling_of(id: &str, rules: &str) -> String {
    format!(
        r#"{{"format_version": "1.21.80", "minecraft:block_culling_rules": {{"description": {{"identifier": "{id}"}}, "rules": [{rules}]}}}}"#
    )
}

pub(super) fn culling(rules: &str) -> String {
    culling_of("demo:lamp_culling", rules)
}

pub(super) const WHOLE_BODY: &str = r#"{"geometry_part": {"bone": "body"}, "direction": "up"}"#;
pub(super) const NAMED: &str = r#", "culling": "demo:lamp_culling""#;

/// The findings whose reference is of `kind`.
pub(super) fn of_kind(found: &Diagnostics, kind: &str) -> Vec<Told> {
    found
        .iter()
        .map(told)
        .filter(|said| said.6 == kind)
        .collect()
}

/// The findings of the world with `block` and, in its resource pack, the geometry and the
/// culling rules `rules`.
/// The finding of the culling rules `name` no rules document has, at the block's member.
fn missing_rules(name: &str) -> Told {
    (
        "core/unresolved_reference_worded",
        Severity::Error,
        Phase::Link,
        "bp 1".to_owned(),
        BLOCK.to_owned(),
        CULLING.to_owned(),
        "culling rules",
        name.to_owned(),
    )
}

pub(super) fn linked(block: &str, rules: &str) -> Diagnostics {
    link(
        &[(BLOCK, block)],
        &[(GEOMETRY_FILE, GEOMETRY), (RULES, rules)],
    )
}

// ---- the culling rules a block names ----------------------------------------------------------

#[test]
fn culling_rules_a_pack_defines_are_no_finding() {
    let found = linked(&block(NAMED), &culling(WHOLE_BODY));
    assert_eq!(of_kind(&found, "culling rules"), []);
}

#[test]
fn a_name_no_rules_document_has_is_a_kept_error_at_the_member() {
    let found = linked(&block(r#", "culling": "demo:nope""#), &culling(WHOLE_BODY));
    // The game logs the miss at level 3 and the
    // block loads without a schematic: a kept error.
    assert_eq!(
        of_kind(&found, "culling rules"),
        [(
            "core/unresolved_reference_worded",
            Severity::Error,
            Phase::Link,
            "bp 1".to_owned(),
            BLOCK.to_owned(),
            CULLING.to_owned(),
            "culling rules",
            "demo:nope".to_owned()
        )]
    );
    let missing: Vec<&Diagnostic> = found
        .iter()
        .filter(|finding| told(finding).6 == "culling rules")
        .collect();
    assert_eq!(
        missing[0].code.to_string(),
        " -> components -> minecraft:geometry -> culling:  Missing referenced asset demo:nope"
    );
    assert_eq!(hint(missing[0]), None);
    assert!(missing[0].kept, "the block loads");
    // A kept error is no lint.
    let found = link_with(
        &[(BLOCK, &block(r#", "culling": "demo:nope""#))],
        &[],
        LoadOptions::default(),
        LinkOptions {
            lints: false,
            ..Default::default()
        },
    );
    assert_eq!(
        of_kind(&found, "culling rules"),
        [missing_rules("demo:nope")]
    );
}

#[test]
fn the_name_is_compared_as_written_with_the_near_miss_as_a_hint() {
    let found = linked(
        &block(r#", "culling": "demo:Lamp_culling""#),
        &culling(WHOLE_BODY),
    );
    let missing: Vec<&Diagnostic> = found
        .iter()
        .filter(|finding| told(finding).6 == "culling rules")
        .collect();
    assert_eq!(missing.len(), 1, "{found:#?}");
    assert_eq!(
        hint(missing[0]),
        Some(&ReferenceHint::CaseMismatch("demo:lamp_culling".to_owned()))
    );
}

#[test]
fn culling_rules_of_the_game_are_a_host_s_to_know() {
    let lamp = block(r#", "culling": "minecraft:leaves_culling""#);
    // The crate has no list of the game's culling rules: without a host the name misses.
    let found = link(&[(BLOCK, &lamp)], &[]);
    assert_eq!(
        of_kind(&found, "culling rules"),
        [missing_rules("minecraft:leaves_culling")]
    );
    let found = link_with(
        &[(BLOCK, &lamp)],
        &[],
        hosted(&[("culling rules", "minecraft:leaves_culling")]),
        LinkOptions::default(),
    );
    assert_eq!(of_kind(&found, "culling rules"), []);
    let found = link_with(&[(BLOCK, &lamp)], &[], hosted(&[]), LinkOptions::default());
    assert_eq!(
        of_kind(&found, "culling rules"),
        [missing_rules("minecraft:leaves_culling")]
    );
}

#[test]
fn a_permutation_s_geometry_is_checked_at_its_own_path() {
    let lamp = block_with(
        NAMED,
        r#", "permutations": [{"condition": "true", "components": {"minecraft:geometry": {"identifier": "geometry.lamp", "culling": "demo:nope"}, "minecraft:material_instances": {"*": {"texture": "lamp"}}}}]"#,
    );
    let found = linked(&lamp, &culling(WHOLE_BODY));
    let told: Vec<String> = of_kind(&found, "culling rules")
        .into_iter()
        .map(|said| said.5)
        .collect();
    assert_eq!(
        told,
        ["minecraft:block/permutations/0/components/minecraft:geometry/culling"],
        "{found:#?}"
    );
}

/// One of the packs allowed the legacy creator features: `minecraft:geometry` (released
/// 1.19.40, `requires = [LCF]`) loads in a file below its release.
#[cfg(feature = "molang")]
const ALLOW_LISTED: u128 = 0xda09_e399_6f5e_4287_a013_4cf1_3de3_2166;

/// A block of format 1.18.0 of an allow-listed pack whose `minecraft:geometry` is the object
/// form (`{"geometry": …}`) in its own components and in a permutation behind one the load
/// takes out (a condition the block-state rule rejects and the default rule compiles
/// and a `minecraft:sound` there refuses the block now): the 1.19.10 unwrap moves the geometry
/// to the component itself, and the rule names
/// the `culling` the file has, `…/minecraft:geometry/geometry/culling`, at the permutation's
/// index in the file.
#[cfg(feature = "molang")]
#[test]
fn a_culling_an_unwrap_moved_is_named_at_the_member_the_file_has() {
    let lamp = r#"{"format_version": "1.18.0", "minecraft:block": {
        "description": {"identifier": "demo:lamp", "properties": {"demo:lit": [false, true]}},
        "components": {"minecraft:geometry": {"geometry": {"identifier": "geometry.lamp", "culling": "demo:nope"}}},
        "permutations": [
            {"condition": "q.is_baby", "components": {"minecraft:friction": 0.4}},
            {"condition": "q.block_property('demo:lit') == true", "components": {"minecraft:geometry": {"geometry": {"identifier": "geometry.lamp", "culling": "demo:none"}}}}
        ]}}"#;
    let set = stacks_of(
        vec![behavior_pack(ALLOW_LISTED, &[(BLOCK, lamp)])],
        vec![resource_pack(
            2,
            &[(GEOMETRY_FILE, GEOMETRY), (RULES, &culling(WHOLE_BODY))],
        )],
        LoadOptions {
            molang: Some(std::sync::Arc::new(
                bedrock_addon::molang::MolangCheck::new(),
            )),
            ..LoadOptions::default()
        },
    );
    let blocks = set.behavior.blocks_server();
    let block = blocks
        .iter()
        .next()
        .unwrap_or_else(|| {
            panic!(
                "{:#?}",
                blocks
                    .diagnostics()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
            )
        })
        .1;
    assert_eq!(block.permutations.len(), 1, "{:#?}", block.diagnostics());
    let found = set.link_with(&LinkOptions::default());
    let told: Vec<String> = of_kind(&found, "culling rules")
        .into_iter()
        .map(|said| said.5)
        .collect();
    assert_eq!(
        told,
        [
            "minecraft:block/components/minecraft:geometry/geometry/culling",
            "minecraft:block/permutations/1/components/minecraft:geometry/geometry/culling",
        ],
        "{found:#?}"
    );
}

#[test]
fn a_geometry_without_a_culling_name_is_no_reference() {
    // No `culling`, an empty one, and the short form of the component.
    for lamp in [
        block(""),
        block(r#", "culling": """#),
        r#"{"format_version": "1.26.20", "minecraft:block": {"description": {"identifier": "demo:lamp"}, "components": {"minecraft:geometry": "geometry.lamp", "minecraft:material_instances": {"*": {"texture": "lamp"}}}}}"#.to_owned(),
    ] {
        let found = linked(&lamp, &culling(WHOLE_BODY));
        assert_eq!(of_kind(&found, "culling rules"), [], "{lamp}");
    }
}

// ---- the culling layer ------------------------------------------------------------------------

const SAME_LAYER: &str =
    r#"{"condition": "same_culling_layer", "geometry_part": {"bone": "body"}, "direction": "up"}"#;
const NO_LAYER: &str =
    "culling condition specified is same_culling_layer, but geometry has no culling layer defined";

/// The finding of a `same_culling_layer` rule at `index` of [`RULES`] used by a block without a
/// layer, at the rule's condition.
fn no_layer_at(index: usize) -> Told {
    (
        "core/no_effect_worded",
        Severity::Warning,
        Phase::Link,
        "rp 2".to_owned(),
        RULES.to_owned(),
        format!("minecraft:block_culling_rules/rules/{index}/condition"),
        "",
        String::new(),
    )
}

fn no_layer(found: &Diagnostics) -> Vec<Told> {
    found
        .iter()
        .filter(|finding| finding.code.to_string() == NO_LAYER)
        .map(told)
        .collect()
}

#[test]
fn same_culling_layer_without_a_layer_is_told_at_the_rule_s_condition() {
    // Two rules for the same part would refuse the file: the second rule hides another bone.
    let rules = culling(&format!(
        "{WHOLE_BODY}, {}",
        SAME_LAYER.replace("body", "arm")
    ));
    let found = linked(&block(NAMED), &rules);
    assert_eq!(
        no_layer(&found),
        [(
            "core/no_effect_worded",
            Severity::Warning,
            Phase::Link,
            "rp 2".to_owned(),
            RULES.to_owned(),
            "minecraft:block_culling_rules/rules/1/condition".to_owned(),
            "",
            String::new()
        )]
    );
}

#[test]
fn a_rule_two_blocks_use_is_told_once() {
    let second = block(NAMED).replace("demo:lamp\"}", "demo:lantern\"}");
    assert!(second.contains("demo:lantern"));
    let found = link(
        &[(BLOCK, &block(NAMED)), ("blocks/lantern.json", &second)],
        &[(GEOMETRY_FILE, GEOMETRY), (RULES, &culling(SAME_LAYER))],
    );
    assert_eq!(no_layer(&found), [no_layer_at(0)], "{found:#?}");
}

#[test]
fn rules_no_block_names_are_not_checked() {
    let found = linked(&block(""), &culling(SAME_LAYER));
    assert_eq!(no_layer(&found), []);
}

#[test]
fn the_undefined_culling_layer_written_out_is_no_layer() {
    let found = linked(
        &block(
            r#", "culling": "demo:lamp_culling", "culling_layer": "minecraft:culling_layer.undefined""#,
        ),
        &culling(SAME_LAYER),
    );
    assert_eq!(no_layer(&found), [no_layer_at(0)], "{found:#?}");
}

#[test]
fn a_condition_other_than_same_culling_layer_needs_no_layer() {
    let found = linked(
        &block(NAMED),
        &culling(
            r#"{"condition": "same_block", "geometry_part": {"bone": "body"}, "direction": "up"}"#,
        ),
    );
    assert_eq!(no_layer(&found), [], "{found:#?}");
}

#[test]
fn same_culling_layer_on_a_block_with_a_layer_is_no_finding() {
    let found = linked(
        &block(r#", "culling": "demo:lamp_culling", "culling_layer": "demo:hedge""#),
        &culling(SAME_LAYER),
    );
    assert_eq!(no_layer(&found), [], "{found:#?}");
    assert!(
        found.iter().all(|f| f.severity < Severity::Warning),
        "{found:#?}"
    );
}

/// Without the `geometry` feature a block's geometry is not in view: no bone and no cube is
/// checked.
#[cfg(not(feature = "geometry"))]
#[test]
fn without_the_geometry_family_no_bone_is_checked() {
    let rules = culling(r#"{"geometry_part": {"bone": "ghost"}, "direction": "up"}"#);
    let found = linked(&block(NAMED), &rules);
    assert_eq!(of_kind(&found, "bone"), []);
}
