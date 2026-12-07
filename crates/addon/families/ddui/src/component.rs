//! The control types of data-driven UI (`ComponentType`) and their JSON names.

use bedrock_addon_core::read::{Expected, Node, Read};
use bedrock_addon_core::schema::{FromJson, Json, Schema};
use bedrock_addon_json::descriptor::Variant;
use bedrock_addon_json::{EncodeError, Value, Writer};

use crate::read;
use crate::{ChildSet, Control};

/// The control types, each declared once: its variant, the struct that says which members it
/// binds, its JSON name, the engines it is read on and, for a control type that engine 1.26.70
/// renamed, the type standing in its place. One row makes the variant of [`Component`], its row
/// of [`NAMES`], the variant of [`Bound`] the reader reads it by, the arm of
/// [`Bound::into_control`] and the pair of [`RENAMED`]. The rows stand in the order of
/// [`Component`]: the reader finds a type's variant by its index.
macro_rules! controls {
    ($(
        $variant:ident($payload:ty) = $name:literal
        $(since $since:literal)?
        $(until $until:literal $(=> $new:ident)?)?
        $(, $about:literal)?
        ;
    )*) => {
        /// The type of a control: the value of its `component` member.
        ///
        /// The set is closed per engine version ([`Catalogue`](super::Catalogue)): a name outside the
        /// catalogue of the engine that reads the document fails the whole file. Names are compared
        /// with case (`"panel"` is no control).
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Json)]
        #[schema(write_with = write_name)]
        #[non_exhaustive]
        #[doc(alias = "ComponentType")]
        #[repr(u8)]
        pub enum Component {$(
            #[doc = concat!(
                "`", $name, "`"
                $(, " (from engine ", $since, ")")?
                $(, " (until engine ", $until, ")" $(, ", renamed [`Component::", stringify!($new), "`]")?)?
                $(, ": ", $about)?
            )]
            $variant,
        )*}

        /// The number of control types.
        const COUNT: usize = [$(stringify!($variant)),*].len();

        /// Every control type with its JSON name: the one table both directions read.
        const NAMES: [(Component, &str); COUNT] = [$((Component::$variant, $name)),*];

        /// The control types engine 1.26.70 renamed, each with the type that stands in its place.
        pub(crate) const RENAMED: &[(Component, Component)] =
            &[$($($((Component::$variant, Component::$new),)?)?)*];

        /// The control types as the reader takes them, in the order of [`Component`] and of the same
        /// names: `component` names the variant ([`read::component`]: the name the catalogue of the
        /// read's engine has, by each variant's `since_engine` and `until_engine`), and the variant's
        /// struct says which members the type binds and which child set its `children` are of.
        #[derive(Debug, Schema)]
        #[schema(
            tag = "component",
            tag_with = read::component,
            after_read = read::extension_point
        )]
        #[repr(u8)]
        pub(crate) enum Bound {$(
            #[schema(rename = $name $(, since_engine = $since)? $(, until_engine = $until)?)]
            $variant($payload),
        )*}

        impl Bound {
            /// The control the variant reads as.
            pub(crate) fn into_control(self) -> Control {
                match self {$(
                    Self::$variant(payload) => payload.control(Component::$variant),
                )*}
            }
        }
    };
}

