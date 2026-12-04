//! What the visual link tests share beyond `link::common`: the documents of the worlds, built
//! from literals; the worlds of a client entity, an attachable and an atomic client entity;
//! and the shapes the tests compare their findings in.

#![allow(dead_code, reason = "each feature set uses part of the helpers")]

use bedrock_addon::diagnostic::{
    Diagnostic, DiagnosticDetail, Diagnostics, Kind, Phase, ReferenceHint, Severity,
};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{LinkOptions, Pack, PackOrigin, StackSet};

#[allow(unused_imports, reason = "each feature set uses part of the helpers")]
pub use bedrock_addon_test_support::{clean, lines};

use super::super::common::{
    bp, game_link_with, leak, link_with, rp, spec::Spec, stacks_from, stacks_of,
};

pub const INFO: Severity = Severity::Info;
pub const WARNING: Severity = Severity::Warning;
pub const ERROR: Severity = Severity::Error;

/// The code of a miss the game logs no line for.
pub const NOTE: &str = "core/unresolved_reference";
/// The code of a miss told with the game's own sentence.
pub const WORDED: &str = "core/unresolved_reference_worded";

/// The client entity file of the worlds of [`ghost`].
pub const GHOST: &str = "entity/ghost.entity.json";
/// The attachable file of the worlds of [`wand`].
pub const WAND: &str = "attachables/wand.json";
/// The atomic client entity file of the worlds of [`wisp`].
pub const WISP: &str = "atomic_client_entities/wisp.json";

// ---- documents ----

/// A behaviour-pack entity `id`.
pub fn entity(id: &str) -> String {
    format!(
        r#"{{"format_version": "1.21.0", "minecraft:entity": {{"description": {{"identifier": "{id}", "is_spawnable": true, "is_summonable": true, "is_experimental": false}}, "components": {{}}}}}}"#
    )
}

/// A behaviour-pack item `id`.
pub fn item(id: &str) -> String {
    format!(
        r#"{{"format_version": "1.21.0", "minecraft:item": {{"description": {{"identifier": "{id}"}}, "components": {{}}}}}}"#
    )
}

/// A client entity `id` at 1.10.0 with `members` after the identifier.
pub fn entity_client(id: &str, members: &str) -> String {
    let comma = if members.is_empty() { "" } else { ", " };
    format!(
        r#"{{"format_version": "1.10.0", "minecraft:client_entity": {{"description": {{"identifier": "{id}"{comma}{members}}}}}}}"#
    )
}

/// An attachable `id` at 1.10.0 with `members` after the identifier.
pub fn attachable(id: &str, members: &str) -> String {
    let comma = if members.is_empty() { "" } else { ", " };
    format!(
        r#"{{"format_version": "1.10.0", "minecraft:attachable": {{"description": {{"identifier": "{id}"{comma}{members}}}}}}}"#
    )
}

/// An atomic client entity `id` with `members` after the identifier.
pub fn atomic(id: &str, members: &str) -> String {
    let comma = if members.is_empty() { "" } else { ", " };
    format!(
        r#"{{"format_version": "beta", "minecraft:atomic_client_entity": {{"description": {{"identifier": "{id}"{comma}{members}}}}}}}"#
    )
}

/// A geometry file with the one geometry `id`.
pub fn geometry(id: &str) -> String {
    format!(
        r#"{{"format_version": "1.12.0", "minecraft:geometry": [{{"description": {{"identifier": "{id}", "texture_width": 16, "texture_height": 16}}, "bones": [{{"name": "root"}}]}}]}}"#
    )
}

/// An animation file with the one animation `id` and the members `members`.
pub fn animation(id: &str, members: &str) -> String {
    let comma = if members.is_empty() { "" } else { ", " };
    format!(
        r#"{{"format_version": "1.8.0", "animations": {{"{id}": {{"loop": true{comma}{members}}}}}}}"#
    )
}

/// An animation controller file with the one controller `id`, whose state `default` has
/// `members`.
pub fn animation_controller(id: &str, members: &str) -> String {
    format!(
        r#"{{"format_version": "1.10.0", "animation_controllers": {{"{id}": {{"states": {{"default": {{{members}}}}}}}}}}}"#
    )
}

