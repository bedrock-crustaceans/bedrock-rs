//! `biomes_client.json` merged over the resource stack with vanilla's merge strategy: a first
//! entry, a second file over it, inheriting, the `remove_all_prior_fog` flag, back-compat fogs,
//! bare keys, and files the merge skips.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::id::BiomeId;

use super::super::common::{
    FILE, PLAINS, fixture, found, ids, json, legacy, merged, plains, raw, rgba,
};

const FIRST_ENTRY: &str = r##"{"biomes": {"plains": {"fog_identifier": "minecraft:fog_plains", "water_surface_color": "#44AFF5"}}}"##;

/// One file's entry is read as written.
#[test]
fn a_single_file_s_entry_is_read() {
    let stack = merged(&[FIRST_ENTRY]);
    let value = legacy(&stack);
    assert_eq!(value.biomes.len(), 1);
    assert!(value.default.is_none());
    let entry = plains(&stack);
    assert_eq!(entry.water_surface_color, Some(rgba(0x44, 0xAF, 0xF5)));
    assert_eq!(entry.water_surface_transparency, None);
}

/// A first entry is copied as written, so its `fog_identifier` names no fog: an info at the
/// member, in its pack, and nothing else.
#[test]
fn a_first_entry_s_fog_identifier_names_no_fog() {
    let stack = merged(&[FIRST_ENTRY]);
    let entry = plains(&stack);
    assert!(entry.fog_ids_to_merge.is_empty());
    assert!(entry.old_fog.is_none());
    let ignored = found(&stack, |c| matches!(c.id(), "core/legacy_fog_ignored"));
    assert_eq!(ignored.len(), 1, "{ignored:#?}");
    assert_eq!(ignored[0].severity, Severity::Info);
    assert_eq!(
        ignored[0].location.json_path.to_string(),
        "biomes/minecraft:plains/fog_identifier"
    );
    assert_eq!(ignored[0].location.pack.as_ref().unwrap().name(), "pack0");
    assert_eq!(legacy(&stack).diagnostics().count(), 1);
}

/// The bare key is namespaced; the merged JSON keeps the member under the
/// namespaced key only.
#[test]
fn a_bare_key_is_merged_under_its_namespaced_name() {
    let stack = merged(&[FIRST_ENTRY]);
    assert_eq!(
        legacy(&stack).merged,
        json(
            r##"{"biomes": {"minecraft:plains": {"fog_identifier": "minecraft:fog_plains", "water_surface_color": "#44AFF5"}}}"##
        )
    );
}

/// Its pack is the entry's origin, and the layer is the file as read.
#[test]
fn an_entry_s_origin_is_its_pack_and_the_layer_is_the_file_as_read() {
    let stack = merged(&[FIRST_ENTRY]);
    let value = legacy(&stack);
    let origin = value.origin(&BiomeId::from_static(PLAINS)).unwrap();
    assert_eq!(origin.pack.name(), "pack0");
    assert_eq!(origin.path.as_str(), FILE);
    assert_eq!(value.layers().len(), 1);
    assert!(
        value.layers()[0]
            .json
            .as_object()
            .and_then(|root| root.get("biomes"))
            .and_then(bedrock_addon_json::Value::as_object)
            .is_some_and(|biomes| biomes.contains_key("plains"))
    );
}

/// An entry that lists its fogs itself has them, and is not told about.
#[test]
fn an_entry_that_lists_its_fogs_has_them() {
    let listed = merged(&[
        r#"{"biomes": {"plains": {"fog_identifier": "a:f", "fog_ids_to_merge": ["a:f", "b:g"]}}}"#,
    ]);
    assert_eq!(ids(plains(&listed)), ["a:f", "b:g"]);
    assert!(found(&listed, |c| matches!(c.id(), "core/legacy_fog_ignored")).is_empty());
}

