//! The atomic client entity in a resource stack: which files a pack's folder gives, which
//! pack's definition wins, and where a stack's findings are.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::visual::HasVisuals;

use super::common::*;
use super::in_files::assert_in_files;
use super::stacks::*;

const FILE: &str = "atomic_client_entities/wisp.json";

/// The two files whose extension is not exactly `json` are never read.
#[test]
fn files_whose_extension_is_not_exactly_json_are_never_read() {
    let wisp = wisp("", "");
    let files = [
        ("atomic_client_entities/wisp.txt", wisp.as_str()),
        ("atomic_client_entities/wisp.JSON", wisp.as_str()),
    ];
    let set = stack(&[pack(&files)]);
    let entities = set.resource.entities_client_atomic();
    assert!(entities.is_empty());
    assert!(entities.rejected().is_empty());
    assert_eq!(entities.diagnostics().count(), 0);
}

/// An empty file is not loaded, with the information alone.
#[test]
fn an_empty_file_is_listed_as_rejected_with_a_note() {
    let files = [("atomic_client_entities/empty.json", "")];
    let set = stack(&[pack(&files)]);
    let entities = set.resource.entities_client_atomic();
    assert!(entities.is_empty());
    assert_eq!(entities.rejected().len(), 1);
    let found: Vec<String> = entities.diagnostics().map(line).collect();
    assert_eq!(found, ["Info core/empty_document  empty document"]);
}

