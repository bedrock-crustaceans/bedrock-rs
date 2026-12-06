use crate::error::FormError;
use crate::forms::custom::CustomForm;
use crate::forms::modal::ModalForm;
use crate::forms::simple::SimpleForm;
use crate::read::{self, FromValue, try_from_value};
use bedrock_addon_json::{Json, JsonPath, Value, WriteStyle, Writing, from_str, to_text_with};

pub mod custom;
pub mod modal;
pub mod simple;

/// An enum of all possible Forms, including [`Custom`](CustomForm), [`Modal`](ModalForm) and [`Simple`](SimpleForm).
#[derive(Debug, Clone, PartialEq, Json)]
#[repr(C)]
#[schema(tag = "type")]
pub enum Form {
    /// [`CustomForm`] represents a form that can be sent to a player,
    /// containing fields that the player may fill out.
    /// All possible fields are in the [`Element`] enum.
    #[schema(rename = "custom_form")]
    Custom(CustomForm),
    /// [`ModalForm`] represents a modal form.
    /// These forms consist of a body containing text and two [`Buttons`](Button) at the bottom,
    /// usually labeled "Yes" (`gui.yes` for automatic translation) and "No" (`gui.no` for automatic translation)
    /// While the button text can be customized,
    /// unlike a [`SimpleForm`](crate::forms::SimpleForm), they cannot include images next to them.
    #[schema(rename = "modal")]
    Modal(ModalForm),
    /// [`SimpleForm`] represents a form consisting of a title,
    /// body, and a set of buttons beneath the body.
    /// These [`Buttons`](Button) can optionally include images alongside them.
    #[schema(rename = "form")]
    Simple(SimpleForm),
}

impl FromValue for Form {
    fn from_value(value: &Value, at: &JsonPath) -> Result<Self, FormError> {
        let object = read::as_object(value, at)?;
        match read::tag(object, at, &["custom_form", "modal", "form"])? {
            "custom_form" => read::variant(object, at).map(Self::Custom),
            "modal" => read::variant(object, at).map(Self::Modal),
            _ => read::variant(object, at).map(Self::Simple),
        }
    }
}

try_from_value!(Form);

impl TryFrom<String> for Form {
    type Error = FormError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::try_from(value.as_str())
    }
}

impl TryFrom<&str> for Form {
    type Error = FormError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::try_from(&from_str(value)?)
    }
}

impl TryFrom<Form> for String {
    type Error = FormError;

    fn try_from(value: Form) -> Result<Self, Self::Error> {
        Ok(to_text_with(&value, WriteStyle::COMPACT, Writing::REAL)?)
    }
}

#[cfg(test)]
mod test {
    use crate::elems::Element;
    use crate::elems::button::{Button, ButtonImage};
    use crate::elems::dropdown::Dropdown;
    use crate::elems::slider::Slider;
    use crate::elems::toggle::Toggle;
    use crate::error::FormError;
    use crate::forms::Form;
    use crate::forms::custom::CustomForm;
    use crate::forms::modal::ModalForm;
    use crate::forms::simple::SimpleForm;
    use bedrock_addon_json::JsonType;

    #[test]
    fn custom_form_matches_its_json_document() {
        let json = r#"
        {
            "type": "custom_form",
            "title": "Title of this custom form",
            "content": [
                {
                    "type": "toggle",
                    "text": "A toggle",
                    "default": true
                },
                {
                    "type": "dropdown",
                    "text": "Dropdown, choose ur character",
                    "default": 2,
                    "options": [":3", ":p", ":<", ":D", ":/"]
                }
            ]
        }
        "#;

        let form = Form::Custom(CustomForm {
            title: "Title of this custom form".to_string(),
            elements: vec![
                Element::Toggle(Toggle {
                    text: "A toggle".to_string(),
                    default: true,
                }),
                Element::Dropdown(Dropdown {
                    text: "Dropdown, choose ur character".to_string(),
                    options: vec![
                        ":3".to_string(),
                        ":p".to_string(),
                        ":<".to_string(),
                        ":D".to_string(),
                        ":/".to_string(),
                    ],
                    default: 2,
                }),
            ],
        });

        assert_eq!(Form::try_from(json).unwrap(), form);
    }