controls! {
    ExtensionPoint(Leaf) = "ExtensionPoint" until "1.26.70" => MinecraftExtensionPoint, "a named place in a root where compositions are spliced in";
    Panel(Branch<PanelContent>) = "Panel";
    PanelText(Text) = "Panel.Text";
    PanelDecoration(Bare) = "Panel.Decoration";
    PanelSpacing(Bare) = "Panel.Spacing";
    PanelCloseButton(Leaf) = "Panel.CloseButton";
    Context(Branch<RootControl>) = "Context" until "1.26.70" => MinecraftContext, "binds a data path for the controls below it";
    ContextList(Branch<ListContent>) = "Context.List" until "1.26.70" => MinecraftContextList, "repeats its children per element of a bound list";
    ScrollableGridLayout(Branch<ListContent>) = "ScrollableGridLayout" since "1.26.45";
    ContainerFixedGridLayout(Branch<GridContent>) = "Container.FixedGridLayout";
    ContainerItem(Leaf) = "Container.Item" until "1.26.45", "`Container.Slot` stands in its place";
    ContainerSlot(Leaf) = "Container.Slot" since "1.26.45";
    ContainerLayout(Holder<RootControl>) = "Container.Layout";
    ContainerTextField(Leaf) = "Container.TextField" since "1.26.45";
    FormButton(Leaf) = "Form.Button" until "1.26.70" => MinecraftFormButton;
    FormDivider(Divider) = "Form.Divider" until "1.26.70" => MinecraftFormDivider;
    FormDropdown(Leaf) = "Form.Dropdown" until "1.26.70" => MinecraftFormDropdown;
    FormImage(Leaf) = "Form.Image" since "1.26.45" until "1.26.70" => MinecraftFormImage;
    FormScrollView(Branch<PanelContent>) = "Form.ScrollView" until "1.26.70" => MinecraftFormScrollView;
    FormSlider(Leaf) = "Form.Slider" until "1.26.70" => MinecraftFormSlider;
    FormSwitch(Leaf) = "Form.Switch" until "1.26.70" => MinecraftFormSwitch;
    FormTextField(Leaf) = "Form.TextField" until "1.26.70" => MinecraftFormTextField;
    Visibility(Branch<PanelContent>) = "Visibility" until "1.26.70" => MinecraftVisibility, "shows or hides its children";
    FormHorizontalStack(Holder<PanelContent>) = "Form.HorizontalStack" since "1.26.60" until "1.26.70" => MinecraftFormHorizontalStack, "lays its children out in a row";
    FormPanel(Branch<PanelContent>) = "Form.Panel" since "1.26.60" until "1.26.70" => MinecraftFormPanel, "the form's panel, a root control";
    FormText(Text) = "Form.Text" since "1.26.60" until "1.26.70" => MinecraftFormText;
    FormSpacing(Bare) = "Form.Spacing" since "1.26.60" until "1.26.70" => MinecraftFormSpacing;
    FormCloseButton(Text) = "Form.CloseButton" since "1.26.60" until "1.26.70" => MinecraftFormCloseButton;
    MinecraftExtensionPoint(Leaf) = "minecraft:extension_point" since "1.26.70";
    MinecraftContext(Branch<RootControl>) = "minecraft:context" since "1.26.70";
    MinecraftContextList(Branch<ListContent>) = "minecraft:context_list" since "1.26.70";
    MinecraftVisibility(Branch<PanelContent>) = "minecraft:visibility" since "1.26.70";
    MinecraftFormButton(Leaf) = "minecraft:form_button" since "1.26.70";
    MinecraftFormDivider(Divider) = "minecraft:form_divider" since "1.26.70";
    MinecraftFormDropdown(Leaf) = "minecraft:form_dropdown" since "1.26.70";
    MinecraftFormImage(Leaf) = "minecraft:form_image" since "1.26.70";
    MinecraftFormScrollView(Branch<PanelContent>) = "minecraft:form_scroll_view" since "1.26.70";
    MinecraftFormSlider(Leaf) = "minecraft:form_slider" since "1.26.70";
    MinecraftFormSwitch(Leaf) = "minecraft:form_switch" since "1.26.70";
    MinecraftFormTextField(Leaf) = "minecraft:form_textfield" since "1.26.70";
    MinecraftFormHorizontalStack(Holder<PanelContent>) = "minecraft:form_horizontal_stack" since "1.26.70";
    MinecraftFormPanel(Branch<PanelContent>) = "minecraft:form_panel" since "1.26.70";
    MinecraftFormText(Text) = "minecraft:form_text" since "1.26.70";
    MinecraftFormSpacing(Bare) = "minecraft:form_spacing" since "1.26.70";
    MinecraftFormCloseButton(Text) = "minecraft:form_close_button" since "1.26.70";
    McFormCheckbox(McCheckbox) = "minecraft:primitive_checkbox" since "1.26.70", "a checkbox, with `checked` at the top of the control";
    McFormPanel(McPanel) = "minecraft:form.panel" since "1.26.70", "the panel of the `McForm` controls, a root's top-level control only";
    McFormText(McText) = "minecraft:form.text" since "1.26.70", "a text, with `text` at the top of the control";
    McFormSpacing(Bare) = "minecraft:form.spacing" since "1.26.70", "a spacing, which binds no member";
    McFormCloseButton(Bare) = "minecraft:form.close_button" since "1.26.70", "a close button, which binds no member";
    McFormTextField(McTextField) = "minecraft:form.textfield" since "1.26.70", "a text field, with `value`, `label` and `max_length` at the top of the control";
}

