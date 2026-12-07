//! The root and composition documents and their controls, with their constructors.

use std::collections::HashSet;

use super::Component;
use crate::read;
use bedrock_addon_core::id::{UiCompositionId, UiRootId};
use bedrock_addon_core::schema::{Json, Schema};
use bedrock_addon_json::Value;

/// A data-driven UI root (`minecraft:ui-root`): a named screen, a tree of controls.
///
/// JSON: `{"format_version": "1.21.130", "minecraft:ui-root": {"description": {"identifier":
/// "demo:screen"}, "attribs": {"root_point": "minecraft:screen"}, "layout":
/// [{"component": "Panel", "children": []}]}}`. Every member is required; a member the client
/// does not bind fails the file. The `layout` is the array of controls from engine 1.26.70; an
/// earlier engine reads it as `{"markup": [...]}`, and the writer, which has no engine to ask,
/// writes the array (and the 1.26.70 control names), so a written root does not load in a game
/// older than 1.26.70.
#[derive(Clone, Debug, PartialEq, Schema)]
#[doc(alias = "minecraft:ui-root")]
#[doc(alias = "UIRoot")]
pub struct UiRoot {
    /// JSON `description`.
    pub description: RootDescription,
    /// JSON `attribs`.
    pub attribs: RootAttribs,
    /// JSON `layout`: the top-level controls, at least one, of
    /// [`ChildSet::RootLayout`](crate::ChildSet::RootLayout) (of
    /// [`ChildSet::RootControl`](crate::ChildSet::RootControl) before engine 1.26.70).
    #[schema(read_with = read::layout)]
    pub layout: Vec<Control>,
}

/// The `description` of a root.
#[derive(Clone, Debug, PartialEq, Eq, Schema)]
pub struct RootDescription {
    /// The root's name (JSON `identifier`): a non-empty namespace, `:` and a non-empty name.
    /// A document of a pack the game ships must have `minecraft` somewhere in it; a document
    /// of any other pack must not.
    #[schema(read_with = read::identifier)]
    pub identifier: UiRootId,
}

/// The `attribs` of a root.
#[derive(Clone, Debug, PartialEq, Eq, Schema)]
pub struct RootAttribs {
    /// Where the screen is attached (JSON `root_point`), never empty. Every vanilla root
    /// writes `minecraft:screen`; the client checks no other value when it loads the file.
    #[schema(read_with = read::non_empty)]
    pub root_point: String,
}

/// A data-driven UI composition (`minecraft:ui-composition`): a named list of controls that
/// can be spliced into a root at one of its extension point controls.
///
/// JSON: `{"format_version": "1.21.130", "minecraft:ui-composition": {"description":
/// {"identifier": "demo:extra"}, "attribs": {}, "layout": [{"component":
/// "minecraft:form_divider"}]}}`. `attribs` is required even when it is empty. The `layout` is
/// read and written as a root's is.
#[derive(Clone, Debug, PartialEq, Schema)]
#[doc(alias = "minecraft:ui-composition")]
#[doc(alias = "UIComposition")]
pub struct UiComposition {
    /// JSON `description`.
    pub description: CompositionDescription,
    /// JSON `attribs`.
    pub attribs: CompositionAttribs,
    /// JSON `layout`: the top-level controls, at least one, of
    /// [`ChildSet::PanelContent`](crate::ChildSet::PanelContent).
    #[schema(read_with = read::layout)]
    pub layout: Vec<Control>,
}

/// The `description` of a composition.
#[derive(Clone, Debug, PartialEq, Eq, Schema)]
pub struct CompositionDescription {
    /// The composition's name (JSON `identifier`), under the rules of a root's.
    #[schema(read_with = read::identifier)]
    pub identifier: UiCompositionId,
}

/// The `attribs` of a composition.
#[derive(Clone, Debug, PartialEq, Eq, Schema)]
pub struct CompositionAttribs {
    /// The extension point the composition is spliced in at (JSON `extension_point`), never
    /// empty when written: the `attribs.name` of an `ExtensionPoint` control of a loaded
    /// root. Only a pack the game ships may write it.
    #[schema(read_with = read::non_empty)]
    pub extension_point: Option<String>,
}

/// One control: `{"component": "minecraft:form_button", "attribs": {…}, "children": […]}`, or,
/// for the `McForm` types of engine 1.26.70, `{"component": "minecraft:form.text", "text": …}`:
/// their members stand at the top of the control, beside `component`, and are in [`McMembers`].
///
/// Which of `attribs` and `children` a control may or must write, and which control types may
/// stand below it, is the [`Catalogue`](crate::Catalogue)'s of the engine that reads the file.
/// A control drops the controls below it without recursion, so a tree built in memory may nest
/// without bound; for the same reason its members cannot be moved out of it by a pattern
/// ([`std::mem::take`] them). Only the drop is free of recursion: `Clone`, `PartialEq` and
/// `Debug` are derived and take a stack frame per level, so a tree nested deeper than the
/// stack holds (some ten thousand levels) must not be cloned, compared or printed. A loaded
/// tree is never that deep: the reader's depth limit bounds it.
#[derive(Clone, Debug, PartialEq, Json)]
pub struct Control {
    /// The control type (JSON `component`).
    pub component: Component,
    /// JSON `attribs`: opaque to the client's loader, which checks no key and no type; the
    /// screen reads it when it is shown. `None` when the control writes none.
    pub attribs: Option<Value>,
    /// The controls below (JSON `children`); `None` when the control writes none, which a
    /// control type with a child set may not.
    pub children: Option<Vec<Control>>,
    /// The typed members at the top of an `McForm` control (engine 1.26.70); all absent for any
    /// other control.
    #[schema(flatten)]
    pub mc: McMembers,
}

