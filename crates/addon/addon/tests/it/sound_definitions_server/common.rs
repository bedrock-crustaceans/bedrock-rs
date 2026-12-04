//! The server sound definitions documents the stack tests build.

pub const PATH: &str = "sounds/sound_definitions.json";

/// A 1.26.60 document around `definitions` (the array's elements).
pub fn file(definitions: &str) -> String {
    format!(
        r#"{{"format_version": "1.26.60", "minecraft:server_sound_definitions": [{definitions}]}}"#
    )
}

pub const CLICK: &str = r#"{ "sound_event_name": "demo:click" }"#;