/// A render controller file with the one controller `id` drawing the `default` slots, and
/// `extra` members after them.
pub fn render_controller(id: &str, extra: &str) -> String {
    let comma = if extra.is_empty() { "" } else { ", " };
    format!(
        r#"{{"format_version": "1.8.0", "render_controllers": {{"{id}": {{"geometry": "Geometry.default", "materials": [{{"*": "Material.default"}}], "textures": ["Texture.default"]{comma}{extra}}}}}}}"#
    )
}

/// A render controller file with the one controller `id` whose members are `members`.
pub fn render_controller_of(id: &str, members: &str) -> String {
    format!(r#"{{"format_version": "1.8.0", "render_controllers": {{"{id}": {{{members}}}}}}}"#)
}

/// A particle effect `id` that loads without a finding of its own.
pub fn particle(id: &str) -> String {
    format!(
        r#"{{"format_version": "1.10.0", "particle_effect": {{"description": {{"identifier": "{id}", "basic_render_parameters": {{"material": "particles_alpha", "texture": "textures/particle/particles"}}}}, "components": {{"minecraft:emitter_rate_instant": {{"num_particles": 1}}, "minecraft:emitter_lifetime_once": {{"active_time": 1}}}}}}}}"#
    )
}

/// `sounds/sound_definitions.json` with the one sound event `name`, which plays
/// [`SOUND_FILE`].
pub fn sound_definitions(name: &str) -> String {
    format!(
        r#"{{"format_version": "1.14.0", "sound_definitions": {{"{name}": {{"category": "neutral", "sounds": ["sounds/demo/sound"]}}}}}}"#
    )
}

/// The audio file the event of [`sound_definitions`] plays.
pub const SOUND_FILE: (&str, &str) = ("sounds/demo/sound.ogg", "");

/// The list file that makes the materials of `materials/entity.material` exist.
pub const FANCY: (&str, &str) = (
    "materials/fancy.json",
    r#"[{"path": "materials/entity.material"}]"#,
);

/// `materials/entity.material` with the materials `members`.
pub fn materials(members: &str) -> String {
    format!(r#"{{"materials": {{"version": "1.0.0", {members}}}}}"#)
}

/// A material an actor can be drawn with.
pub const ENTITY_MATERIAL: &str = r#""entity_alphatest": {"vertexShader": "shaders/entity.vertex", "fragmentShader": "shaders/entity.fragment"}"#;

/// The material family's fixture file `name` as text.
pub fn material_fixture(name: &str) -> String {
    let path = bedrock_addon_test_support::fixture::of("families/material").join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

// ---- worlds ----

/// One pack of an in-memory stack: its files, each `(path, text)`.
pub struct TestPack<'a> {
    pub files: &'a [(&'a str, &'a str)],
}

/// A pack of `files`.
pub fn pack<'a>(files: &'a [(&'a str, &'a str)]) -> TestPack<'a> {
    TestPack { files }
}

/// The path `path` for the life of the test process.
fn leaked(path: &str) -> &'static str {
    Box::leak(path.to_owned().into_boxed_str())
}

/// The spec `spec` with `files`.
fn with_files(mut spec: Spec, files: &[(&str, &str)]) -> Pack {
    for (path, text) in files {
        spec = spec.file(leaked(path), leak(text));
    }
    spec.open()
}

