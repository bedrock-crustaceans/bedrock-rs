//! What the writer refuses: `to_json` never returns text the loader refuses, so a value the
//! client would refuse is refused by the writer with the path of the member.

use bedrock_addon_core::document::Content;
use bedrock_addon_core::id::{UiCompositionId, UiRootId};
use bedrock_addon_family_ddui::{Component, Control, UiComposition, UiRoot};
use bedrock_addon_json::{EncodeError, Value};
use bedrock_addon_test_support::json;

use crate::common::*;

/// `demo:screen`: a panel holding a `Panel.Text` with empty `attribs`.
fn valid_root() -> UiRoot {
    let mut text = Control::new(Component::PanelText);
    text.attribs = Some(json("{}"));
    UiRoot::new(
        UiRootId::parse("demo:screen"),
        vec![Control::with_children(Component::Panel, vec![text])],
    )
}

/// Each rule of the strict parse, refused with the path of the member.
#[test]
fn the_writer_refuses_what_the_reader_refuses_with_its_path() {
    type Edit = Box<dyn Fn(&mut UiRoot)>;

    valid_root().to_json().expect("the base value writes");
    let cases: Vec<(&str, Edit, &str)> = vec![
        (
            "an identifier without a namespace",
            Box::new(|r| r.description.identifier = UiRootId::parse("screen")),
            "minecraft:ui-root/description/identifier",
        ),
        (
            "an identifier with an empty name",
            Box::new(|r| r.description.identifier = UiRootId::parse("demo:")),
            "minecraft:ui-root/description/identifier",
        ),
        (
            "an empty root point",
            Box::new(|r| r.attribs.root_point.clear()),
            "minecraft:ui-root/attribs/root_point",
        ),
        (
            "an empty layout",
            Box::new(|r| r.layout.clear()),
            "minecraft:ui-root/layout",
        ),
        (
            "a control outside the root set",
            Box::new(|r| r.layout.push(Control::new(Component::MinecraftFormButton))),
            "minecraft:ui-root/layout/1/component",
        ),
        (
            "a container without children",
            Box::new(|r| r.layout[0].children = None),
            "minecraft:ui-root/layout/0/children",
        ),
        (
            "Panel.Text without attribs",
            Box::new(|r| r.layout[0].children.as_mut().unwrap()[0].attribs = None),
            "minecraft:ui-root/layout/0/children/0/attribs",
        ),
        (
            "attribs on a type that binds none",
            Box::new(|r| {
                let mut spacing = Control::new(Component::PanelSpacing);
                spacing.attribs = Some(json("null"));
                r.layout[0].children.as_mut().unwrap().push(spacing);
            }),
            "minecraft:ui-root/layout/0/children/1/attribs",
        ),
        (
            "children on a leaf",
            Box::new(|r| {
                let button = Control::with_children(Component::MinecraftFormButton, Vec::new());
                r.layout[0].children.as_mut().unwrap().push(button);
            }),
            "minecraft:ui-root/layout/0/children/1/children",
        ),
        (
            "a control outside its parent's set",
            Box::new(|r| {
                let nested = Control::with_children(Component::Panel, Vec::new());
                r.layout[0].children.as_mut().unwrap().push(nested);
            }),
            "minecraft:ui-root/layout/0/children/1/component",
        ),
    ];
    for (what, edit, path) in cases {
        let mut root = valid_root();
        edit(&mut root);
        assert_eq!(refused_at(&root), path, "{what}");
    }
}

/// A typed member only the type that binds it may write.
#[test]
fn the_writer_refuses_a_typed_member_the_type_does_not_bind() {
    let mut text = Control::new(Component::McFormText);
    text.mc.checked = Some(true);
    let panel = Control::with_children(Component::McFormPanel, vec![text]);
    let root = UiRoot::new(UiRootId::parse("demo:screen"), vec![panel]);
    assert_eq!(
        refused_at(&root),
        "minecraft:ui-root/layout/0/children/0/checked"
    );
    let mut stray = Control::with_children(Component::Panel, Vec::new());
    stray.mc.text = Some("x".to_owned());
    let root = UiRoot::new(UiRootId::parse("demo:screen"), vec![stray]);
    assert_eq!(refused_at(&root), "minecraft:ui-root/layout/0/text");
}

