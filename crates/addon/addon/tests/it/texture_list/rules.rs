//! The findings of a base-game pack's list: a pack opened from the game's own packages.

use bedrock_addon::diagnostic::Severity::Info;
use bedrock_addon::families::texture_list::TextureListMode;
use bedrock_addon::pack::PackOrigin;

use crate::texture_list::common::{FILE, at, found, mode, pack_of, shown, stack_from, stack_of};

#[test]
fn a_base_game_pack_without_a_list_gets_vanilla_s_developer_log_line() {
    let stack = stack_from("no_list", PackOrigin::Package);
    assert_eq!(mode(&stack), TextureListMode::Scan);
    let findings: Vec<_> = stack.texture_lists().diagnostics().collect();
    assert_eq!(
        shown(findings.iter().copied()),
        [at("texture_list/no_list_in_base_pack", Info, "")]
    );
    assert_eq!(
        findings[0].code.to_string(),
        "Failed to find textures/textures_list.json in pack 1 for a base pack with a texture directory, falling back to pack iteration"
    );
}

#[test]
fn a_base_game_pack_without_a_texture_directory_has_no_finding() {
    let pack = pack_of(1, &[("sounds.json", b"{}")], PackOrigin::Package);
    assert_eq!(found(&stack_of(vec![pack])), []);
}

#[test]
fn a_base_game_pack_with_a_list_has_no_finding() {
    let pack = pack_of(
        1,
        &[(FILE, br#"["textures/a"]"#), ("textures/a.png", b"")],
        PackOrigin::Package,
    );
    assert_eq!(found(&stack_of(vec![pack])), []);
}

// `resource_packs/vanilla_1.26.10/textures/texture_list.json` of the 1.26.45 retail build,
// copied unchanged (163 entries).
#[test]
fn a_base_game_pack_with_only_the_misnamed_list_gets_the_developer_log_line_and_an_ignored_file() {
    let stack = stack_from("vanilla_misnamed_list", PackOrigin::Package);
    assert_eq!(mode(&stack), TextureListMode::Scan);
    assert_eq!(
        found(&stack),
        [
            at("texture_list/no_list_in_base_pack", Info, ""),
            at("core/ignored_file", Info, "textures/texture_list.json:"),
        ]
    );
}
