//! A particle effect's references inside the particle family: the events its components fire
//! are events of the effect itself, and the effect an event starts is a particle effect of the
//! stack. The rules over the other families (material, texture, sound, blocks) are their own
//! modules; their absence without the family is tested here.

#![allow(
    dead_code,
    reason = "the helpers of every particle rule: with a family off, its rule's are unused"
)]

use bedrock_addon::diagnostic::{Diagnostic, DiagnosticDetail, Diagnostics, Kind, Phase, Severity};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

// The material and atlas files of these worlds are a pack the game ships: each rule is
// tested at its own severity. `tests/it/link/partial_view.rs` has the other views.
use crate::link::common::{game_link_with as link_with, hosted, in_file};

pub(super) const FILE: &str = "particles/a.json";
pub(super) const BRP: &str = "particle_effect/description/basic_render_parameters";
pub(super) const COMPONENTS: &str = "particle_effect/components";

/// The two files that give the resource pack the material `mine` with the variant `glow`.
pub(super) const MATERIALS: [(&str, &str); 2] = [
    (
        "materials/common.json",
        r#"[{"path": "materials/my.material"}]"#,
    ),
    (
        "materials/my.material",
        r#"{"materials": {"version": "1.0.0", "mine": {"variants": [{"glow": {}}]}}}"#,
    ),
];

/// The image at `textures/particle/mine`: a load reads no image, so any bytes do.
pub(super) const TEXTURE: (&str, &str) = ("textures/particle/mine.png", "no image is read");

/// An effect `demo:a` of `version` drawn with `material` and `texture`, with the JSON
/// `members` (`"components": {..}`, `"events": {..}`) after its description.
pub(super) fn effect_at(version: &str, material: &str, texture: &str, members: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "particle_effect": {{"description": {{"identifier": "demo:a", "basic_render_parameters": {{"material": "{material}", "texture": "{texture}"}}}}, {members}}}}}"#
    )
}

/// An effect of the newest format drawn with the pack's own material and texture, so that
/// the material and texture rules say nothing of it.
pub(super) fn effect(members: &str) -> String {
    effect_at("1.26.10", "mine", "textures/particle/mine", members)
}

/// The components every effect needs, and `more` beside them.
pub(super) fn components(more: &str) -> String {
    let separator = if more.is_empty() { "" } else { ", " };
    format!(
        r#""components": {{"minecraft:emitter_lifetime_once": {{}}, "minecraft:emitter_rate_instant": {{"num_particles": 1}}{separator}{more}}}"#
    )
}

/// The resource files of a world whose one effect is `text`, with the pack's material and
/// texture.
pub(super) fn resources(text: &str) -> Vec<(&'static str, String)> {
    let mut files = vec![(FILE, text.to_owned())];
    files.extend(MATERIALS.map(|(path, text)| (path, text.to_owned())));
    files.push((TEXTURE.0, TEXTURE.1.to_owned()));
    files
}

