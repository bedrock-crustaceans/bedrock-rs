//! The side files of a stack, `rp.texture_ui_infos()`: the highest pack's copy of each path, the
//! side files without an image, the active subpack's copies, and where each finding is.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::document::Document;
use bedrock_addon::families::texture_ui_info::{SliceSize, TextureUiInfo};
use bedrock_addon::storage::PackPath;

use super::common::{codes, pack_number, stack_of, subpack_stacks};
use super::in_files::assert_in_files;

fn nineslice(doc: &Document<TextureUiInfo>) -> (Option<SliceSize>, Option<[f32; 2]>) {
    match doc.value() {
        TextureUiInfo::Nineslice(nineslice) => (nineslice.nineslice_size, nineslice.base_size),
        other => panic!("a nine-slice description, not {other:?}"),
    }
}

#[test]
fn a_highest_side_file_that_is_not_json_leaves_the_image_without_one() {
    // The image is left without a side file; a lower pack's copy does not stand in (two and
    // three packs).
    let good: &[(&str, &str)] = &[
        ("textures/ui/x.json", r#"{ "nineslice_size": 2 }"#),
        ("textures/ui/x.png", ""),
    ];
    for lower in [1, 2] {
        let mut packs = vec![good; lower];
        packs.push(&[("textures/ui/x.json", "{ nope")]);
        let stack = stack_of(&packs);
        let infos = stack.texture_ui_infos();
        assert!(
            infos
                .get(&PackPath::from_static("textures/ui/x.json"))
                .is_none()
        );
        let found: Vec<_> = infos.diagnostics().collect();
        assert_eq!(
            codes(found.iter().copied()),
            [("core/syntax", Severity::Error)]
        );
        assert_eq!(pack_number(found[0], lower + 1), Some(lower));
        assert_eq!(
            found[0].location.path.as_ref().unwrap().as_str(),
            "textures/ui/x.json"
        );
    }
}

#[test]
fn the_highest_pack_s_side_file_applies_whichever_pack_has_the_image() {
    let stack = stack_of(&[
        &[
            ("textures/ui/x.png", ""),
            ("textures/ui/x.json", r#"{ "nineslice_size": 1 }"#),
        ],
        &[("textures/ui/other.png", "")],
        &[(
            "textures/ui/x.json",
            r#"{ "nineslice_size": 3, "base_size": [-1, 1] }"#,
        )],
    ]);
    let infos = stack.texture_ui_infos();
    let side = infos
        .get(&PackPath::from_static("textures/ui/x.json"))
        .expect("a side file");
    assert_eq!(nineslice(side).0, Some(SliceSize::All(3.0)));
    assert_eq!(side.origin().pack.index(), Some(0));
    let found: Vec<_> = infos.diagnostics().collect();
    assert_eq!(
        codes(found.iter().copied()),
        [("texture_ui_info/negative_base_size", Severity::Info)],
        "the side file's own finding only"
    );
    assert_eq!(pack_number(found[0], 3), Some(2));
    assert_eq!(infos.iter().count(), 1);
}

#[test]
fn a_side_file_without_an_image_in_any_pack_is_an_ignored_file() {
    let stack = stack_of(&[
        &[
            ("textures/ui/x.json", "{}"),
            ("textures/ui/sub/y.json", "{}"),
            ("textures/ui/y.png", ""),
        ],
        &[
            ("textures/ui/x.json", "{}"),
            ("textures/ui/z.json", "{}"),
            ("textures/ui/z.json.png", ""),
            ("textures/x.png", ""),
        ],
    ]);
    let infos = stack.texture_ui_infos();
    let found: Vec<(usize, String)> = infos
        .diagnostics()
        .map(|d| {
            assert_eq!(
                (d.code.id(), d.severity),
                ("core/ignored_file", Severity::Info)
            );
            (
                pack_number(d, 2).unwrap(),
                d.location.path.as_ref().unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            (0, "textures/ui/sub/y.json".to_owned()),
            (1, "textures/ui/x.json".to_owned()),
            (1, "textures/ui/z.json".to_owned()),
        ],
        "once per path, at the highest copy; an image of another folder or name is none"
    );
    assert!(
        infos
            .get(&PackPath::from_static("textures/ui/x.json"))
            .is_some(),
        "the file is still read"
    );
}

#[test]
fn every_image_extension_and_the_bare_name_count_as_the_image() {
    for image in ["x.tga", "x.png", "x.jpg", "x.jpeg", "x.hdr", "x.ktx", "x"] {
        let path = format!("textures/ui/{image}");
        let stack = stack_of(&[&[(path.as_str(), "")], &[("textures/ui/x.json", "{}")]]);
        assert_eq!(codes(stack.texture_ui_infos().diagnostics()), [], "{image}");
    }
    for other in ["x.PNG", "x.gif", "x.png.bak", "xx.png", "x.json.png"] {
        let path = format!("textures/ui/{other}");
        let stack = stack_of(&[&[(path.as_str(), ""), ("textures/ui/x.json", "{}")]]);
        assert_eq!(
            codes(stack.texture_ui_infos().diagnostics()),
            [("core/ignored_file", Severity::Info)],
            "{other}"
        );
    }
}

#[test]
fn the_active_subpack_s_copy_is_used() {
    let set = subpack_stacks(&[
        ("textures/ui/Banners.json", br#"{ "nineslice_size": 1 }"#),
        (
            "subpacks/hi/textures/ui/Banners.json",
            br#"{ "nineslice_size": 2 }"#,
        ),
        ("textures/ui/Banners.png", b""),
    ]);
    let infos = set.resource.texture_ui_infos();
    let side = infos
        .get(&PackPath::from_static("textures/ui/Banners.json"))
        .expect("keyed without the subpack folder");
    assert_eq!(nineslice(side).0, Some(SliceSize::All(2.0)));
    assert_eq!(
        side.origin().path.as_str(),
        "subpacks/hi/textures/ui/Banners.json"
    );
    assert_eq!(codes(infos.diagnostics()), []);
    assert_eq!(infos.iter().count(), 1);
}

#[test]
fn every_finding_names_its_pack_and_file() {
    // A slice size of another shape is the crate's own information; the file loads.
    let stack = stack_of(&[&[
        ("textures/ui/a.png", ""),
        ("textures/ui/a.json", r#"{ "nineslice_size": "x" }"#),
        ("textures/ui/b.png", ""),
        ("textures/ui/b.json", "{"),
    ]]);
    assert_in_files(
        stack.texture_ui_infos().diagnostics(),
        "pack 0",
        &["textures/ui/a.json", "textures/ui/b.json"],
    );
}
