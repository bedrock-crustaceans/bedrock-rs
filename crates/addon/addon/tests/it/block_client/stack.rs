//! `rp.blocks_client()`: the packs of a stack merged field by field, and the walk that finds
//! each pack's file.

use bedrock_addon::families::block_client::BlockClient;
use bedrock_addon::families::block_client::codes::NOT_JSON;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{PackStack, Resource};

use super::common::{E, Found, I, W, base, faces, file, file_at, leak, load, six, user, vanilla};
use super::pack_common::rp;

#[test]
fn a_higher_pack_overrides_field_by_field() {
    let loaded = load(&[
        base(&file(
            r#""obsidian": {"textures": "a", "sound": "stone", "isotropic": true}"#,
        )),
        user(&file(
            r#""obsidian": {"textures": {"up": "b", "down": "b", "side": "c"}}"#,
        )),
        user(&file(r#""obsidian": {"sound": "wood", "textures": 5}"#)),
    ]);
    let obsidian = loaded.block("obsidian");
    // Pack 2's invalid `textures` leaves pack 1's in place.
    assert_eq!(
        obsidian.textures,
        Some(faces(["b", "b", "c", "c", "c", "c"]))
    );
    assert_eq!(obsidian.sound.as_deref(), Some("wood"));
    assert_eq!(obsidian.isotropic_mask(), 0xff, "from pack 0");
    assert_eq!(
        loaded.found(),
        [vanilla(
            "block_client/bad_textures",
            W,
            "obsidian/textures",
            "'minecraft:obsidian' | Invalid or incomplete texture list."
        )
        .in_pack(2)]
    );
    assert_eq!(loaded.registry().len(), 1);
    assert!(loaded.registry().rejected().is_empty());
}

#[test]
fn the_merged_block_s_origin_is_the_top_entry_with_the_lower_packs_as_contributors() {
    let loaded = load(&[
        base(&file(r#""obsidian": {"textures": "a"}"#)),
        user(&file(r#""obsidian": {"sound": "b"}"#)),
        user(&file(r#""obsidian": {"sound": "c"}"#)),
    ]);
    let origin = loaded.block("obsidian").origin();
    assert_eq!(origin.pack.name(), "rp 2");
    assert_eq!(origin.path.as_str(), "blocks.json");
    assert_eq!(origin.key.as_deref(), Some("obsidian"));
    let mut contributors: Vec<&str> = origin
        .contributors
        .iter()
        .map(bedrock_addon::pack::PackRef::name)
        .collect();
    contributors.sort_unstable();
    assert_eq!(contributors, ["rp 0", "rp 1"]);
}

#[test]
fn every_field_merges_on_its_own_over_three_packs() {
    type Replaced = fn(&BlockClient) -> bool;

    let bottom = file(
        r#""obsidian": {"textures": "t0", "carried_textures": "c0", "isotropic": true,
            "blockshape": "cross_texture", "ambient_occlusion_exponent": 0.25, "sound": "s0",
            "brightness_gamma": 1}"#,
    );
    // Each field alone in the top pack replaces only itself.
    let cases: [(&str, Replaced); 6] = [
        (r#""textures": "t2""#, |b| b.face_textures() == ["t2"; 6]),
        (r#""carried_textures": "c2""#, |b| {
            b.carried_face_textures() == ["c2"; 6]
        }),
        (r#""isotropic": false"#, |b| b.isotropic_mask() == 0),
        (r#""blockshape": "torch""#, |b| {
            b.blockshape.as_deref() == Some("torch")
        }),
        (r#""ambient_occlusion_exponent": 4"#, |b| {
            b.ambient_occlusion_exponent == Some(4.0)
        }),
        (r#""sound": "s2""#, |b| b.sound.as_deref() == Some("s2")),
    ];
    for (index, (member, replaced)) in cases.iter().enumerate() {
        let loaded = load(&[
            user(&bottom),
            user(&file(r#""glass": {"textures": "unrelated"}"#)),
            user(&file(&format!(r#""obsidian": {{{member}}}"#))),
        ]);
        let block = loaded.block("obsidian");
        assert!(replaced(block), "{member}: {block:#?}");
        let unchanged = [
            block.face_textures() == ["t0"; 6],
            block.carried_face_textures() == ["c0"; 6],
            block.isotropic_mask() == 0xff,
            block.blockshape.as_deref() == Some("cross_texture"),
            block.ambient_occlusion_exponent == Some(0.25),
            block.sound.as_deref() == Some("s0"),
        ];
        for (other, same) in unchanged.iter().enumerate() {
            assert_eq!(*same, other != index, "{member} and field {other}");
        }
        assert!(
            block.extra.get("brightness_gamma").is_some(),
            "unread members are kept"
        );
        assert_eq!(block.origin().pack.name(), "rp 2");
    }
}

#[test]
fn textures_and_isotropic_are_each_replaced_whole() {
    // `textures` all six faces at once, `isotropic` the whole mask.
    let loaded = load(&[
        user(&file(
            r#""obsidian": {"textures": {"up": "u", "down": "d", "side": "s"}, "isotropic": {"up": true, "down": true}}"#,
        )),
        user(&file(
            r#""obsidian": {"textures": "all", "isotropic": {"north": true}}"#,
        )),
    ]);
    assert_eq!(loaded.textures("obsidian"), six("all"));
    assert_eq!(loaded.block("obsidian").isotropic_mask(), 0x04);
}

#[test]
fn a_null_field_in_a_higher_pack_changes_nothing() {
    let bottom = file(
        r#""obsidian": {"textures": "t0", "carried_textures": "c0", "isotropic": true,
            "blockshape": "cross_texture", "ambient_occlusion_exponent": 0.25, "sound": "s0",
            "brightness_gamma": 1}"#,
    );
    let loaded = load(&[
        user(&bottom),
        user(&file(
            r#""obsidian": {"textures": null, "carried_textures": null, "isotropic": null, "blockshape": null, "ambient_occlusion_exponent": null, "sound": null}"#,
        )),
    ]);
    let block = loaded.block("obsidian");
    assert_eq!(block.face_textures(), ["t0"; 6]);
    assert_eq!(block.sound(), "s0");
    assert_eq!(block.blockshape.as_deref(), Some("cross_texture"));
    assert_eq!(block.isotropic_mask(), 0xff);
}

#[test]
fn a_pack_without_the_block_or_without_the_file_takes_no_part() {
    let loaded = load(&[
        user(&file(r#""obsidian": {"textures": "low"}"#)),
        user(&file(r#""glass": {"textures": "g"}"#)),
    ]);
    assert_eq!(loaded.textures("obsidian"), six("low"));
    assert_eq!(loaded.block("obsidian").origin().pack.name(), "rp 0");
    assert!(loaded.block("obsidian").origin().contributors.is_empty());
}

#[test]
fn a_stack_without_blocks_json_has_no_client_blocks() {
    // A custom block without an entry gets no graphics from this loader.
    let empty = PackStack::<Resource>::of(
        [rp(1).file("textures/terrain_texture.json", b"{}").open()],
        LoadOptions::default(),
    )
    .unwrap();
    assert!(empty.blocks_client().is_empty());
    assert_eq!(empty.blocks_client().diagnostics().count(), 0);
}

#[test]
fn a_file_that_is_not_json_is_refused_and_the_lower_pack_s_values_stay() {
    // The game skips such a file in silence; we refuse it with an information. The lower
    // pack's values survive unchanged.
    let valid = file(r#""obsidian": {"textures": "a", "sound": "stone"}"#);
    for broken in [
        r#"{"format_version": "1.21.40", "obsidian": {"textures": "b""#,
        "",
        "[]",
        "5",
        r#""blocks""#,
        "{\"a\": }",
    ] {
        let loaded = load(&[user(&valid), user(broken)]);
        assert_eq!(loaded.textures("obsidian"), six("a"), "{broken:?}");
        assert_eq!(loaded.block("obsidian").sound(), "stone");
        let found = loaded.found();
        assert_eq!(found.len(), 1, "{broken:?}: {found:#?}");
        assert_eq!(
            (
                found[0].code,
                found[0].severity,
                found[0].pack.as_str(),
                found[0].at.as_str()
            ),
            ("block_client/not_json", I, "rp 1", ""),
            "{broken:?}"
        );
        // The text is ours, with the reason as its one argument: which reason a file is
        // refused for is the reader's own variant (`resolve::tests`), not a wording.
        let finding = loaded.registry().diagnostics().next().cloned();
        assert!(
            finding.as_ref().is_some_and(|finding| {
                let message = finding.syntax_message().unwrap_or_default();
                finding.is(&NOT_JSON)
                    && NOT_JSON.template()
                        == "blocks.json is not valid JSON ({}); clients ignore this file"
                    && finding.code.args_of(&NOT_JSON) == Some(&[message.to_owned()][..])
                    && !message.is_empty()
            }),
            "{broken:?}: {finding:?}"
        );
        assert_eq!(loaded.registry().rejected().len(), 1);
        assert_eq!(loaded.registry().rejected()[0].origin.pack.name(), "rp 1");
    }
}

#[test]
fn a_broken_lower_file_takes_nothing_from_the_higher_one() {
    let valid = file(r#""obsidian": {"textures": "a", "sound": "stone"}"#);
    let loaded = load(&[user("{"), user(&valid)]);
    assert_eq!(loaded.textures("obsidian"), six("a"));
}

#[test]
fn a_file_nested_too_deeply_is_not_json() {
    let valid = file(r#""obsidian": {"textures": "a", "sound": "stone"}"#);
    let deep = format!(r#"{{"a": {}{}}}"#, "[".repeat(200), "]".repeat(200));
    let loaded = load(&[user(&valid), user(&deep)]);
    assert_eq!(
        (loaded.found()[0].code, loaded.found()[0].severity),
        ("block_client/not_json", I)
    );
    assert_eq!(
        loaded.found()[0].text,
        "blocks.json is not valid JSON (nested too deeply); clients ignore this file"
    );
    assert_eq!(loaded.textures("obsidian"), six("a"));
}

#[test]
fn only_blocks_json_at_the_pack_root_is_read() {
    let entry = leak(&file(r#""obsidian": {"textures": "a"}"#));
    let stack = PackStack::<Resource>::of(
        [rp(1)
            .file("blocks.json", leak(&file(r#""glass": {"textures": "g"}"#)))
            .file("Blocks.json", entry)
            .file("blocks.JSON", entry)
            .file("textures/blocks.json", entry)
            .file("blocks/blocks.json", entry)
            .file("blocks.json5", entry)
            .open()],
        LoadOptions::default(),
    )
    .unwrap();
    let ids: Vec<&str> = stack
        .blocks_client()
        .iter()
        .map(|(id, _)| id.as_str())
        .collect();
    assert_eq!(ids, ["minecraft:glass"], "the root file's block alone");
}

#[test]
fn the_registry_is_loaded_once_per_stack() {
    let entry = leak(&file(r#""obsidian": {"textures": "a"}"#));
    let stack = PackStack::<Resource>::of(
        [rp(1).file("blocks.json", entry).open()],
        LoadOptions::default(),
    )
    .unwrap();
    assert!(std::ptr::eq(stack.blocks_client(), stack.blocks_client()));
}

#[test]
fn a_subpack_s_file_replaces_its_pack_s() {
    // One file per stack entry: the active subpack's copy shadows the pack's own (inferred; the loader's walk keys a subpack file by its path in the pack).
    use bedrock_addon::pack::{PackOrigin, PackRepository, PackSelection, WorldPacks};
    let spec = rp(1)
        .subpack("hd", "HD", 1)
        .file(
            "blocks.json",
            leak(&file(
                r#""obsidian": {"textures": "pack", "sound": "pack"}"#,
            )),
        )
        .file(
            "subpacks/hd/blocks.json",
            leak(&file(r#""obsidian": {"textures": "subpack"}"#)),
        );
    let mut repository = PackRepository::new();
    repository.add_pack(spec.open(), PackOrigin::User);
    let id = spec.id();
    let world = WorldPacks {
        behavior: Vec::new(),
        resource: vec![PackSelection {
            pack_id: id.uuid,
            version: id.version,
            subpack: Some("hd".to_owned()),
        }],
    };
    let set = repository.stacks(&world, LoadOptions::default());
    let registry = set.resource.blocks_client();
    let block = registry.get(&super::common::block_id("obsidian")).unwrap();
    assert_eq!(block.face_textures(), ["subpack"; 6]);
    assert_eq!(block.sound(), "normal", "the pack's own file is not read");
    assert_eq!(block.origin().path.as_str(), "subpacks/hd/blocks.json");
}

/// A file with `count` entries: custom blocks, vanilla names, and one legacy key.
fn many_entries(count: usize) -> String {
    let mut entries: Vec<String> = (0..count)
        .map(|n| {
            format!(
                r#""demo:block_{n}": {{"textures": {{"up": "u{n}", "down": "d{n}", "side": "s{n}"}}, "sound": "stone", "isotropic": {{"up": true, "down": true}}, "ambient_occlusion_exponent": 0.5}}"#
            )
        })
        .collect();
    entries.push(r#""obsidian": {"textures": "o", "blockshape": "cross_texture"}"#.to_owned());
    file(&entries.join(", "))
}

/// A stack of two packs with many entries each: every block is merged from both, in order.
/// (What a load costs is measured where it could be more than linear, on the functions
/// themselves: the family's `src/cost.rs`.)
#[test]
fn two_packs_of_many_entries_merge_block_by_block() {
    let count = 300;
    let text = many_entries(count);
    let loaded = load(&[user(&text), user(&text)]);
    assert_eq!(loaded.registry().len(), count + 1);
    for n in [0, count / 2, count - 1] {
        let block = loaded.block(&format!("demo:block_{n}"));
        assert_eq!(block.origin().contributors.len(), 1);
        assert_eq!(block.face_textures()[0], format!("u{n}"));
    }
    assert_eq!(loaded.registry().diagnostics().count(), 0);
}

#[test]
fn a_file_version_is_each_file_s_own() {
    // The gates compare each file's own version: a 1.1.0 file below a 1.21.40 file.
    let loaded = load(&[
        user(&file_at("[1, 1, 0]", r#""wool": {"textures": "old"}"#)),
        user(&file(
            r#""white_wool": {"sound": "cloth"}, "wool": {"textures": "new"}"#,
        )),
    ]);
    let white = loaded.block("white_wool");
    assert_eq!(white.face_textures(), ["old:0"; 6]);
    assert_eq!(white.sound(), "cloth");
    assert_eq!(
        white.version().effective.to_string(),
        "1.21.40",
        "the top contribution's"
    );
    assert_eq!(loaded.textures("black_wool"), six("old:15"));
    let found = loaded.problems();
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].code, found[0].severity, found[0].pack.as_str()),
        ("block_client/old_name", E, "rp 1")
    );
}

/// The refused-blockshape warning at `key` for `block`.
fn bad_shape(key: &str, block: &str) -> Found {
    vanilla(
        "block_client/bad_blockshape",
        W,
        &format!("{key}/blockshape"),
        &format!("'{block}' | Invalid blockshape name."),
    )
}

#[test]
fn the_current_shape_is_what_a_lower_entry_made_it() {
    // "Current" is the registration default or a lower pack's value.
    let loaded = load(&[
        user(&file(r#""obsidian": {"blockshape": "cross_texture"}"#)),
        user(&file(r#""obsidian": {"blockshape": "tree"}"#)),
    ]);
    assert_eq!(loaded.block("obsidian").blockshape.as_deref(), Some("tree"));
    assert_eq!(loaded.found(), [], "1 → 31 is no refused conversion");
    // The other way round: the lower `tree` is refused (0 → 31), the higher shape is taken.
    let loaded = load(&[
        user(&file(r#""obsidian": {"blockshape": "tree"}"#)),
        user(&file(r#""obsidian": {"blockshape": "cross_texture"}"#)),
    ]);
    assert_eq!(
        loaded.block("obsidian").blockshape.as_deref(),
        Some("cross_texture")
    );
    assert_eq!(
        loaded.found(),
        [bad_shape("obsidian", "minecraft:obsidian")]
    );
    // A lower pack made it a shulker box (89): `command_block` is refused in the pack above,
    // and the lower shape stays.
    let loaded = load(&[
        user(&file(r#""obsidian": {"blockshape": "shulker_box"}"#)),
        user(&file(r#""obsidian": {"blockshape": "command_block"}"#)),
        user(&file(r#""obsidian": {"sound": "x"}"#)),
    ]);
    assert_eq!(
        loaded.block("obsidian").blockshape.as_deref(),
        Some("shulker_box")
    );
    assert_eq!(
        loaded.found(),
        [bad_shape("obsidian", "minecraft:obsidian").in_pack(1)]
    );
}