/// An empty extension point and a control outside panel content, in a composition.
#[test]
fn the_writer_refuses_a_composition_the_reader_refuses_with_its_path() {
    let mut composition = UiComposition::new(
        UiCompositionId::parse("demo:c"),
        vec![Control::new(Component::MinecraftFormDivider)],
    );
    composition.to_json().expect("writes");
    composition.attribs.extension_point = Some(String::new());
    assert_eq!(refused_at(&composition), POINT_AT);
    composition.attribs.extension_point = Some("demo:slot".to_owned());
    composition
        .to_json()
        .expect("a named extension point writes");
    composition.layout[0] = Control::with_children(Component::Panel, Vec::new());
    assert_eq!(
        refused_at(&composition),
        "minecraft:ui-composition/layout/0/component"
    );
}

/// A tree no catalogue accepts whole is refused where the newest one refuses it.
#[test]
fn the_writer_refuses_a_tree_no_one_catalogue_accepts_whole() {
    let mixed = UiRoot::new(
        UiRootId::parse("demo:screen"),
        vec![Control::with_children(
            Component::Panel,
            vec![Control::with_children(
                Component::MinecraftContextList,
                vec![
                    Control::new(Component::ContainerSlot),
                    Control::new(Component::ContainerItem),
                ],
            )],
        )],
    );
    assert_eq!(
        refused_at(&mixed),
        "minecraft:ui-root/layout/0/children/0/children/1/component"
    );
}

/// `depth` panels' worth of nesting: `Visibility` in `Visibility`, built without recursion.
fn nested(depth: usize) -> UiRoot {
    let mut control = Control::with_children(Component::MinecraftVisibility, Vec::new());
    for _ in 0..depth {
        control = Control::with_children(Component::MinecraftVisibility, vec![control]);
    }
    UiRoot::new(
        UiRootId::parse("demo:deep"),
        vec![Control::with_children(Component::Panel, vec![control])],
    )
}

/// A tree built in memory may nest without bound: it drops without a stack frame per level,
/// reads its extension points the same way, and the writer refuses it rather than write text
/// the reader's depth limit (128 arrays and objects) turns away.
#[test]
fn a_tree_of_any_depth_drops_and_is_refused_past_the_reader_s_limit() {
    let deep = nested(300_000);
    assert!(deep.extension_points().is_empty());
    assert!(matches!(
        deep.to_json(),
        Err(EncodeError::NotRepresentable { .. })
    ));
    drop(deep);
}

/// Whatever is written reads back, at every depth around the limit: 128 levels are the
/// envelope, the payload, `layout`, `markup`, and two per control.
#[test]
fn every_tree_the_writer_writes_reads_back_up_to_the_reader_s_limit() {
    let mut written_depths = 0;
    for depth in 0..=70 {
        let tree = nested(depth);
        match tree.to_json() {
            Ok(text) => {
                written_depths += 1;
                assert_eq!(*loads(root70(&text)).value(), tree, "depth {depth}");
            }
            Err(EncodeError::NotRepresentable { .. }) => {}
            Err(other) => panic!("{other}"),
        }
    }
    assert_eq!(written_depths, 61);
    // The deepest text the reader takes, read from text as a file would be.
    let text = nested(60).to_json().unwrap();
    assert!(nested(61).to_json().is_err());
    loads(root70(&text));
}

/// `attribs` nested past the limit is refused by the writer too.
#[test]
fn attribs_nested_past_the_reader_s_limit_are_refused() {
    let mut value = json("0");
    for _ in 0..200 {
        let array = vec![value];
        value = Value::from(array);
    }
    let mut root = valid_root();
    root.layout[0].children.as_mut().unwrap()[0].attribs = Some(value);
    assert_eq!(
        refused_at(&root),
        "minecraft:ui-root/layout/0/children/0/attribs"
    );
}

/// A leaf in the 128th level, the deepest the reader takes, is written and read back; a
/// container one level above it is refused at its `children`, whose array would be the 129th.
#[test]
fn a_leaf_on_the_deepest_level_is_written_and_a_container_there_is_refused() {
    let chain = |above: usize| {
        let mut control = Control::with_children(
            Component::MinecraftVisibility,
            vec![Control::new(Component::MinecraftFormDivider)],
        );
        for _ in 0..above {
            control = Control::with_children(Component::MinecraftVisibility, vec![control]);
        }
        UiRoot::new(
            UiRootId::parse("demo:deep"),
            vec![Control::with_children(Component::Panel, vec![control])],
        )
    };
    let text = chain(60).to_json().expect("128 levels are written");
    loads(root70(&text));
    let at = refused_at(&chain(61));
    assert!(at.ends_with("/children"), "{at}");
    assert_eq!(at.matches("children").count(), 63);
}