/// Declares [`McMembers`], each member once: its name is its JSON key, and the members that are
/// written are told from the same list ([`McMembers::written`]).
macro_rules! mc_members {
    ($($(#[$doc:meta])* $member:ident: $ty:ty,)*) => {
        /// The typed members of the `McForm` controls (engine 1.26.70), written at the top of the
        /// control. Which of them a control type binds is the [`Catalogue`](crate::Catalogue)'s
        /// ([`Catalogue::binds_member`](crate::Catalogue::binds_member)). None has a default: an absent
        /// member stays absent, and `checked: false` and `value: ""` stay written.
        #[derive(Clone, Debug, Default, PartialEq, Json)]
        pub struct McMembers {$(
            $(#[$doc])*
            pub $member: Option<$ty>,
        )*}

        impl McMembers {
            /// The JSON names of the members that are written.
            pub(crate) fn written(&self) -> impl Iterator<Item = &'static str> {
                [$((stringify!($member), self.$member.is_some())),*]
                    .into_iter()
                    .filter_map(|(name, written)| written.then_some(name))
            }
        }
    };
}

mc_members! {
    /// JSON `style_id` of `minecraft:form.panel`.
    style_id: String,
    /// JSON `text` of `minecraft:form.text`.
    text: String,
    /// JSON `checked` of `minecraft:primitive_checkbox`.
    checked: bool,
    /// JSON `value` of `minecraft:form.textfield`.
    value: String,
    /// JSON `label` of `minecraft:form.textfield`.
    label: String,
    /// JSON `max_length` of `minecraft:form.textfield`.
    max_length: i32,
}

impl Control {
    /// The controls directly below this one; none when it writes no `children`.
    pub fn children(&self) -> &[Control] {
        self.children.as_deref().unwrap_or_default()
    }

    /// The name an `ExtensionPoint` control declares: its `attribs.name`, when that is a
    /// string. `None` for every other control.
    pub fn extension_point_name(&self) -> Option<&str> {
        if !self.component.is_extension_point() {
            return None;
        }
        let name = self.attribs.as_ref()?.as_object()?.get("name")?;
        name.as_str()
    }
}

bedrock_addon_core::impl_schema_leaf!(Control);
bedrock_addon_core::impl_no_molang!(Control);

/// Drops the controls below without a stack frame per level.
impl Drop for Control {
    fn drop(&mut self) {
        // Every control is taken apart on this one list; a control dropped at the end of a
        // turn of the loop has no control below it left, so its own drop goes no deeper.
        let mut pending = self.children.take().unwrap_or_default();
        while let Some(mut control) = pending.pop() {
            pending.append(&mut control.children.take().unwrap_or_default());
        }
    }
}

/// Every control of `layout` and below, each before the controls below it, in document
/// order; no recursion.
pub(crate) fn controls(layout: &[Control]) -> impl Iterator<Item = &Control> {
    let mut pending: Vec<&Control> = layout.iter().rev().collect();
    std::iter::from_fn(move || {
        let control = pending.pop()?;
        pending.extend(control.children().iter().rev());
        Some(control)
    })
}

impl UiRoot {
    /// The extension points the root declares: the `attribs.name` of every `ExtensionPoint`
    /// control anywhere in its tree, in document order, each name once. An `ExtensionPoint`
    /// without a string `attribs.name` declares nothing.
    pub fn extension_points(&self) -> Vec<&str> {
        let mut seen = HashSet::new();
        controls(&self.layout)
            .filter_map(Control::extension_point_name)
            .filter(|name| seen.insert(*name))
            .collect()
    }
}

impl UiRoot {
    /// The root point every vanilla root is attached at.
    pub const SCREEN: &'static str = "minecraft:screen";

    /// A root named `identifier`, attached at `minecraft:screen`, with `layout` as its
    /// top-level controls.
    pub fn new(identifier: UiRootId, layout: Vec<Control>) -> Self {
        Self {
            description: RootDescription { identifier },
            attribs: RootAttribs {
                root_point: Self::SCREEN.to_owned(),
            },
            layout,
        }
    }
}

impl UiComposition {
    /// A composition named `identifier` with `layout` as its controls and no extension
    /// point.
    pub fn new(identifier: UiCompositionId, layout: Vec<Control>) -> Self {
        Self {
            description: CompositionDescription { identifier },
            attribs: CompositionAttribs::default(),
            layout,
        }
    }
}

impl Control {
    /// A control of type `component` that writes neither `attribs` nor `children`.
    pub fn new(component: Component) -> Self {
        Self {
            component,
            attribs: None,
            children: None,
            mc: McMembers::default(),
        }
    }

    /// A control of type `component` with `children` below it and no `attribs`.
    pub fn with_children(component: Component, children: Vec<Control>) -> Self {
        Self {
            component,
            attribs: None,
            children: Some(children),
            mc: McMembers::default(),
        }
    }
}
