//! The control catalogue: which control types an engine version knows, which members each
//! binds and which types may stand below which. What a type is and binds is the control
//! types' tagged enum's (`component::Bound`: its variants' engines and structs), read here
//! from its descriptor; which types a child set holds on each engine is this file's table.

use super::Component;
use super::component::{Bound, RENAMED};
use bedrock_addon_core::schema::Facts;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::version::known;
use bedrock_addon_json::descriptor::{Descriptor, Kind, Presence};

/// The control catalogue of an engine version: the closed set of control types, the members
/// each binds and its child set.
///
/// The catalogue changes with the engine while the documents stay at `format_version`
/// 1.21.130: the same file loads on one client and is skipped by another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Catalogue {
    /// Engine 1.26.20: 19 control types.
    V1_26_20,
    /// Engine 1.26.45: 22 control types. `Container.Slot` stands where `Container.Item` stood;
    /// `Container.TextField`, `Form.Image` and `ScrollableGridLayout` are new.
    V1_26_45,
    /// Engine 1.26.60: 27 control types. `Form.HorizontalStack`, `Form.Panel`, `Form.Text`,
    /// `Form.Spacing` and `Form.CloseButton` are new; `Form.Panel` is a root control, and
    /// `ExtensionPoint` may stand below `Context.List` and `ScrollableGridLayout`.
    V1_26_60,
    /// Engine 1.26.70: 33 control types. The root and composition `layout` is the array of
    /// controls itself (the `{"markup": [...]}` wrapper is gone, without an alias), and 17 control
    /// types are renamed to `minecraft:` snake-case names, the old names bound nowhere; six `McForm`
    /// controls are new, with typed members at the top of the control.
    V1_26_70,
}

/// The engine version of [`Catalogue::V1_26_45`].
const V1_26_45: FormatVersion = FormatVersion::new(1, 26, 45);
/// The engine version of [`Catalogue::V1_26_60`].
const V1_26_60: FormatVersion = known::V1_26_60;
/// The engine version of [`Catalogue::V1_26_70`].
const V1_26_70: FormatVersion = known::V1_26_70;

/// Whether a control type binds a member, and whether it must be written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Binding {
    /// The type does not bind the member: writing it is an unknown member, which fails the
    /// file.
    Unbound,
    /// The member may be written.
    Optional,
    /// The member must be written.
    Required,
}

/// What a catalogue says about one control type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct ControlRule {
    /// The `attribs` member.
    pub attribs: Binding,
    /// The set its `children` are of; `None` for a type that binds no `children`. A type with
    /// a child set must write `children` (an empty array is accepted).
    pub children: Option<ChildSet>,
}

/// The control types that may stand in one place: the alternatives of the member's variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ChildSet {
    /// The children of `Context` and `Container.Layout`, and a root's `layout.markup` before
    /// engine 1.26.70 (see [`ChildSet::RootLayout`]).
    RootControl,
    /// A root's top-level `layout`: [`ChildSet::RootControl`] and, from engine 1.26.70, the
    /// `McForm` panel (`minecraft:form.panel`), which stands nowhere else.
    RootLayout,
    /// The children of `minecraft:form.panel` (engine 1.26.70): the five `McForm` leaves.
    McFormContent,
    /// The children of `Panel`, `Form.ScrollView`, `Visibility`, `Form.Panel` and
    /// `Form.HorizontalStack`, and a composition's `layout` (`layout.markup` before engine 1.26.70).
    PanelContent,
    /// The children of `Context.List` and `ScrollableGridLayout`.
    ListContent,
    /// The children of `Container.FixedGridLayout`.
    GridContent,
}