impl Component {
    /// Every control type of every engine version, in declaration order.
    pub const ALL: [Component; COUNT] = {
        let mut all = [NAMES[0].0; COUNT];
        let mut index = 0;
        while index < COUNT {
            all[index] = NAMES[index].0;
            index += 1;
        }
        all
    };

    /// The JSON name (`"Form.Button"`).
    pub fn name(self) -> &'static str {
        NAMES[self as usize].1
    }

    /// The control type a JSON name selects; `None` for any other string (`"panel"`
    /// included).
    pub fn from_name(name: &str) -> Option<Self> {
        NAMES
            .iter()
            .find(|(_, known)| *known == name)
            .map(|(component, _)| *component)
    }

    /// Whether the control type is the extension point (`ExtensionPoint` before engine 1.26.70,
    /// `minecraft:extension_point` from it).
    pub fn is_extension_point(self) -> bool {
        matches!(self, Self::ExtensionPoint | Self::MinecraftExtensionPoint)
    }

    /// The control type's bit in a set of control types.
    pub(crate) const fn bit(self) -> u64 {
        1 << (self as u64)
    }
}

/// The JSON name.
/// The control type as its JSON name.
#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "the shape of a `write_with` function"
)]
fn write_name(component: &Component, w: &mut Writer) -> Result<(), EncodeError> {
    w.str(component.name())
}

impl std::fmt::Display for Component {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl Bound {
    /// The variant of `component`, from the enum's descriptor: its variants stand in the order
    /// of [`Component`].
    pub(crate) fn variant(component: Component) -> Option<&'static Variant> {
        use bedrock_addon_json::Described;
        Self::DESCRIPTOR.variants().get(component as usize)
    }
}

/// A type that binds neither `attribs` nor `children`.
#[derive(Debug, PartialEq, Schema)]
pub(crate) struct Bare {}

/// A struct of members at the top of an `McForm` control (no `attribs`), and the way it fills
/// the control's [`McMembers`]: the member names are those of `McMembers`, whose field types
/// they must have.
macro_rules! mc_payloads {
    ($($(#[$doc:meta])* $payload:ident { $($member:ident: $ty:ty),* })*) => {$(
        $(#[$doc])*
        #[derive(Debug, PartialEq, Schema)]
        pub(crate) struct $payload {$(
            #[doc = concat!("JSON `", stringify!($member), "`.")]
            $member: Option<$ty>,
        )*}

        impl Members for $payload {
            fn control(self, component: Component) -> Control {
                let mut control = Control::new(component);
                $(control.mc.$member = self.$member;)*
                control
            }
        }
    )*};
}

mc_payloads! {
    /// `minecraft:primitive_checkbox`: `checked` at the top of the control, no `attribs`.
    McCheckbox { checked: bool }
    /// `minecraft:form.text`: `text` at the top of the control, no `attribs`.
    McText { text: String }
    /// `minecraft:form.textfield`: `value`, `label` and `max_length` at the top of the control,
    /// no `attribs`.
    McTextField { value: String, label: String, max_length: i32 }
}

/// `minecraft:form.panel`: `style_id` at the top of the control and the `children` it must
/// write, of [`McFormContent`]; no `attribs`.
#[derive(Debug, Schema)]
pub(crate) struct McPanel {
    /// JSON `style_id`.
    style_id: Option<String>,
    /// JSON `children` (an empty array is accepted).
    children: McFormContent,
}

/// A type that may write `attribs` and binds no `children`.
#[derive(Debug, PartialEq, Schema)]
pub(crate) struct Leaf {
    /// JSON `attribs`, any JSON.
    #[schema(reads_null, read_with = read::attribs)]
    pub(crate) attribs: Option<Value>,
}

/// A type that must write `attribs` and binds no `children`.
#[derive(Debug, PartialEq, Schema)]
pub(crate) struct Text {
    /// JSON `attribs`, any JSON.
    #[schema(required, reads_null, read_with = read::attribs)]
    attribs: Option<Value>,
}

/// `Form.Divider`: `attribs` from engine 1.26.60 (the vanilla roots write `styleId` there);
/// before it the type binds nothing.
#[derive(Debug, PartialEq, Schema)]
pub(crate) struct Divider {
    /// JSON `attribs`, any JSON.
    #[schema(
        since_engine = "1.26.60",
        reads_null,
        read_with = read::attribs
    )]
    attribs: Option<Value>,
}