    #[test]
    fn modal_form_matches_its_json_document() {
        let json = r#"
        {
            "type": "modal",
            "title": "Title of this modal form",
            "content": "Body of this modal form",
            "button1": {
                "text": "Ferris is happy!",
                "image": {
                    "type": "url",
                    "data": "https://rustacean.net/assets/rustacean-flat-happy.png"
                }
            },
            "button2": {
                "text": "Ferris is gesturing... but where?"
            }
        }
        "#;

        let form = Form::Modal(ModalForm {
            title: "Title of this modal form".to_string(),
            body: "Body of this modal form".to_string(),
            button1: Button {
                text: "Ferris is happy!".to_string(),
                image: Some(ButtonImage::Url(
                    "https://rustacean.net/assets/rustacean-flat-happy.png".to_string(),
                )),
            },
            button2: Button {
                text: "Ferris is gesturing... but where?".to_string(),
                image: None,
            },
        });

        assert_eq!(Form::try_from(json).unwrap(), form);
    }

    #[test]
    fn simple_form_matches_its_json_document() {
        let json = r#"
        {
            "type": "form",
            "title": "Title of this simple form",
            "content": "Body of this simple form",
            "buttons": [
                {
                    "text": "Ferris is happy!",
                    "image": {
                        "type": "url",
                        "data": "https://rustacean.net/assets/rustacean-flat-happy.png"
                    }
                },
                {
                    "text": "Ferris is extra cute!!!",
                    "image": {
                        "type": "path",
                        "data": "some/special/path"
                    }
                },
                {
                    "text": "Ferris is gone..."
                }
            ]
        }
        "#;

        let form = Form::Simple(SimpleForm {
            title: "Title of this simple form".to_string(),
            body: "Body of this simple form".to_string(),
            buttons: vec![
                Button {
                    text: "Ferris is happy!".to_string(),
                    image: Some(ButtonImage::Url(
                        "https://rustacean.net/assets/rustacean-flat-happy.png".to_string(),
                    )),
                },
                Button {
                    text: "Ferris is extra cute!!!".to_string(),
                    image: Some(ButtonImage::Path("some/special/path".to_string())),
                },
                Button {
                    text: "Ferris is gone...".to_string(),
                    image: None,
                },
            ],
        });

        assert_eq!(Form::try_from(json).unwrap(), form);
    }

    #[test]
    fn documents_read_back_unchanged_from_what_they_write() {
        for text in [
            include_str!("../../tests/fixtures/documents/custom.json"),
            include_str!("../../tests/fixtures/documents/modal.json"),
            include_str!("../../tests/fixtures/documents/simple.json"),
        ] {
            let form = Form::try_from(text).unwrap();
            let written = String::try_from(form.clone()).unwrap();
            assert_eq!(Form::try_from(written.as_str()).unwrap(), form);
        }
    }

    #[test]
    fn a_wrong_type_names_the_member() {
        let error = Form::try_from(
            r#"{"type":"form","title":"t","content":"b","buttons":[{"text":"a"},{"text":7}]}"#,
        )
        .unwrap_err();
        let FormError::WrongType { at, found, .. } = error else {
            panic!("expected a wrong type, got {error:?}");
        };
        assert_eq!(at.to_string(), "buttons/1/text");
        assert_eq!(found, JsonType::Number);
    }

    #[test]
    fn invalid_json_reports_a_syntax_error() {
        assert!(matches!(Form::try_from("{"), Err(FormError::Syntax(_))));
    }
    #[test]
    fn missing_content_reports_the_missing_member() {
        assert!(matches!(
            Form::try_from(r#"{"type":"modal","title":"t"}"#),
            Err(FormError::MissingMember { key: "content", .. })
        ));
    }
    #[test]
    fn unknown_form_type_reports_the_unknown_variant() {
        assert!(matches!(
            Form::try_from(r#"{"type":"menu"}"#),
            Err(FormError::UnknownVariant { .. })
        ));
    }
    #[test]
    fn unknown_form_member_is_refused() {
        assert!(matches!(
            Form::try_from(r#"{"type":"form","title":"t","content":"b","buttons":[],"x":1}"#),
            Err(FormError::UnknownMember { .. })
        ));
    }
    #[test]
    fn fractional_dropdown_default_is_refused() {
        assert!(matches!(
            Form::try_from(
                r#"{"type":"custom_form","title":"t","content":[{"type":"dropdown","text":"d","options":[],"default":0.5}]}"#
            ),
            Err(FormError::NotAnI32 { .. })
        ));
    }

    #[test]
    fn a_form_that_is_not_finite_is_not_written() {
        let form = Form::Custom(CustomForm {
            title: String::new(),
            elements: vec![Element::Slider(Slider {
                text: String::new(),
                min: f64::NAN,
                max: 1.0,
                step_size: 1.0,
                default: 0.0,
            })],
        });
        assert!(matches!(String::try_from(form), Err(FormError::Write(_))));
    }
}
