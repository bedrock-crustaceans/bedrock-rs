//! `sound`: any string, and other values as the client's JSON reader turns them into one.

use super::obsidian;
use crate::common::{I, ours};

#[test]
fn sound_takes_any_string() {
    for sound in ["stone", "", "Stone", "not a sound"] {
        let (loaded, found) = obsidian(&format!(r#""sound": "{sound}""#));
        assert_eq!(loaded.block("obsidian").sound.as_deref(), Some(sound));
        assert_eq!(loaded.block("obsidian").sound(), sound);
        assert_eq!(found, [], "values are not validated");
    }
}

#[test]
fn sound_reads_other_values_as_jsoncpp_does() {
    // The game says nothing; we tell an information.
    let not_a_string = || ours("core/invalid_type", I, "obsidian/sound");
    for (value, read) in [
        ("5", ""),
        ("1.5", ""),
        ("[]", ""),
        (r#"["stone"]"#, ""),
        ("{}", ""),
        ("true", "true"),
        ("false", "false"),
    ] {
        let (loaded, found) = obsidian(&format!(r#""sound": {value}"#));
        assert_eq!(
            loaded.block("obsidian").sound.as_deref(),
            Some(read),
            "{value}"
        );
        assert_eq!(found, [not_a_string()], "{value}");
    }
}

#[test]
fn a_null_sound_is_the_client_s_default() {
    let (loaded, found) = obsidian(r#""sound": null"#);
    assert_eq!(loaded.block("obsidian").sound, None);
    assert_eq!(loaded.block("obsidian").sound(), "normal");
    assert_eq!(found, []);
}