/// The link findings at the effect's file, in a world with `behavior` files, loaded with
/// `load` and linked with `options`.
pub(super) fn linked_with(
    text: &str,
    behavior: &[(&'static str, &str)],
    load: LoadOptions,
    options: LinkOptions,
) -> Vec<Diagnostic> {
    let files = resources(text);
    let files: Vec<(&'static str, &str)> = files
        .iter()
        .map(|(path, text)| (*path, text.as_str()))
        .collect();
    let found = link_with(behavior, &files, load, options);
    at_effect(&found)
}

/// [`linked_with`] without a behaviour file, a host or an option.
pub(super) fn linked(text: &str) -> Vec<Diagnostic> {
    linked_with(text, &[], LoadOptions::default(), LinkOptions::default())
}

/// The findings at the effect's file.
pub(super) fn at_effect(found: &Diagnostics) -> Vec<Diagnostic> {
    in_file(found, FILE).into_iter().cloned().collect()
}

/// What a finding says of a reference: code, severity, JSON path, kind and name as written.
pub(super) type Said = (&'static str, Severity, String, &'static str, String);

pub(super) fn said(finding: &Diagnostic) -> Said {
    let (kind, id) = match finding.detail.as_deref() {
        Some(DiagnosticDetail::Reference { kind, id, .. }) => (*kind, id.clone()),
        other => panic!("no reference: {other:?}"),
    };
    (
        finding.code.id(),
        finding.severity,
        finding.location.json_path.to_string(),
        kind,
        id,
    )
}

pub(super) fn all_said(found: &[Diagnostic]) -> Vec<Said> {
    found.iter().map(said).collect()
}

/// A finding of the rules here: a warning of the link phase at the effect's file in `rp 2`.
/// The same as an error: the game's link pass logs the reference at the content log's error
/// level.
pub(super) fn error(code: &'static str, path: &str, kind: &'static str, id: &str) -> Said {
    (code, Severity::Error, path.to_owned(), kind, id.to_owned())
}

/// A finding of ours: the game resolves the name without a line.
pub(super) fn info(code: &'static str, path: &str, kind: &'static str, id: &str) -> Said {
    (code, Severity::Info, path.to_owned(), kind, id.to_owned())
}

/// Every finding is of the link phase, in the resource pack, at the effect's file.
#[track_caller]
pub(super) fn placed(found: &[Diagnostic]) {
    for finding in found {
        assert_eq!(finding.phase, Phase::Link, "{finding}");
        let pack = finding
            .location
            .pack
            .as_ref()
            .map(bedrock_addon::pack::PackRef::name);
        assert_eq!(pack, Some("rp 2"), "{finding}");
        let path = finding
            .location
            .path
            .as_ref()
            .map(bedrock_addon::storage::PackPath::as_str);
        assert_eq!(path, Some(FILE), "{finding}");
    }
}

// ---- the events a component fires ---- ---------------------------------------------------

/// An effect with `more` components and the events `burst` and `Pop`.
fn firing(more: &str) -> String {
    effect(&format!(
        r#"{}, "events": {{"burst": {{"log": "b"}}, "Pop": {{"log": "p"}}}}"#,
        components(more)
    ))
}

/// An event the effect lacks is an information: the game fires nothing for an event the effect lacks and says
/// nothing (vanilla's own `obsidian_tear` fires `hit_ground` and defines no event).
fn event(path: &str, name: &str) -> Said {
    (
        "core/unresolved_reference",
        Severity::Info,
        path.to_owned(),
        "particle event",
        name.to_owned(),
    )
}

#[test]
fn an_event_of_the_effect_is_no_finding() {
    let text = firing(
        r#""minecraft:emitter_lifetime_events": {"creation_event": "burst", "expiration_event": ["burst", "Pop"], "timeline": {"0.5": "Pop"}, "travel_distance_events": {"2.0": ["burst"]}, "looping_travel_distance_events": [{"distance": 1.0, "effects": "burst"}]}, "minecraft:particle_lifetime_events": {"creation_event": "Pop", "expiration_event": "burst", "timeline": {"1.0": ["burst"]}}, "minecraft:particle_motion_collision": {"collision_radius": 0.1, "events": [{"event": "burst"}, {"event": "Pop", "min_speed": 3.0}]}"#,
    );
    assert_eq!(all_said(&linked(&text)), []);
}

#[test]
fn an_event_name_the_effect_lacks_is_an_unresolved_reference_at_each_member_that_fires_it() {
    let text = firing(
        r#""minecraft:emitter_lifetime_events": {"creation_event": "a", "expiration_event": ["burst", "b"], "timeline": {"0.5": "c", "1.5": ["burst", "d"]}, "travel_distance_events": {"2.0": ["e"]}, "looping_travel_distance_events": [{"distance": 1.0, "effects": "burst"}, {"distance": 2.0, "effects": ["f"]}]}, "minecraft:particle_lifetime_events": {"creation_event": ["g"], "expiration_event": "h", "timeline": {"1.0": "i"}}, "minecraft:particle_motion_collision": {"collision_radius": 0.1, "events": [{"event": "burst"}, {"event": "j"}]}"#,
    );
    let found = linked(&text);
    placed(&found);
    let emitter = format!("{COMPONENTS}/minecraft:emitter_lifetime_events");
    let particle = format!("{COMPONENTS}/minecraft:particle_lifetime_events");
    let collision = format!("{COMPONENTS}/minecraft:particle_motion_collision");
    assert_eq!(
        all_said(&found),
        [
            event(&format!("{emitter}/creation_event"), "a"),
            event(&format!("{emitter}/expiration_event/1"), "b"),
            event(&format!("{emitter}/timeline/0.5"), "c"),
            event(&format!("{emitter}/timeline/1.5/1"), "d"),
            event(&format!("{emitter}/travel_distance_events/2.0/0"), "e"),
            event(
                &format!("{emitter}/looping_travel_distance_events/1/effects/0"),
                "f"
            ),
            event(&format!("{particle}/creation_event/0"), "g"),
            event(&format!("{particle}/expiration_event"), "h"),
            event(&format!("{particle}/timeline/1.0"), "i"),
            event(&format!("{collision}/events/1/event"), "j"),
        ]
    );
}

#[test]
fn an_event_name_is_compared_byte_for_byte() {
    let text = firing(
        r#""minecraft:emitter_lifetime_events": {"creation_event": ["Burst", "pop", "Pop", "burst "]}"#,
    );
    let at = format!("{COMPONENTS}/minecraft:emitter_lifetime_events/creation_event");
    assert_eq!(
        all_said(&linked(&text)),
        [
            event(&format!("{at}/0"), "Burst"),
            event(&format!("{at}/1"), "pop"),
            event(&format!("{at}/3"), "burst "),
        ]
    );
}

#[test]
fn a_single_collision_event_is_told_at_the_object_and_an_effect_without_events_has_none() {
    // No `events` member at all: every name misses.
    let text = effect(&components(
        r#""minecraft:particle_motion_collision": {"collision_radius": 0.1, "events": {"event": "hit"}}"#,
    ));
    let at = format!("{COMPONENTS}/minecraft:particle_motion_collision/events/event");
    assert_eq!(all_said(&linked(&text)), [event(&at, "hit")]);
}

/// The event names of a legacy file are at the same members.
#[test]
fn a_legacy_effect_is_held_to_its_own_events_too() {
    let text = effect_at(
        "1.10.0",
        "mine",
        "textures/particle/mine",
        &format!(
            r#"{}, "events": {{"burst": {{"log": "b"}}}}"#,
            components(
                r#""minecraft:emitter_lifetime_events": {"creation_event": "burst", "expiration_event": "none"}"#
            )
        ),
    );
    let at = format!("{COMPONENTS}/minecraft:emitter_lifetime_events/expiration_event");
    assert_eq!(all_said(&linked(&text)), [event(&at, "none")]);
}

// ---- the effect an event starts ---- -----------------------------------------------------

/// An effect whose events are `events` (the members of the `events` object).
pub(super) fn with_events(events: &str) -> String {
    effect(&format!(r#"{}, "events": {{{events}}}"#, components("")))
}

pub(super) fn starts(effect: &str) -> String {
    format!(r#""particle_effect": {{"effect": "{effect}", "type": "emitter"}}"#)
}

#[test]
fn an_effect_of_the_stack_is_no_finding() {
    // The effect itself is one.
    let text = with_events(&format!(r#""again": {{{}}}"#, starts("demo:a")));
    assert_eq!(all_said(&linked(&text)), []);
}

#[test]
fn an_effect_nothing_defines_is_an_unresolved_reference_at_every_node_that_starts_it() {
    let text = with_events(&format!(
        r#""burst": {{{none}, "sequence": [{{{own}}}, {{{b}, "randomize": [{{"weight": 1, {c}}}]}}], "randomize": [{{"weight": 1, {own}}}, {{"weight": 2, {d}}}]}}, "later": {{{e}}}"#,
        none = starts("demo:none"),
        own = starts("demo:a"),
        b = starts("demo:b"),
        c = starts("demo:c"),
        d = starts("demo:d"),
        e = starts("demo:e"),
    ));
    let found = linked(&text);
    placed(&found);
    let at = |node: &str, name: &str| {
        let path = format!("particle_effect/events/{node}/particle_effect/effect");
        info("core/unresolved_reference", &path, "particle", name)
    };
    assert_eq!(
        all_said(&found),
        [
            at("burst", "demo:none"),
            at("burst/sequence/1", "demo:b"),
            at("burst/sequence/1/randomize/0", "demo:c"),
            at("burst/randomize/1", "demo:d"),
            at("later", "demo:e"),
        ]
    );
}

#[test]
fn an_effect_identifier_is_compared_as_written_and_a_case_miss_carries_the_hint() {
    use bedrock_addon::diagnostic::ReferenceHint;
    let text = with_events(&format!(
        r#""x": {{{}}}, "y": {{{}}}"#,
        starts("demo:A"),
        starts("a")
    ));
    let found = linked(&text);
    let hints: Vec<(String, Option<ReferenceHint>)> = found
        .iter()
        .map(|finding| match finding.detail.as_deref() {
            Some(DiagnosticDetail::Reference { id, hint, .. }) => (id.clone(), hint.clone()),
            other => panic!("no reference: {other:?}"),
        })
        .collect();
    assert_eq!(
        hints,
        [
            (
                "demo:A".to_owned(),
                Some(ReferenceHint::CaseMismatch("demo:a".to_owned()))
            ),
            // No namespace is put in front of a particle identifier.
            ("a".to_owned(), None),
        ]
    );
}

#[test]
fn an_effect_of_the_game_resolves_with_a_host_that_has_it_and_not_without_one() {
    let text = with_events(&format!(
        r#""x": {{{}}}"#,
        starts("minecraft:basic_smoke_particle")
    ));
    let path = "particle_effect/events/x/particle_effect/effect";
    let missing = [info(
        "core/unresolved_reference",
        path,
        "particle",
        "minecraft:basic_smoke_particle",
    )];
    // The crate has no list of the game's particle effects.
    assert_eq!(all_said(&linked(&text)), missing);
    let options = LinkOptions::default();
    let host = hosted(&[("particle", "minecraft:basic_smoke_particle")]);
    assert_eq!(all_said(&linked_with(&text, &[], host, options)), []);
    let other = hosted(&[("particle", "minecraft:basic_flame_particle")]);
    assert_eq!(all_said(&linked_with(&text, &[], other, options)), missing);
}

// ---- behind an element the reader of an effect below 1.20.80 leaves out -------------------

/// An effect below 1.20.80 drawn with the pack's own material and texture.
pub(super) fn legacy_effect(members: &str) -> String {
    effect_at("1.10.0", "mine", "textures/particle/mine", members)
}

/// The reader of an effect below 1.20.80 leaves out a list element it cannot use (an event
/// name that is no string, an entry that is no object, a looping entry with a negative
/// distance, a collision event without a name, a random option without a weight or with a
/// negative one). A name behind such an element is at the index the file has it at, at
/// every level.
#[test]
fn a_name_behind_an_element_the_older_reader_leaves_out_is_at_the_index_of_the_file() {
    let text = legacy_effect(&format!(
        r#"{}, "events": {{"burst": {{"log": "b", "sequence": [7, {{{b}, "randomize": [{{"weight": -1}}, {{"weight": 1, {c}}}]}}], "randomize": [{{}}, 7, {{"weight": 2, {d}, "sequence": [7, {{{e}}}]}}]}}}}"#,
        components(
            r#""minecraft:emitter_lifetime_events": {"creation_event": [7, "a"], "looping_travel_distance_events": [7, {"distance": -1.0, "effects": "burst"}, {"distance": 2.0, "effects": [7, "f"]}]}, "minecraft:particle_motion_collision": {"collision_radius": 0.1, "events": [7, {"min_speed": 3.0}, {"event": "j"}]}"#
        ),
        b = starts("demo:b"),
        c = starts("demo:c"),
        d = starts("demo:d"),
        e = starts("demo:e"),
    ));
    let found = all_said(&linked(&text));
    let of = |kind: &str| -> Vec<Said> {
        found
            .iter()
            .filter(|said| said.3 == kind)
            .cloned()
            .collect()
    };
    let emitter = format!("{COMPONENTS}/minecraft:emitter_lifetime_events");
    let collision = format!("{COMPONENTS}/minecraft:particle_motion_collision");
    assert_eq!(
        of("particle event"),
        [
            event(&format!("{emitter}/creation_event/1"), "a"),
            event(
                &format!("{emitter}/looping_travel_distance_events/2/effects/1"),
                "f"
            ),
            event(&format!("{collision}/events/2/event"), "j"),
        ],
        "{found:#?}"
    );
    let at = |node: &str, name: &str| {
        let path = format!("particle_effect/events/{node}/particle_effect/effect");
        info("core/unresolved_reference", &path, "particle", name)
    };
    assert_eq!(
        of("particle"),
        [
            at("burst/sequence/1", "demo:b"),
            at("burst/sequence/1/randomize/1", "demo:c"),
            at("burst/randomize/2", "demo:d"),
            at("burst/randomize/2/sequence/1", "demo:e"),
        ],
        "{found:#?}"
    );
}

/// Without the `render` feature the stack has no materials and the rule does not exist.
#[cfg(not(feature = "material"))]
#[test]
fn without_the_material_family_no_material_is_looked_up() {
    let text = effect_at(
        "1.26.10",
        "no_such_material",
        "textures/particle/mine",
        &components(""),
    );
    let found = linked(&text);
    assert!(
        found
            .iter()
            .all(|finding| !finding.location.json_path.to_string().ends_with("material")),
        "{found:?}"
    );
}

/// Without the texture families the stack has no texture list and the rule does not exist.
#[cfg(not(all(
    feature = "texture_atlas",
    feature = "texture_file",
    feature = "texture_set"
)))]
#[test]
fn without_the_texture_families_no_texture_is_looked_up() {
    let text = effect_at("1.26.10", "mine", "textures/particle/none", &components(""));
    let found = linked(&text);
    assert!(
        found.iter().all(|finding| {
            !matches!(
                finding.code.id(),
                "core/texture_not_found"
                    | "core/texture_not_found_worded"
                    | "deferred_settings/caustics_not_found"
                    | "flipbooks/no_metadata"
                    | "texture_set/set_no_image"
            )
        }),
        "{found:?}"
    );
}

/// Without the `sound_bindings` feature the rule does not exist.
#[cfg(not(feature = "sound_bindings"))]
#[test]
fn without_the_sound_bindings_family_no_sound_is_looked_up() {
    let text = with_events(r#""x": {"sound_effect": {"event_name": "no_such_sound"}}"#);
    assert_eq!(all_said(&linked(&text)), []);
}

/// Without the `block_server` feature the rule does not exist.
#[cfg(not(feature = "block_server"))]
#[test]
fn without_the_block_family_no_block_is_looked_up() {
    let text = effect(&components(
        r#""minecraft:particle_expire_if_in_blocks": ["demo:no_such_block"]"#,
    ));
    assert_eq!(all_said(&linked(&text)), []);
}

// ---- the lints and the effect in effect ---------------------------------------------------

/// An effect an event starts that nothing defines is an information, so a lint, left out
/// with the lints as the information of an event the effect lacks is.
#[test]
fn an_unknown_event_and_an_unknown_effect_are_informations_left_out_without_the_lints() {
    let text = effect_at(
        "1.26.10",
        "mine",
        "textures/particle/mine",
        &format!(
            r#"{}, "events": {{"x": {{{}}}}}"#,
            components(r#""minecraft:particle_lifetime_events": {"creation_event": "none"}"#),
            starts("demo:none")
        ),
    );
    let quiet = LinkOptions {
        lints: false,
        ..Default::default()
    };
    let found = linked_with(&text, &[], LoadOptions::default(), quiet);
    assert_eq!(all_said(&found), []);
    // With the lints both are told.
    let found = linked(&text);
    let said = all_said(&found);
    assert!(said.contains(&info(
        "core/unresolved_reference",
        "particle_effect/events/x/particle_effect/effect",
        "particle",
        "demo:none"
    )));
    assert!(said.contains(&event(
        &format!("{COMPONENTS}/minecraft:particle_lifetime_events/creation_event"),
        "none"
    )));
}

/// The rules read the effect that is in effect for its identifier, not one a higher pack
/// replaced.
#[test]
fn only_the_effect_in_effect_is_checked() {
    use crate::link::common::{resource_pack, stacks_of};
    let bad = with_events(&format!(r#""x": {{{}}}"#, starts("demo:none")));
    let good = with_events(&format!(r#""x": {{{}}}"#, starts("demo:a")));
    let mut top: Vec<(&'static str, &str)> = vec![("particles/top.json", good.as_str())];
    top.extend(MATERIALS);
    top.push(TEXTURE);
    let set = stacks_of(
        Vec::new(),
        vec![
            resource_pack(2, &top),
            resource_pack(3, &[("particles/bottom.json", bad.as_str())]),
        ],
        LoadOptions::default(),
    );
    let found = set.link();
    assert!(
        found
            .iter()
            .all(|finding| finding.kind() != Kind::UnresolvedReference),
        "{found:?}"
    );
}
