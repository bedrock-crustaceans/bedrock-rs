use crate::elems::dropdown::Dropdown;
use crate::elems::input::Input;
use crate::elems::label::Label;
use crate::elems::slider::Slider;
use crate::elems::step_slider::StepSlider;
use crate::elems::toggle::Toggle;
use crate::error::FormError;
use crate::read::{self, FromValue, try_from_value};
use bedrock_addon_json::{Json, JsonPath, Value};

pub mod button;
pub mod dropdown;
pub mod input;
pub mod label;
pub mod slider;
pub mod step_slider;
pub mod toggle;

/// An enum of all possible [`Elements`](Element) for a [`CustomForm`](crate::forms::custom::CustomForm).
#[derive(Debug, Clone, PartialEq, Json)]
#[repr(u8)]
#[schema(tag = "type", rename_all = "snake_case")]
pub enum Element {
    Dropdown(Dropdown),
    Input(Input),
    Label(Label),
    Slider(Slider),
    StepSlider(StepSlider),
    Toggle(Toggle),
}

impl FromValue for Element {
    fn from_value(value: &Value, at: &JsonPath) -> Result<Self, FormError> {
        let object = read::as_object(value, at)?;
        match read::tag(
            object,
            at,
            &[
                "dropdown",
                "input",
                "label",
                "slider",
                "step_slider",
                "toggle",
            ],
        )? {
            "dropdown" => read::variant(object, at).map(Self::Dropdown),
            "input" => read::variant(object, at).map(Self::Input),
            "label" => read::variant(object, at).map(Self::Label),
            "slider" => read::variant(object, at).map(Self::Slider),
            "step_slider" => read::variant(object, at).map(Self::StepSlider),
            _ => read::variant(object, at).map(Self::Toggle),
        }
    }
}

try_from_value!(Element);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elems::button::ButtonImage;
    use crate::elems::toggle::Toggle as ToggleElem;
    use bedrock_addon_json::from_str;

    #[test]
    fn deserializes_internally_tagged_toggle_element() {
        let json = r#"{"type":"toggle","text":"A toggle","default":true}"#;
        let element = Element::try_from(&from_str(json).unwrap()).unwrap();
        assert_eq!(
            element,
            Element::Toggle(ToggleElem {
                text: "A toggle".to_string(),
                default: true,
            })
        );
    }

    #[test]
    fn deserializes_adjacently_tagged_button_image() {
        let json = r#"{"type":"url","data":"x"}"#;
        let image = ButtonImage::try_from(&from_str(json).unwrap()).unwrap();
        assert_eq!(image, ButtonImage::Url("x".to_string()));
    }

    #[test]
    fn button_deserializes_with_missing_image_field() {
        use crate::elems::button::Button;

        let json = r#"{"text":"Click me"}"#;
        let button = Button::try_from(&from_str(json).unwrap()).unwrap();
        assert_eq!(
            button,
            Button {
                text: "Click me".to_string(),
                image: None,
            }
        );
    }
}