/// `packs` opened as the packs `first + 1`, `first + 2`, ... of `spec`.
fn opened(packs: &[TestPack<'_>], first: u128, spec: fn(u128) -> Spec) -> Vec<Pack> {
    packs
        .iter()
        .enumerate()
        .map(|(index, pack)| with_files(spec(first + index as u128 + 1), pack.files))
        .collect()
}

/// A stack set whose resource stack is `packs`, highest priority first.
pub fn stack(packs: &[TestPack<'_>]) -> StackSet {
    stacks(&[], packs, LoadOptions::default())
}

/// A stack set whose behaviour stack is `behavior` and whose resource stack is `resource`,
/// each highest priority first, loaded with `options`.
pub fn stacks(
    behavior: &[TestPack<'_>],
    resource: &[TestPack<'_>],
    options: LoadOptions,
) -> StackSet {
    stacks_of(opened(behavior, 100, bp), opened(resource, 0, rp), options)
}

/// A world whose behaviour pack (`bp 1`) has `behavior` and whose one resource pack (`rp 2`),
/// holding `resource`, is one the game ships: the pass has the whole view of every kind.
pub fn shipped_world(behavior: &[(&str, &str)], resource: &[(&str, &str)]) -> StackSet {
    stacks_from(
        vec![(with_files(bp(1), behavior), PackOrigin::World)],
        vec![(with_files(rp(2), resource), PackOrigin::Package)],
        LoadOptions::default(),
    )
}

/// The link findings in the file `file` of `set`.
pub fn linked_in(set: &StackSet, file: &str) -> Diagnostics {
    set.link()
        .into_iter()
        .filter(|finding| {
            finding
                .location
                .path
                .as_ref()
                .is_some_and(|path| path.as_str() == file)
        })
        .collect()
}

/// [`linked_in`] [`GHOST`] of a [`shipped_world`] whose behaviour pack defines `demo:ghost`
/// and whose resource pack holds `ghost` at [`GHOST`] and `others`.
pub fn linked_ghost(ghost: &str, others: &[(&str, &str)]) -> Diagnostics {
    let behavior = entity("demo:ghost");
    let mut files = vec![(GHOST, ghost)];
    files.extend_from_slice(others);
    linked_in(
        &shipped_world(&[("entities/ghost.json", &behavior)], &files),
        GHOST,
    )
}

/// The JSON path of the member `member` of a client entity's description.
pub fn client_entity_at(member: &str) -> String {
    format!("minecraft:client_entity/description/{member}")
}

/// The JSON path of the member `member` of an attachable's description.
pub fn attachable_at(member: &str) -> String {
    format!("minecraft:attachable/description/{member}")
}

/// The JSON path of the member `member` of an atomic client entity's description.
pub fn atomic_at(member: &str) -> String {
    format!("minecraft:atomic_client_entity/description/{member}")
}

/// What linking says about the client entity `demo:ghost` with `members`, in a world whose
/// behaviour pack defines the entity and whose resource pack also has `more`. The material and
/// atlas files of the world are a pack the game ships, so a finding is at its own severity.
pub fn ghost_with(
    members: &str,
    more: &[(&'static str, &str)],
    load: LoadOptions,
    lints: bool,
) -> Vec<Told> {
    let behavior = entity("demo:ghost");
    let text = entity_client("demo:ghost", members);
    let mut resource = vec![(GHOST, text.as_str())];
    resource.extend_from_slice(more);
    let found = game_link_with(
        &[("entities/ghost.json", &behavior)],
        &resource,
        load,
        LinkOptions {
            lints,
            ..Default::default()
        },
    );
    told(&found, "rp 2", GHOST)
}

/// [`ghost_with`], no host, every rule.
pub fn ghost(members: &str, more: &[(&'static str, &str)]) -> Vec<Told> {
    ghost_with(members, more, LoadOptions::default(), true)
}

/// What linking says about the attachable `example:wand` with `members`, in a world whose
/// behaviour pack defines the item `example:wand` and whose resource pack also has `more`. The
/// material and atlas files of the world are a pack the game ships.
pub fn wand_with(
    members: &str,
    more: &[(&'static str, &str)],
    load: LoadOptions,
    lints: bool,
) -> Vec<Told> {
    let known = item("example:wand");
    let text = attachable("example:wand", members);
    let mut resource = vec![(WAND, text.as_str())];
    resource.extend_from_slice(more);
    let found = game_link_with(
        &[("items/wand.json", &known)],
        &resource,
        load,
        LinkOptions {
            lints,
            ..Default::default()
        },
    );
    told(&found, "rp 2", WAND)
}

/// [`wand_with`], no host, every rule.
pub fn wand(members: &str, more: &[(&'static str, &str)]) -> Vec<Told> {
    wand_with(members, more, LoadOptions::default(), true)
}

/// What linking says about the atomic client entity `demo:wisp` with `members`, in a world
/// whose resource pack also has `more`.
pub fn wisp_with(
    members: &str,
    more: &[(&'static str, &str)],
    load: LoadOptions,
    lints: bool,
) -> Vec<Told> {
    let text = atomic("demo:wisp", members);
    let mut resource = vec![(WISP, text.as_str())];
    resource.extend_from_slice(more);
    let found = link_with(
        &[],
        &resource,
        load,
        LinkOptions {
            lints,
            ..Default::default()
        },
    );
    told(&found, "rp 2", WISP)
}

/// [`wisp_with`], no host, every rule.
pub fn wisp(members: &str, more: &[(&'static str, &str)]) -> Vec<Told> {
    wisp_with(members, more, LoadOptions::default(), true)
}

// ---- what a finding says ----

/// What a finding says: the code's name, the severity, the JSON path, and the kind and the
/// name of its reference detail (empty without one).
pub type Told = (&'static str, Severity, String, &'static str, String);

/// [`Told`] of one finding.
pub fn told_of(finding: &Diagnostic) -> Told {
    let (kind, id) = match finding.detail.as_deref() {
        Some(DiagnosticDetail::Reference { kind, id, .. }) => (*kind, id.clone()),
        _ => ("", String::new()),
    };
    (
        finding.code.id(),
        finding.severity,
        finding.location.json_path.to_string(),
        kind,
        id,
    )
}

/// The findings in the file `path`, each of the link phase and of the pack `pack`.
#[track_caller]
pub fn told(findings: &Diagnostics, pack: &str, path: &str) -> Vec<Told> {
    super::super::common::in_file(findings, path)
        .into_iter()
        .map(|finding| {
            assert_eq!(finding.phase, Phase::Link, "{finding:?}");
            let from = finding
                .location
                .pack
                .as_ref()
                .map(bedrock_addon::pack::PackRef::name);
            assert_eq!(from, Some(pack), "{finding:?}");
            told_of(finding)
        })
        .collect()
}

/// A finding as a test writes it.
pub fn says(
    code: &'static str,
    severity: Severity,
    path: &str,
    kind: &'static str,
    id: &str,
) -> Told {
    (code, severity, path.to_owned(), kind, id.to_owned())
}

/// The text of the one finding in `path` whose code is called `code`.
#[track_caller]
pub fn text_of(findings: &Diagnostics, path: &str, code: &str) -> String {
    let found: Vec<_> = super::super::common::in_file(findings, path)
        .into_iter()
        .filter(|finding| finding.code.id() == code)
        .collect();
    assert_eq!(found.len(), 1, "{found:#?}");
    found[0].code.to_string()
}

/// The references of the unresolved-reference findings of `d`, plain or worded: their kind,
/// name and hint, in order.
pub fn references_of(d: &Diagnostics) -> Vec<(&'static str, String, Option<ReferenceHint>)> {
    d.iter()
        .filter(|f| f.code.kind() == Kind::UnresolvedReference)
        .filter_map(|f| match f.detail.as_deref() {
            Some(DiagnosticDetail::Reference { kind, id, hint }) => {
                Some((*kind, id.clone(), hint.clone()))
            }
            _ => None,
        })
        .collect()
}

/// The names the unresolved-reference findings of `d` are about, in order.
pub fn unresolved_names(d: &Diagnostics) -> Vec<String> {
    references_of(d).into_iter().map(|(_, id, _)| id).collect()
}

/// The kinds of target the unresolved-reference findings of `d` name, in order.
pub fn kinds_of(d: &Diagnostics) -> Vec<&'static str> {
    references_of(d)
        .into_iter()
        .map(|(kind, _, _)| kind)
        .collect()
}

/// Requires the one unresolved reference of `d` to be a note at `path` about `id`: what the
/// game resolves lazily and never logs is kept and reported at info.
#[track_caller]
pub fn one_lazy_reference(d: &Diagnostics, path: &str, id: &str) {
    expect_at(d, NOTE, INFO, path);
    assert_eq!(
        unresolved_names(d),
        [id.to_owned()],
        "{}",
        lines(d).join("\n")
    );
    assert!(
        d.iter()
            .filter(|f| f.code.kind() == Kind::UnresolvedReference)
            .all(|f| f.severity == INFO),
        "{}",
        lines(d).join("\n")
    );
}

/// Requires the one unresolved reference of `d` to be a note at `path` about `id`, and
/// nothing at warning level or above: the atomic loader has no existence check at load, so
/// the name is kept and the finding is ours.
#[track_caller]
pub fn one_note(d: &Diagnostics, path: &str, id: &str) {
    expect_at(d, NOTE, INFO, path);
    assert_eq!(
        unresolved_names(d),
        [id.to_owned()],
        "{}",
        lines(d).join("\n")
    );
    assert!(
        d.iter().all(|f| f.severity < WARNING),
        "{}",
        lines(d).join("\n")
    );
}

/// Requires a finding with code `name`, `severity` and the game's `text` exactly.
#[track_caller]
pub fn expect(d: &Diagnostics, name: &str, severity: Severity, text: &str) {
    assert!(
        d.iter()
            .any(|f| f.code.id() == name && f.severity == severity && f.code.to_string() == text),
        "no {severity:?} {name} \"{text}\" in\n{}",
        lines(d).join("\n")
    );
}

/// Requires a finding with code `name` and `severity` at the JSON path `path`.
#[track_caller]
pub fn expect_at(d: &Diagnostics, name: &str, severity: Severity, path: &str) {
    assert!(
        d.iter().any(|f| f.code.id() == name
            && f.severity == severity
            && f.location.json_path.to_string() == path),
        "no {severity:?} {name} at {path} in\n{}",
        lines(d).join("\n")
    );
}

/// Requires no finding with code `name`.
#[track_caller]
pub fn none(d: &Diagnostics, name: &str) {
    assert!(
        d.iter().all(|f| f.code.id() != name),
        "{}",
        lines(d).join("\n")
    );
}

/// Requires no finding at all.
#[track_caller]
pub fn silent(d: &Diagnostics) {
    assert!(d.is_empty(), "{}", lines(d).join("\n"));
}

// ---- the world of a material file ----

/// The client entity file of the worlds of [`material_world`].
pub const THING: &str = "entity/thing.entity.json";
/// The material file of the worlds of [`material_world`].
pub const MATERIAL_FILE: &str = "materials/entity.material";

/// A client entity `demo:thing` whose `default` material is `material`, and whose texture,
/// geometry and render controller [`material_world`] defines.
pub fn thing(material: &str) -> String {
    format!(
        r#"{{ "format_version": "1.10.0", "minecraft:client_entity": {{ "description": {{
            "identifier": "demo:thing",
            "materials": {{ "default": "{material}" }},
            "textures": {{ "default": "textures/entity/thing" }},
            "geometry": {{ "default": "geometry.thing" }},
            "render_controllers": [ "controller.render.default" ] }} }} }}"#
    )
}

/// What [`thing`] names beside its material, each defined, so that the material is the one
/// thing a test's finding can be about: its texture, its geometry and its render controller.
const NAMED: [(&str, &str); 3] = [
    ("textures/entity/thing.png", "an image; no load reads it"),
    (
        "models/entity/thing.geo.json",
        r#"{"format_version": "1.12.0", "minecraft:geometry": [{"description": {"identifier": "geometry.thing", "texture_width": 16, "texture_height": 16}, "bones": [{"name": "root"}]}]}"#,
    ),
    (
        "render_controllers/default.render_controllers.json",
        r#"{"format_version": "1.8.0", "render_controllers": {"controller.render.default": {"geometry": "Geometry.default", "materials": [{"*": "Material.default"}], "textures": ["Texture.default"]}}}"#,
    ),
];

/// A [`shipped_world`] whose resource pack holds the game's fancy list, `materials` as
/// [`MATERIAL_FILE`], what [`NAMED`] defines and the files `more`, and whose behaviour pack
/// defines the entity `demo:thing`.
pub fn material_world(materials: &str, more: &[(&str, &str)]) -> StackSet {
    let fancy = material_fixture("vanilla/fancy.json");
    let mut files = vec![
        ("materials/fancy.json", fancy.as_str()),
        (MATERIAL_FILE, materials),
    ];
    files.extend_from_slice(&NAMED);
    files.extend_from_slice(more);
    let behavior = entity("demo:thing");
    shipped_world(&[("entities/thing.json", &behavior)], &files)
}

/// The findings at `file` above debug, as code, severity and text.
pub fn found_at(d: &Diagnostics, file: &str) -> Vec<(&'static str, Severity, String)> {
    d.iter()
        .filter(|f| {
            f.severity > Severity::Debug
                && f.location.path.as_ref().is_some_and(|p| p.as_str() == file)
        })
        .map(|f| (f.code.id(), f.severity, f.code.to_string()))
        .collect()
}

/// Whether each finding at `file` above debug is a kept error, in the order of [`found_at`].
pub fn kept_at(d: &Diagnostics, file: &str) -> Vec<bool> {
    d.iter()
        .filter(|f| {
            f.severity > Severity::Debug
                && f.location.path.as_ref().is_some_and(|p| p.as_str() == file)
        })
        .map(|f| f.kept)
        .collect()
}
