//! Every scalar member of a client entity's description, at each format version, read from every
//! JSON type: each line pins what the load says (code, severity, path, span) and, when the
//! document loads, the document written back. The table is what the members read before they
//! became plain scalars, and the oracle of that change.

use std::fmt::Write as _;

use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_test_support::{SCALAR_VALUES, scalar_outcome};

use super::EntityClient;

/// The payload key the documents are written under.
const PAYLOAD: &str = "minecraft:client_entity";

/// Loads `text` as a client entity file.
fn load(text: &str) -> Result<Document<EntityClient>, Rejected> {
    EntityClient::parse(
        &PackPath::from_static("entity/wand.entity.json"),
        text.as_bytes(),
        &LoadContext::detached(),
    )
}

/// The format versions the table reads each place at.
const VERSIONS: &[&str] = &["1.8.0", "1.10.0", "1.26.0"];

/// The members of `description` the table reads, `@@` standing for the value.
const PLACES: &[(&str, &str)] = &[
    ("identifier", r#""identifier": @@"#),
    ("materials.default", r#""materials": {"default": @@}"#),
    ("queryable_geometry", r#""queryable_geometry": @@"#),
    ("spawn_egg.texture", r#""spawn_egg": {"texture": @@}"#),
    (
        "spawn_egg.texture_index",
        r#""spawn_egg": {"texture_index": @@}"#,
    ),
    ("spawn_egg.base_color", r#""spawn_egg": {"base_color": @@}"#),
    (
        "spawn_egg.overlay_color",
        r#""spawn_egg": {"overlay_color": @@}"#,
    ),
    (
        "scripts.variables",
        r#""scripts": {"variables": {"variable.x": @@}}"#,
    ),
    (
        "scripts.initialize[0]",
        r#""scripts": {"initialize": [@@]}"#,
    ),
    (
        "scripts.pre_animation[0]",
        r#""scripts": {"pre_animation": [@@]}"#,
    ),
    ("particle_emitters.x", r#""particle_emitters": {"x": @@}"#),
    (
        "animation_controllers[0].x",
        r#""animation_controllers": [{"x": @@}]"#,
    ),
    ("render_controllers[0]", r#""render_controllers": [@@]"#),
    ("enable_attachables", r#""enable_attachables": @@"#),
    (
        "held_item_ignores_lighting",
        r#""held_item_ignores_lighting": @@"#,
    ),
    ("hide_armor", r#""hide_armor": @@"#),
    ("held_item_scale", r#""held_item_scale": @@"#),
];

/// The document of `version` whose description holds `member` (and an identifier, unless
/// `member` is the identifier).
fn document(version: &str, member: &str) -> String {
    let identifier = if member.starts_with(r#""identifier""#) {
        String::new()
    } else {
        r#""identifier": "demo:wand", "#.to_owned()
    };
    format!(
        r#"{{"format_version": "{version}", "{PAYLOAD}": {{"description": {{{identifier}{member}}}}}}}"#
    )
}

/// The whole table, one line per version, place and value.
pub(crate) fn table() -> String {
    let mut table = String::new();
    for version in VERSIONS {
        for (name, place) in PLACES {
            for value in SCALAR_VALUES {
                let text = document(version, &place.replace("@@", value));
                let _ = writeln!(
                    table,
                    "{version} {name} {value} => {}",
                    scalar_outcome(load(&text))
                );
            }
        }
    }
    table
}

#[test]
fn every_scalar_member_reads_as_pinned() {
    let table = table();
    let expected = include_str!("scalar_tests.expected");
    assert!(table == expected, "--- actual ---\n{table}--- end ---");
}