impl ChildSet {
    /// The set whose `children` type the reader reads `shape` as.
    fn of(descriptor: &Descriptor) -> Option<Self> {
        use super::component::{
            GridContent, ListContent, McFormContent, PanelContent, RootControl,
        };
        if descriptor.is::<RootControl>() {
            Some(Self::RootControl)
        } else if descriptor.is::<PanelContent>() {
            Some(Self::PanelContent)
        } else if descriptor.is::<ListContent>() {
            Some(Self::ListContent)
        } else if descriptor.is::<GridContent>() {
            Some(Self::GridContent)
        } else if descriptor.is::<McFormContent>() {
            Some(Self::McFormContent)
        } else {
            None
        }
    }
}

use Component as C;

/// The bits of `components`.
const fn bits(components: &[Component]) -> u64 {
    let mut set = 0;
    let mut index = 0;
    while index < components.len() {
        set |= components[index].bit();
        index += 1;
    }
    set
}

/// The root controls up to 1.26.45.
const ROOT_CONTROL_1_26_20: u64 = bits(&[C::ContainerLayout, C::Context, C::Panel]);

/// 4: `Form.Panel` joins the three, as an alternative of `layout.markup`.
const ROOT_CONTROL_1_26_60: u64 = ROOT_CONTROL_1_26_20 | C::FormPanel.bit();

/// The 15 alternatives of 1.26.20 below a panel.
const PANEL_CONTENT_1_26_20: u64 = bits(&[
    C::ContainerFixedGridLayout,
    C::ExtensionPoint,
    C::FormButton,
    C::FormDivider,
    C::FormDropdown,
    C::FormScrollView,
    C::FormSlider,
    C::FormSwitch,
    C::FormTextField,
    C::PanelCloseButton,
    C::PanelDecoration,
    C::PanelSpacing,
    C::ContextList,
    C::PanelText,
    C::Visibility,
]);

/// The 14 alternatives of 1.26.20 below a list.
const LIST_CONTENT_1_26_20: u64 = bits(&[
    C::ContainerItem,
    C::ContainerFixedGridLayout,
    C::FormButton,
    C::FormDivider,
    C::FormDropdown,
    C::FormScrollView,
    C::FormSlider,
    C::FormSwitch,
    C::FormTextField,
    C::PanelDecoration,
    C::PanelSpacing,
    C::ContextList,
    C::PanelText,
    C::Visibility,
]);

const GRID_CONTENT_1_26_20: u64 = bits(&[C::ContainerItem, C::ContextList]);

/// 18: the 15 of 1.26.20 and the three new types.
const PANEL_CONTENT_1_26_45: u64 =
    PANEL_CONTENT_1_26_20 | bits(&[C::ContainerTextField, C::FormImage, C::ScrollableGridLayout]);

/// 17: `Container.Slot` for `Container.Item`, and the three new types.
const LIST_CONTENT_1_26_45: u64 = (LIST_CONTENT_1_26_20 & !C::ContainerItem.bit())
    | bits(&[
        C::ContainerSlot,
        C::ContainerTextField,
        C::FormImage,
        C::ScrollableGridLayout,
    ]);

/// The alternatives below `Container.FixedGridLayout` from 1.26.45: `Container.Item` is replaced
/// by `Container.Slot`.
const GRID_CONTENT_1_26_45: u64 = bits(&[C::ContainerSlot, C::ContextList]);

/// The four types of 1.26.60 that stand in panels and lists (not `Form.Panel`).
const FORM_CONTENT_1_26_60: u64 = bits(&[
    C::FormCloseButton,
    C::FormSpacing,
    C::FormText,
    C::FormHorizontalStack,
]);

/// 22: the 18 of 1.26.45 and four of the five new types.
const PANEL_CONTENT_1_26_60: u64 = PANEL_CONTENT_1_26_45 | FORM_CONTENT_1_26_60;

/// 22: the 17 of 1.26.45, the same four and `ExtensionPoint`, which from 1.26.60 may stand
/// below `Context.List` and `ScrollableGridLayout`.
const LIST_CONTENT_1_26_60: u64 =
    LIST_CONTENT_1_26_45 | FORM_CONTENT_1_26_60 | C::ExtensionPoint.bit();

