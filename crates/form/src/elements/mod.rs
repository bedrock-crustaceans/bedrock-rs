use crate::elements::dropdown::Dropdown;
use crate::elements::input::Input;
use crate::elements::label::Label;
use crate::elements::slider::Slider;
use crate::elements::step_slider::StepSlider;
use crate::elements::toggle::Toggle;

pub mod button;
pub mod dropdown;
pub mod input;
pub mod label;
pub mod slider;
pub mod step_slider;
pub mod toggle;

/// An enum of all possible [`Elements`](Element) for a [`CustomForm`](crate::forms::custom::CustomForm).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "facet", derive(facet::Facet))]
#[repr(u8)]
#[cfg_attr(
    feature = "serde",
    serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)
)]
#[cfg_attr(
    feature = "facet",
    facet(tag = "type", rename_all = "snake_case", deny_unknown_fields)
)]
pub enum Element {
    Dropdown(Dropdown),
    Input(Input),
    Label(Label),
    Slider(Slider),
    StepSlider(StepSlider),
    Toggle(Toggle),
}
