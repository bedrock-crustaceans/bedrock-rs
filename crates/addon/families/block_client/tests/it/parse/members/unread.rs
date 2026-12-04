//! Members the client never reads: told, kept as written, and changing nothing it draws. The
//! game says nothing of them.

use super::obsidian;
use crate::common::{I, file, file_at, load_one, ours};

/// An entry with three members the client never reads beside its `textures`.
const UNREAD: &str =
    r#""brightness_gamma": 0.7, "sounds": "stone", "client_entity": {"a": 1}, "textures": "t""#;

#[test]
fn a_member_the_client_never_reads_is_told_and_changes_nothing() {
    let (loaded, found) = obsidian(UNREAD);
    let block = loaded.block("obsidian");
    assert_eq!(
        block.face_textures(),
        ["t"; 6],
        "the merged result is unaffected"
    );
    assert_eq!(block.sound(), "normal", "`sounds` is not `sound`");
    assert_eq!(block.ambient_occlusion_exponent(), 1.0);
    assert_eq!(
        found,
        [
            ours("core/ignored_member", I, "obsidian/brightness_gamma"),
            ours("core/ignored_member", I, "obsidian/sounds"),
            ours("core/ignored_member", I, "obsidian/client_entity"),
        ]
    );
}

#[test]
fn a_member_the_client_never_reads_is_kept_as_written() {
    let (loaded, _) = obsidian(UNREAD);
    let extra: Vec<&str> = loaded
        .block("obsidian")
        .extra
        .iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(extra, ["brightness_gamma", "sounds", "client_entity"]);
}

#[test]
fn a_member_named_like_a_read_one_in_another_case_is_unread() {
    let (_, found) = obsidian(r#""Textures": "t", "extra": 1"#);
    assert_eq!(
        found,
        [
            ours("core/ignored_member", I, "obsidian/Textures"),
            ours("core/ignored_member", I, "obsidian/extra"),
        ]
    );
}

#[test]
fn an_unread_member_is_told_once_per_entry_split_or_skipped() {
    // Skipped: `wool` is an old name at 1.21.40.
    let loaded = load_one(&file(r#""wool": {"textures": "w", "sounds": "cloth"}"#));
    let found = loaded.found();
    assert_eq!(found.len(), 2);
    assert_eq!(found[0], ours("core/ignored_member", I, "wool/sounds"));
    // Split onto the sixteen wools at 1.1.0.
    let loaded = load_one(&file_at(
        "[1, 1, 0]",
        r#""wool": {"textures": "w", "sounds": "cloth"}"#,
    ));
    assert_eq!(
        loaded.found(),
        [ours("core/ignored_member", I, "wool/sounds")]
    );
    assert_eq!(loaded.registry().len(), 16);
}