/// `set` with each renamed control type replaced by its 1.26.70 name.
const fn renamed(set: u64) -> u64 {
    let mut renamed = set;
    let mut index = 0;
    while index < RENAMED.len() {
        let (old, new) = RENAMED[index];
        if set & old.bit() != 0 {
            renamed = (renamed & !old.bit()) | new.bit();
        }
        index += 1;
    }
    renamed
}

/// The 1.26.60 sets under the names of 1.26.70.
const ROOT_CONTROL_1_26_70: u64 = renamed(ROOT_CONTROL_1_26_60);
const PANEL_CONTENT_1_26_70: u64 = renamed(PANEL_CONTENT_1_26_60);
const LIST_CONTENT_1_26_70: u64 = renamed(LIST_CONTENT_1_26_60);
const GRID_CONTENT_1_26_70: u64 = renamed(GRID_CONTENT_1_26_45);

/// The root's top-level `layout` of 1.26.70: the root controls and the `McForm` panel.
const ROOT_LAYOUT_1_26_70: u64 = ROOT_CONTROL_1_26_70 | C::McFormPanel.bit();

/// The children of `minecraft:form.panel`.
const MC_FORM_CONTENT_1_26_70: u64 = bits(&[
    C::McFormCheckbox,
    C::McFormText,
    C::McFormSpacing,
    C::McFormCloseButton,
    C::McFormTextField,
]);

impl Catalogue {
    /// Every catalogue, oldest first.
    pub const ALL: [Catalogue; 4] = [
        Self::V1_26_20,
        Self::V1_26_45,
        Self::V1_26_60,
        Self::V1_26_70,
    ];

    /// The newest catalogue: the one the writer writes for.
    pub const LATEST: Catalogue = Self::V1_26_70;

    /// The catalogue an engine of version `engine` reads documents with: 1.26.70's from
    /// 1.26.70, 1.26.60's from 1.26.60, 1.26.45's from 1.26.45, 1.26.20's below it (the
    /// versions between at which the catalogue changed are not known).
    pub fn for_engine(engine: FormatVersion) -> Self {
        if engine >= V1_26_70 {
            Self::V1_26_70
        } else if engine >= V1_26_60 {
            Self::V1_26_60
        } else if engine >= V1_26_45 {
            Self::V1_26_45
        } else {
            Self::V1_26_20
        }
    }

    /// The engine version the catalogue is of.
    pub fn engine(self) -> FormatVersion {
        match self {
            Self::V1_26_20 => known::V1_26_20,
            Self::V1_26_45 => V1_26_45,
            Self::V1_26_60 => V1_26_60,
            Self::V1_26_70 => V1_26_70,
        }
    }

    /// What the catalogue says about `component`; `None` when it has no such control type.
    /// Read from the control types' tagged enum the reader reads by: the variant's engines,
    /// whether its struct has `attribs` (on this engine, and `required`) and of which
    /// child set its `children` are.
    pub fn rule(self, component: Component) -> Option<ControlRule> {
        let variant = Bound::variant(component)?;
        let engine = self.engine();
        if !Facts::of(variant.ext).engines.holds(Some(engine)) {
            return None;
        }
        let payload = variant.fields.first()?.descriptor();
        if !matches!(payload.kind, Kind::Struct(_)) {
            return None;
        }
        let member = |name: &str| {
            payload
                .fields()
                .iter()
                .find(|field| field.rust_name == name)
        };
        let attribs = match member("attribs") {
            Some(field) if Facts::of(field.ext).engines.holds(Some(engine)) => {
                if field.presence == Presence::Required {
                    Binding::Required
                } else {
                    Binding::Optional
                }
            }
            _ => Binding::Unbound,
        };
        let children = member("children").and_then(|field| ChildSet::of(field.descriptor()));
        Some(ControlRule { attribs, children })
    }