#[test]
fn the_top_pack_s_definition_wins_and_the_lower_one_is_noted_as_shadowed() {
    let top = wisp(r#""geometry": {"default": "geometry.top"}"#, "");
    let bottom = wisp(r#""geometry": {"default": "geometry.bottom"}"#, "");
    let set = stack(&[pack(&[(FILE, &top)]), pack(&[(FILE, &bottom)])]);
    let entities = set.resource.entities_client_atomic();
    let entity = entities.get(&id("demo:wisp")).unwrap();
    assert_eq!(
        entity.visuals().geometry("default").unwrap().as_str(),
        "geometry.top"
    );
    assert_eq!(entity.origin().pack.name(), "pack 1");
    let shadowed: Vec<_> = entities
        .diagnostics()
        .filter(|f| f.code.id() == "core/entity_client_atomic_shadowed")
        .collect();
    assert_eq!(shadowed.len(), 1);
    assert_eq!(shadowed[0].severity, Severity::Info);
    assert_eq!(shadowed[0].location.pack.as_ref().unwrap().name(), "pack 2");
    assert_eq!(entities.len(), 1);
}

#[test]
fn inside_a_pack_the_last_file_wins() {
    let a = wisp(r#""geometry": {"default": "geometry.a"}"#, "");
    let b = wisp(r#""geometry": {"default": "geometry.b"}"#, "");
    let files = [
        ("atomic_client_entities/a.json", a.as_str()),
        ("atomic_client_entities/b.json", b.as_str()),
    ];
    let set = stack(&[pack(&files)]);
    let entities = set.resource.entities_client_atomic();
    let entity = entities.get(&id("demo:wisp")).unwrap();
    assert_eq!(
        entity.visuals().geometry("default").unwrap().as_str(),
        "geometry.b"
    );
}

#[test]
fn a_definition_replaces_the_lower_one_whole() {
    let top = wisp(r#""geometry": {"default": "geometry.top"}"#, "");
    let bottom = wisp(
        r#""textures": {"default": "textures/bottom"}, "geometry": {"default": "geometry.bottom"}"#,
        "",
    );
    let set = stack(&[pack(&[(FILE, &top)]), pack(&[(FILE, &bottom)])]);
    let entities = set.resource.entities_client_atomic();
    let entity = entities.get(&id("demo:wisp")).unwrap();
    assert!(entity.description.textures.is_none());
    assert!(entity.origin().contributors.is_empty());
}

#[test]
fn a_refused_top_definition_keeps_the_lower_one_without_a_shadow_note() {
    let top = boxed("-1", "1");
    let bottom = wisp(r#""geometry": {"default": "geometry.bottom"}"#, "");
    let set = stack(&[pack(&[(FILE, &top)]), pack(&[(FILE, &bottom)])]);
    let entities = set.resource.entities_client_atomic();
    let entity = entities.get(&id("demo:wisp")).unwrap();
    assert_eq!(entity.origin().pack.name(), "pack 2");
    assert_eq!(entities.rejected().len(), 1);
    assert_eq!(entities.rejected()[0].origin.pack.name(), "pack 1");
    assert!(
        entities
            .diagnostics()
            .all(|f| f.code.id() != "core/entity_client_atomic_shadowed")
    );
}

#[cfg(feature = "entity_client")]
#[test]
fn an_atomic_and_a_client_entity_of_one_identifier_load_side_by_side() {
    use bedrock_addon::id::EntityId;
    let client = r#"{"format_version": "1.10.0", "minecraft:client_entity": {"description": {"identifier": "demo:wisp"}}}"#;
    let atomic = wisp("", "");
    let files = [("entity/wisp.json", client), (FILE, atomic.as_str())];
    let set = stack(&[pack(&files)]);
    assert!(
        set.resource
            .entities_client()
            .contains(&EntityId::parse("demo:wisp"))
    );
    assert!(
        set.resource
            .entities_client_atomic()
            .contains(&id("demo:wisp"))
    );
    assert!(
        set.resource
            .entities_client()
            .diagnostics()
            .next()
            .is_none()
    );
    assert!(
        set.resource
            .entities_client_atomic()
            .diagnostics()
            .next()
            .is_none()
    );
}

#[test]
fn files_in_sub_folders_are_read() {
    // the directory is read with its sub-folders.
    let wisp = wisp("", "");
    let files = [("atomic_client_entities/demo/wisp.json", wisp.as_str())];
    let set = stack(&[pack(&files)]);
    assert_eq!(set.resource.entities_client_atomic().len(), 1);
}

#[test]
fn every_finding_names_its_pack_and_file() {
    let unknown = r#"{"format_version": "beta", "minecraft:atomic_client_entity": {"description": {"identifier": "a:b"}, "unknown": 1}}"#;
    let malformed = r#"{"format_version": "x", "minecraft:atomic_client_entity": {"description": {"identifier": "a:c"}}}"#;
    let files = [
        ("atomic_client_entities/unknown.json", unknown),
        ("atomic_client_entities/malformed.json", malformed),
        ("atomic_client_entities/broken.json", "{"),
    ];
    let set = stack(&[pack(&files)]);
    assert_in_files(
        set.resource.entities_client_atomic().diagnostics(),
        "pack 1",
        &files.map(|(path, _)| path),
    );
}

/// An atomic `demo:wisp` with a geometry that names the render controllers `names`.
fn naming_controllers(names: &[&str]) -> String {
    let names: Vec<String> = names.iter().map(|name| format!("\"{name}\"")).collect();
    format!(
        r#"{{"format_version": "beta", "minecraft:atomic_client_entity": {{"description": {{"identifier": "demo:wisp", "geometry": {{"default": "geometry.wisp"}}, "render_controllers": [{}]}}}}}}"#,
        names.join(", ")
    )
}

/// Without the link pass a document loads, and loading says nothing of the controllers it
/// names: vanilla finds these at render time, never at load.
#[test]
fn loading_alone_resolves_no_render_controller() {
    let wisp = naming_controllers(&["controller.render.ok", "controller.render.absent"]);
    let files = [(FILE, wisp.as_str())];
    let set = stack(&[pack(&files)]);
    let entities = set.resource.entities_client_atomic();
    let entity = entities.get(&id("demo:wisp")).unwrap();
    silent(entity.diagnostics());
    assert!(entities.diagnostics().next().is_none());
}

/// A render controller no file defines is kept: nothing is skipped at load.
#[test]
fn a_named_controller_that_does_not_exist_is_kept() {
    let text = naming_controllers(&["controller.render.wisp", "controller.render.absent"]);
    let controllers = r#"{"format_version": "1.8.0", "render_controllers": {"controller.render.wisp": {"geometry": "Geometry.default", "materials": [{"*": "Material.default"}], "textures": ["Texture.default"]}}}"#;
    let set = stack(&[pack(&[
        (FILE, text.as_str()),
        (
            "render_controllers/wisp.render_controllers.json",
            controllers,
        ),
    ])]);
    let entities = set.resource.entities_client_atomic();
    let entity = entities.get(&id("demo:wisp")).unwrap();
    assert_eq!(
        entity
            .description
            .render_controllers
            .as_ref()
            .unwrap()
            .len(),
        2
    );
}
