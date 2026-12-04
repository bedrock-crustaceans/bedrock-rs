//! Animations in a pack stack: which files are read, how a definition is keyed, and which of
//! two definitions of one identifier wins.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::id::AnimationRef;

use crate::animation::common::stacks;

/// An animation file at 1.8.0 with one animation `animation.x` of `body`.
fn anim(body: &str) -> String {
    format!(r#"{{"format_version": "1.8.0", "animations": {{"animation.x": {body}}}}}"#)
}

#[test]
fn an_animation_is_registered_under_its_lower_cased_identifier() {
    let text = r#"{"format_version": "1.8.0", "animations": {"Animation.Wiki.Walk": {
        "Loop": true, "Timeline": {"0.0": "/say hi"},
        "bones": {"head": {"rotation": {"0.0": {"lerp_mode": "CatmullRom", "post": [0, 0, 0]}}}},
        "particle_effects": {"0.0": {"effect": "Smoke", "locator": "Head"}}}}}"#;
    let set = stacks(&[&[("animations/a.json", text)]], &[]);
    let registry = set.behavior.animations();
    assert!(
        registry
            .get(&AnimationRef::parse("animation.wiki.walk"))
            .is_some(),
        "{registry:?}"
    );
}

#[test]
fn a_file_whose_extension_is_not_lower_case_json_is_not_read() {
    let set = stacks(&[], &[&[("animations/a.JSON", &anim("{}"))]]);
    assert!(set.resource.animations().is_empty());
    assert!(set.resource.animations().diagnostics().next().is_none());
}

#[test]
fn two_files_of_one_pack_defining_one_animation_are_a_duplicate_identifier_info() {
    let first = r#"{"format_version": "1.8.0", "animations": {"animation.Foo.Bar": {"bones": {"Head": {"scale": 1}}}}}"#;
    let second = r#"{"format_version": "1.8.0", "animations": {"animation.foo.bar": {}}}"#;
    let set = stacks(
        &[],
        &[&[("animations/a.json", first), ("animations/b.json", second)]],
    );
    let registry = set.resource.animations();
    assert!(
        registry
            .get(&AnimationRef::parse("animation.foo.bar"))
            .is_some()
    );
    assert!(
        registry
            .diagnostics()
            .any(|d| d.code.id() == "core/duplicate_identifier" && d.severity == Severity::Info),
        "{registry:?}"
    );
}

/// Two packs whose `animations/a.json` define `animation.x`, each with one bone named for the
/// pack: `high` on top.
fn two_packs_of_animation_x() -> bedrock_addon::pack::StackSet {
    let high = r#"{"format_version": "1.8.0", "animations": {"animation.x": {"bones": {"high": {"scale": 1}}}}}"#;
    let low = r#"{"format_version": "1.8.0", "animations": {"animation.x": {"bones": {"low": {"scale": 1}}}}}"#;
    stacks(
        &[],
        &[
            &[("animations/a.json", high)],
            &[("animations/a.json", low)],
        ],
    )
}

#[test]
fn the_top_pack_s_animation_replaces_the_lower_one_whole() {
    let set = two_packs_of_animation_x();
    let x = set
        .resource
        .animations()
        .get(&AnimationRef::parse("animation.x"))
        .unwrap();
    assert!(x.bone("high").is_some() && x.bone("low").is_none());
}

#[test]
fn the_replaced_animation_is_a_shadowed_definition_info() {
    let set = two_packs_of_animation_x();
    assert!(
        set.resource
            .animations()
            .diagnostics()
            .any(|d| d.code.id() == "core/shadowed_definition" && d.severity == Severity::Info)
    );
}

#[test]
fn the_pack_s_own_animation_wins_over_its_active_subpack_s() {
    let manifest = format!(
        r#"{{"format_version": 2, "header": {{"name": "p", "description": "", "uuid": "{}", "version": [1, 0, 0], "min_engine_version": [1, 21, 0]}},
           "modules": [{{"type": "resources", "uuid": "{}", "version": [1, 0, 0]}}],
           "subpacks": [{{"folder_name": "hi", "name": "hi", "memory_tier": 0}}]}}"#,
        uuid::Uuid::from_u128(1),
        uuid::Uuid::from_u128(1 | 0xffff_0000_0000_0000_0000),
    );
    let base = r#"{"format_version": "1.8.0", "animations": {"animation.x": {"bones": {"base": {"scale": 1}}}}}"#;
    let sub = r#"{"format_version": "1.8.0", "animations": {"animation.x": {"bones": {"sub": {"scale": 1}}}}}"#;
    let set = stacks(
        &[],
        &[&[
            ("manifest.json", manifest.as_str()),
            ("@subpack", "hi"),
            ("animations/base.json", base),
            ("subpacks/hi/animations/sub.json", sub),
        ]],
    );
    let x = set
        .resource
        .animations()
        .get(&AnimationRef::parse("animation.x"))
        .unwrap();
    assert!(x.bone("base").is_some(), "{x:?}");
}

/// The game recurses below `animations/` in every pack but those shipped inside the app, which it
/// lists flat; this crate reads the sub-folders of every pack.
#[test]
fn animations_in_nested_sub_folders_are_read_in_every_pack() {
    let text = r#"{"format_version": "1.8.0", "animations": {"animation.x": {}}}"#;
    let set = stacks(&[], &[&[("animations/deep/er/a.json", text)]]);
    assert!(
        set.resource
            .animations()
            .get(&AnimationRef::parse("animation.x"))
            .is_some()
    );
}