/// A `null` entry under a bare key is dropped, not renamed.
#[test]
fn a_null_entry_under_a_bare_key_is_dropped() {
    let null = merged(&[r#"{"biomes": {"plains": null, "default": {}}}"#]);
    assert!(legacy(&null).biomes.is_empty());
    assert!(legacy(&null).default.is_some());
    assert_eq!(legacy(&null).merged, json(r#"{"biomes": {"default": {}}}"#));
}

/// The files of `a_second_file_replaces_the_fog`, lowest first.
const REPLACING: [&str; 2] = [
    r##"{"biomes": {"minecraft:plains": {"fog_identifier": "a:fog", "fog_color": "#000000"}}}"##,
    r#"{"biomes": {"minecraft:plains": {"fog_identifier": "b:fog", "inherit_from_prior_fog": false, "water_fog_distance": 3}}}"#,
];

/// The top's fog name stands; the old-style members of both
/// files are gone.
#[test]
fn a_second_file_replaces_the_fog() {
    let stack = merged(&REPLACING);
    assert_eq!(ids(plains(&stack)), ["b:fog"]);
    assert_eq!(
        raw(&stack, PLAINS),
        json(
            r#"{"fog_identifier": "b:fog", "fog_ids_to_merge": ["b:fog"], "inherit_from_prior_fog": false}"#
        )
    );
    assert!(plains(&stack).old_fog.is_none());
    assert_eq!(
        found(&stack, |c| matches!(c.id(), "core/legacy_fog_ignored")).len(),
        1
    );
}

#[test]
fn a_replaced_entry_s_origin_is_the_top_pack() {
    let stack = merged(&REPLACING);
    assert_eq!(
        legacy(&stack)
            .origin(&BiomeId::from_static(PLAINS))
            .unwrap()
            .pack
            .name(),
        "pack1"
    );
}

#[test]
fn the_layers_are_top_first() {
    let stack = merged(&REPLACING);
    let names: Vec<&str> = legacy(&stack)
        .layers()
        .iter()
        .map(|layer| layer.origin.pack.name())
        .collect();
    assert_eq!(names, ["pack1", "pack0"]);
}

const BOTTOM: &str = r#"{"biomes": {"minecraft:plains": {"fog_identifier": "a:fog"}}}"#;

/// A file over [`BOTTOM`] that inherits and names the fog `id`.
fn inherit(id: &str) -> String {
    format!(
        r##"{{"biomes": {{"minecraft:plains": {{"fog_identifier": "{id}", "inherit_from_prior_fog": true, "fog_color": "#ffffff", "water_surface_transparency": 0.5}}}}}}"##
    )
}

/// The bottom's name stays; the top's other members are copied, its
/// old-style fog is not.
#[test]
fn inheriting_appends_the_fog_and_keeps_the_lower_name() {
    let two = merged(&[BOTTOM, &inherit("b:fog")]);
    assert_eq!(ids(plains(&two)), ["b:fog"]);
    assert_eq!(
        raw(&two, PLAINS),
        json(
            r#"{"fog_identifier": "a:fog", "fog_ids_to_merge": ["b:fog"], "inherit_from_prior_fog": true, "water_surface_transparency": 0.5}"#
        )
    );
    assert_eq!(plains(&two).water_surface_transparency, Some(0.5));
    let three = merged(&[BOTTOM, &inherit("b:fog"), &inherit("c:fog")]);
    assert_eq!(ids(plains(&three)), ["b:fog", "c:fog"]);
    assert_eq!(
        raw(&three, PLAINS)
            .as_object()
            .unwrap()
            .get("fog_identifier"),
        Some(&"a:fog".into())
    );
}

#[test]
fn replacing_after_inheriting_starts_over() {
    let replaced = merged(&[
        BOTTOM,
        &inherit("b:fog"),
        r#"{"biomes": {"minecraft:plains": {"fog_identifier": "d:fog"}}}"#,
    ]);
    assert_eq!(ids(plains(&replaced)), ["d:fog"]);
}

const DEFAULTED: &str = r##"{"biomes": {"default": {"water_surface_color": "#000001"}, "a:one": {}, "a:two": {}, "a:three": {}}}"##;

/// A file over [`DEFAULTED`] whose `default` entry's `remove_all_prior_fog` is `flag`.
fn removing(flag: &str) -> String {
    format!(r#"{{"biomes": {{"default": {{"remove_all_prior_fog": {flag}}}, "b:mine": {{}}}}}}"#)
}

/// The `default` entry's flag discards every lower entry.
#[test]
fn the_default_entry_s_remove_flag_discards_every_lower_entry() {
    let cleared = merged(&[DEFAULTED, &removing("true")]);
    let keys: Vec<&str> = legacy(&cleared)
        .biomes
        .keys()
        .map(bedrock_addon::id::Id::as_str)
        .collect();
    assert_eq!(keys, ["b:mine"]);
    assert_eq!(
        legacy(&cleared)
            .default
            .as_ref()
            .unwrap()
            .water_surface_color,
        None
    );
    assert!(legacy(&cleared).origin(&BiomeId::parse("a:one")).is_none());
    let discarded = found(&cleared, |c| matches!(c.id(), "core/shadowed_definition"));
    assert_eq!(discarded.len(), 1);
    assert_eq!(discarded[0].severity, Severity::Info);
    assert_eq!(discarded[0].location.pack.as_ref().unwrap().name(), "pack0");
}

/// Without the flag everything merges.
#[test]
fn without_the_flag_every_entry_merges() {
    let kept = merged(&[DEFAULTED, &removing("false")]);
    assert_eq!(legacy(&kept).biomes.len(), 4);
    assert_eq!(
        legacy(&kept).default.as_ref().unwrap().water_surface_color,
        Some(rgba(0, 0, 1))
    );
    assert!(
        found(&kept, |c| matches!(
            c.id(),
            "core/shadowed_definition"
                | "core/shadowed_definition_worded"
                | "dimension/replaced_registration"
                | "item/overridden_by_a_higher_pack"
                | "material/variant_replaced"
        ))
        .is_empty()
    );
}

/// The flag is read on `default` only.
#[test]
fn the_remove_flag_on_a_biome_has_no_effect() {
    let stack = merged(&[
        r#"{"biomes": {"a:one": {}, "minecraft:plains": {"water_surface_transparency": 0.25}}}"#,
        r#"{"biomes": {"minecraft:plains": {"remove_all_prior_fog": true}}}"#,
    ]);
    assert_eq!(legacy(&stack).biomes.len(), 2);
    assert_eq!(plains(&stack).water_surface_transparency, Some(0.25));
    let none = found(&stack, |c| matches!(c.id(), "core/no_effect"));
    assert_eq!(none.len(), 1);
    assert_eq!(none[0].severity, Severity::Info);
    assert_eq!(
        none[0].location.json_path.to_string(),
        "biomes/minecraft:plains/remove_all_prior_fog"
    );
    assert_eq!(none[0].location.pack.as_ref().unwrap().name(), "pack1");
}

/// On `default`, and `false` on a biome, the flag is no finding.
#[test]
fn the_flag_on_default_or_false_on_a_biome_is_no_finding() {
    let fine = merged(&[
        r#"{"biomes": {"default": {"remove_all_prior_fog": true}, "minecraft:plains": {"remove_all_prior_fog": false}}}"#,
    ]);
    assert!(
        found(&fine, |c| matches!(
            c.id(),
            "biome_server/no_effect_in_nether"
                | "core/no_effect"
                | "core/no_effect_worded"
                | "material/state_ignored"
                | "recipe/no_tags"
                | "trade/weight_no_effect"
        ))
        .is_empty()
    );
}

/// Old-style fog members over an entry make it a back-compat fog; the
/// lower file's fog name survives the merge and is namespaced by the reader.
#[test]
fn old_style_fog_members_make_a_back_compat_fog() {
    let stack = merged(&[
        r#"{"biomes": {"minecraft:plains": {"fog_identifier": "fog_plains"}}}"#,
        r##"{"biomes": {"minecraft:plains": {"fog_color": "#ff0000", "water_fog_distance": 15}}}"##,
    ]);
    assert_eq!(
        raw(&stack, PLAINS),
        json(
            r##"{"fog_identifier": "fog_plains", "fog_ids_to_merge": [], "make_back_compat_fog": true, "fog_color": "#ff0000", "water_fog_distance": 15}"##
        )
    );
    let entry = plains(&stack);
    assert!(entry.fog_ids_to_merge.is_empty());
    let old = entry.old_fog.as_ref().expect("a back-compat fog");
    assert_eq!(old.fog_color, Some(rgba(255, 0, 0)));
    assert_eq!(old.water_fog_color, None);
    assert_eq!(old.water_fog_distance, Some(15.0));
    assert_eq!(
        old.fog_identifier
            .as_ref()
            .map(bedrock_addon::id::Id::as_str),
        Some("minecraft:fog_plains")
    );
}

/// Each old-style member alone makes a back-compat fog, and a namespaced name is kept.
#[test]
fn each_old_style_fog_member_alone_makes_a_back_compat_fog() {
    for member in [
        r##""fog_color": "#010203""##,
        r##""water_fog_color": "#010203""##,
        r#""water_fog_distance": 2"#,
    ] {
        let stack = merged(&[
            r#"{"biomes": {"minecraft:plains": {"fog_identifier": "a:fog", "fog_ids_to_merge": ["x:y"]}}}"#,
            &format!(r#"{{"biomes": {{"minecraft:plains": {{{member}}}}}}}"#),
        ]);
        let entry = plains(&stack);
        assert!(entry.fog_ids_to_merge.is_empty(), "{member}");
        let old = entry.old_fog.as_ref().expect(member);
        assert_eq!(
            old.fog_identifier
                .as_ref()
                .map(bedrock_addon::id::Id::as_str),
            Some("a:fog")
        );
    }
}

#[test]
fn a_fog_name_on_top_of_a_back_compat_fog_ends_it() {
    let named = merged(&[
        r#"{"biomes": {"minecraft:plains": {}}}"#,
        r##"{"biomes": {"minecraft:plains": {"fog_color": "#ff0000"}}}"##,
        r#"{"biomes": {"minecraft:plains": {"fog_identifier": "b:fog"}}}"#,
    ]);
    assert!(plains(&named).old_fog.is_none());
    assert_eq!(ids(plains(&named)), ["b:fog"]);
}

#[test]
fn members_without_a_fog_member_merge_plainly() {
    let plain = merged(&[
        r#"{"biomes": {"minecraft:plains": {"fog_ids_to_merge": ["x:y"]}}}"#,
        r#"{"biomes": {"minecraft:plains": {"water_surface_transparency": 0.5}}}"#,
    ]);
    assert_eq!(ids(plains(&plain)), ["x:y"]);
    assert!(plains(&plain).old_fog.is_none());
}

/// In one file the bare key's value replaces the namespaced one's.
#[test]
fn in_one_file_the_bare_key_replaces_the_namespaced_one() {
    for text in [
        r##"{"biomes": {"minecraft:plains": {"water_surface_color": "#000001"}, "plains": {"water_surface_color": "#000002"}}}"##,
        r##"{"biomes": {"plains": {"water_surface_color": "#000002"}, "minecraft:plains": {"water_surface_color": "#000001"}}}"##,
    ] {
        let stack = merged(&[text]);
        assert_eq!(legacy(&stack).biomes.len(), 1);
        assert_eq!(plains(&stack).water_surface_color, Some(rgba(0, 0, 2)));
    }
}

/// A key with a namespace of its own is kept as written.
#[test]
fn a_key_with_a_namespace_of_its_own_is_kept() {
    let other = merged(&[r#"{"biomes": {"myns:plains": {}}}"#]);
    assert!(
        legacy(&other)
            .biomes
            .contains_key(&BiomeId::parse("myns:plains"))
    );
    assert!(legacy(&other).get(&BiomeId::parse("myns:plains")).is_some());
    assert!(legacy(&other).get(&BiomeId::from_static(PLAINS)).is_none());
}

/// A file that is no JSON is skipped (ours: with an info; vanilla skips it silently). Our reader
/// accepts a trailing comma, so the broken file misses a colon.
#[test]
fn a_file_that_is_no_json_is_skipped_with_an_info() {
    let stack = merged(&[
        r#"{"biomes": {"a:one": {}}}"#,
        r#"{"biomes" {"a:broken": {}}}"#,
        r#"{"biomes": {"a:two": {},}}"#,
    ]);
    let keys: Vec<&str> = legacy(&stack)
        .biomes
        .keys()
        .map(bedrock_addon::id::Id::as_str)
        .collect();
    assert_eq!(keys, ["a:one", "a:two"]);
    let malformed = found(&stack, |c| matches!(c.id(), "core/syntax"));
    assert_eq!(malformed.len(), 1);
    assert_eq!(malformed[0].severity, Severity::Info);
    assert_eq!(malformed[0].location.pack.as_ref().unwrap().name(), "pack1");
    assert_eq!(legacy(&stack).layers().len(), 2);
}

/// A root that is no object is skipped too.
#[test]
fn a_file_whose_root_is_no_object_is_skipped() {
    let array = merged(&[r#"[{"biomes": {}}]"#, r#"{"biomes": {"a:two": {}}}"#]);
    assert_eq!(legacy(&array).biomes.len(), 1);
    assert_eq!(
        found(&array, |c| matches!(c.id(), "core/invalid_type")).len(),
        1
    );
}

/// The 1.19 shape, where every entry lists its fogs itself (these
/// are entries of the vanilla 1.19.30 file's shape).
#[test]
fn entries_of_the_1_19_shape_list_their_fogs_themselves() {
    let stack = merged(
        &[r##"/* a block comment, as vanilla's file starts with one */
        {"biomes": {
            "default": {"water_surface_color": "#44AFF5", "water_surface_transparency": 0.65,
                "fog_identifier": "minecraft:fog_default", "fog_ids_to_merge": ["minecraft:fog_default"]},
            "plains": {"water_surface_color": "#44AFF5", "fog_identifier": "minecraft:fog_plains",
                "fog_ids_to_merge": ["minecraft:fog_plains"], "remove_all_prior_fog": false,
                "inherit_from_prior_fog": false}}}"##],
    );
    assert_eq!(ids(plains(&stack)), ["minecraft:fog_plains"]);
    let default = legacy(&stack).default.as_ref().unwrap();
    assert_eq!(ids(default), ["minecraft:fog_default"]);
    assert_eq!(default.water_surface_transparency, Some(0.65));
    assert_eq!(legacy(&stack).diagnostics().count(), 0);
}

/// Retail's slices merged as a world below 1.21.40 merges them: the later slices meet the
/// entries of the earlier ones, so the predicate turns their old-style members into
/// back-compat fogs.
#[test]
fn retail_slices_merge_into_back_compat_fogs() {
    let base = fixture("vanilla/biomes_client.json");
    let nether = fixture("vanilla/biomes_client_1.16_slice.json");
    let stack = merged(&[&base, &nether]);
    let warped = legacy(&stack)
        .biomes
        .get(&BiomeId::parse("minecraft:warped_forest"))
        .expect("the 1.16 slice's entry");
    assert_eq!(warped.water_surface_color, Some(rgba(0x90, 0x59, 0x57)));
    assert!(
        legacy(&stack)
            .diagnostics()
            .all(|d| d.severity < Severity::Warning),
        "{:#?}",
        legacy(&stack).diagnostics().collect::<Vec<_>>()
    );
}

/// Two entry members vanilla never reads, among the ten it does, are each an info. (Root members:
/// `a_root_format_version_and_another_root_member_are_each_an_info`.)
#[test]
fn the_entry_members_vanilla_never_reads_are_each_an_info() {
    let stack = merged(&[
        r##"{"biomes": {"minecraft:plains": {"sky_color": "#000000", "foliage_color": "#000000",
            "water_surface_color": "#000001", "water_surface_transparency": 1, "fog_identifier": "a:f",
            "inherit_from_prior_fog": false, "remove_all_prior_fog": false, "fog_ids_to_merge": [],
            "make_back_compat_fog": false, "fog_color": "#000000", "water_fog_color": "#000000",
            "water_fog_distance": 1}}}"##,
    ]);
    let unknown = found(&stack, |c| matches!(c.id(), "core/unrecognized_field"));
    let paths: Vec<String> = unknown
        .iter()
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(
        paths,
        [
            "biomes/minecraft:plains/sky_color",
            "biomes/minecraft:plains/foliage_color"
        ]
    );
    assert!(unknown.iter().all(|d| d.severity == Severity::Info));
    assert_eq!(legacy(&stack).diagnostics().count(), 2);
    assert_eq!(plains(&stack).water_surface_color, Some(rgba(0, 0, 1)));
}

/// A merged file without `biomes` applies nothing.
#[test]
fn a_file_without_biomes_applies_nothing() {
    let stack = merged(&["{}"]);
    assert!(legacy(&stack).biomes.is_empty());
    let none = found(&stack, |c| matches!(c.id(), "core/no_effect"));
    assert_eq!(none.len(), 1);
    assert_eq!(none[0].severity, Severity::Info);
}

/// A stack without the file is silent.
#[test]
fn a_stack_without_the_file_is_silent() {
    let empty = merged(&[]);
    assert!(legacy(&empty).biomes.is_empty());
    assert_eq!(legacy(&empty).diagnostics().count(), 0);
    assert!(legacy(&empty).layers().is_empty());
}

/// The file has no version; a `format_version` written at its root is read
/// by nothing (ours: an info). Any other root member is an unknown one, an info too.
#[test]
fn a_root_format_version_and_another_root_member_are_each_an_info() {
    let stack = merged(&[r#"{"format_version": "1.21.40", "note": 1, "biomes": {"a:one": {}}}"#]);
    let unknown = found(&stack, |c| matches!(c.id(), "core/unrecognized_field"));
    let seen: Vec<(String, Severity)> = unknown
        .iter()
        .map(|d| (d.location.json_path.to_string(), d.severity))
        .collect();
    assert_eq!(
        seen,
        [
            ("format_version".to_owned(), Severity::Info),
            ("note".to_owned(), Severity::Info)
        ]
    );
    assert_eq!(legacy(&stack).biomes.len(), 1);
    assert_eq!(legacy(&stack).diagnostics().count(), 2);
}