    /// Whether a control of type `component` binds the typed top-level member `member`
    /// ([`McMembers`](crate::McMembers)) on this engine; `false` when the catalogue lacks the
    /// control type.
    pub fn binds_member(self, component: Component, member: &str) -> bool {
        let Some(variant) = Bound::variant(component) else {
            return false;
        };
        let engine = self.engine();
        if !Facts::of(variant.ext).engines.holds(Some(engine)) {
            return false;
        }
        let Some(payload) = variant
            .fields
            .first()
            .map(bedrock_addon_json::descriptor::Field::descriptor)
        else {
            return false;
        };
        payload.fields().iter().any(|field| {
            field.rust_name == member && Facts::of(field.ext).engines.holds(Some(engine))
        })
    }

    /// Whether the catalogue has the control type.
    pub fn has(self, component: Component) -> bool {
        self.rule(component).is_some()
    }

    /// The control types of `set`, as bits.
    const fn set(self, set: ChildSet) -> u64 {
        match (self, set) {
            (Self::V1_26_70, ChildSet::RootLayout) => ROOT_LAYOUT_1_26_70,
            (Self::V1_26_70, ChildSet::McFormContent) => MC_FORM_CONTENT_1_26_70,
            // Before 1.26.70 the top-level layout is the root controls, and there is no `McForm`.
            (_, ChildSet::McFormContent) => 0,
            (_, ChildSet::RootLayout) => self.set(ChildSet::RootControl),
            (Self::V1_26_20 | Self::V1_26_45, ChildSet::RootControl) => ROOT_CONTROL_1_26_20,
            (Self::V1_26_60, ChildSet::RootControl) => ROOT_CONTROL_1_26_60,
            (Self::V1_26_70, ChildSet::RootControl) => ROOT_CONTROL_1_26_70,
            (Self::V1_26_20, ChildSet::PanelContent) => PANEL_CONTENT_1_26_20,
            (Self::V1_26_20, ChildSet::ListContent) => LIST_CONTENT_1_26_20,
            (Self::V1_26_20, ChildSet::GridContent) => GRID_CONTENT_1_26_20,
            (Self::V1_26_45, ChildSet::PanelContent) => PANEL_CONTENT_1_26_45,
            (Self::V1_26_45, ChildSet::ListContent) => LIST_CONTENT_1_26_45,
            (Self::V1_26_45 | Self::V1_26_60, ChildSet::GridContent) => GRID_CONTENT_1_26_45,
            (Self::V1_26_70, ChildSet::GridContent) => GRID_CONTENT_1_26_70,
            (Self::V1_26_60, ChildSet::PanelContent) => PANEL_CONTENT_1_26_60,
            (Self::V1_26_70, ChildSet::PanelContent) => PANEL_CONTENT_1_26_70,
            (Self::V1_26_60, ChildSet::ListContent) => LIST_CONTENT_1_26_60,
            (Self::V1_26_70, ChildSet::ListContent) => LIST_CONTENT_1_26_70,
        }
    }

    /// Whether `component` may stand where `set` is expected.
    pub fn allows(self, set: ChildSet, component: Component) -> bool {
        self.set(set) & component.bit() != 0
    }

    /// The control types of `set`, in declaration order of [`Component`].
    pub fn members(self, set: ChildSet) -> impl Iterator<Item = Component> {
        Component::ALL
            .into_iter()
            .filter(move |component| self.allows(set, *component))
    }

    /// The first catalogue after this one that has `component`, when this one lacks it.
    pub(crate) fn later_with(self, component: Component) -> Option<Catalogue> {
        Self::ALL
            .into_iter()
            .find(|other| *other > self && other.has(component))
    }

    /// The last catalogue before this one that has `component`, when this one lacks it.
    pub(crate) fn earlier_with(self, component: Component) -> Option<Catalogue> {
        Self::ALL
            .into_iter()
            .rev()
            .find(|other| *other < self && other.has(component))
    }
}