/// A type that may write `attribs` and must write `children` of the set `C`.
#[derive(Debug, Schema)]
pub(crate) struct Branch<C> {
    /// JSON `attribs`, any JSON.
    #[schema(reads_null, read_with = read::attribs)]
    attribs: Option<Value>,
    /// JSON `children` (an empty array is accepted).
    children: C,
}

/// A type that binds no `attribs` and must write `children` of the set `C`.
#[derive(Debug, Schema)]
pub(crate) struct Holder<C> {
    /// JSON `children` (an empty array is accepted).
    children: C,
}

/// The `children` of a type with a child set: each set its own type, read by its set.
macro_rules! child_sets {
    ($($set:ident),* $(,)?) => {$(
        #[doc = concat!("The `children` of a type whose child set is [`ChildSet::", stringify!($set), "`].")]
        #[derive(Debug, Json)]
        #[schema(write_with = bedrock_addon_json::refused)]
        pub(crate) struct $set(Vec<Control>);

        impl FromJson for $set {
            const EXPECTED: Option<Expected> = Some(Expected::Array);

            fn from_json(node: &Node<'_>, read: &mut Read<'_>) -> Option<Self> {
                read::children(node, read, ChildSet::$set).map(Self)
            }
        }

        impl From<$set> for Vec<Control> {
            fn from(children: $set) -> Self {
                children.0
            }
        }

        bedrock_addon_core::impl_schema_leaf!($set);
        bedrock_addon_core::impl_no_molang!($set);
    )*};
}

child_sets!(
    RootControl,
    PanelContent,
    ListContent,
    GridContent,
    McFormContent
);

/// What a variant's struct holds, as the members of a control of type `component`.
trait Members {
    fn control(self, component: Component) -> Control;
}

impl Members for Bare {
    fn control(self, component: Component) -> Control {
        Control::new(component)
    }
}

impl Members for Leaf {
    fn control(self, component: Component) -> Control {
        let mut control = Control::new(component);
        control.attribs = self.attribs;
        control
    }
}

impl Members for McPanel {
    fn control(self, component: Component) -> Control {
        let mut control = Control::with_children(component, self.children.into());
        control.mc.style_id = self.style_id;
        control
    }
}

impl Members for Text {
    fn control(self, component: Component) -> Control {
        Leaf {
            attribs: self.attribs,
        }
        .control(component)
    }
}

impl Members for Divider {
    fn control(self, component: Component) -> Control {
        Leaf {
            attribs: self.attribs,
        }
        .control(component)
    }
}

impl<C: Into<Vec<Control>>> Members for Branch<C> {
    fn control(self, component: Component) -> Control {
        let mut control = Control::with_children(component, self.children.into());
        control.attribs = self.attribs;
        control
    }
}

impl<C: Into<Vec<Control>>> Members for Holder<C> {
    fn control(self, component: Component) -> Control {
        Control::with_children(component, self.children.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A renamed control type is read by the same struct as the type that stands in its place: the
    /// rename changes the name and the engines, nothing the control binds.
    #[test]
    fn a_renamed_control_type_binds_what_its_replacement_binds() {
        let payload = |component| {
            let variant = Bound::variant(component).expect("a variant");
            let descriptor = variant.fields.first().expect("a payload").descriptor();
            (descriptor.type_id)()
        };
        for (old, new) in RENAMED {
            assert_eq!(payload(*old), payload(*new), "{old} and {new}");
        }
    }

    /// `Catalogue::rule` finds a control type's variant by its index: the variants must stand in
    /// the order of `Component`, each renamed to the type's JSON name.
    #[test]
    fn the_bound_variants_stand_in_the_order_of_component() {
        let names: Vec<&str> = Component::ALL
            .into_iter()
            .map(|component| Bound::variant(component).map_or("", |variant| variant.name))
            .collect();
        let expected: Vec<&str> = Component::ALL.into_iter().map(Component::name).collect();
        assert_eq!(names, expected);
    }
}
