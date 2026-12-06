use crate::elements::Element;
use crate::error::FormError;
use crate::forms::custom::CustomForm;
use crate::forms::modal::ModalForm;
use crate::forms::simple::SimpleForm;

pub mod custom;
pub mod modal;
pub mod simple;

/// An enum of all possible Forms, including [`Custom`](CustomForm), [`Modal`](ModalForm) and [`Simple`](SimpleForm).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "facet", derive(facet::Facet))]
#[repr(C)]
#[cfg_attr(feature = "serde", serde(tag = "type", deny_unknown_fields))]
#[cfg_attr(feature = "facet", facet(tag = "type", deny_unknown_fields))]
pub enum Form {
    /// [`CustomForm`] represents a form that can be sent to a player,
    /// containing fields that the player may fill out.
    /// All possible fields are in the [`Element`] enum.
    #[cfg_attr(feature = "serde", serde(rename = "custom_form"))]
    #[cfg_attr(feature = "facet", facet(rename = "custom_form"))]
    Custom(CustomForm),
    /// [`ModalForm`] represents a modal form.
    /// These forms consist of a body containing text and two [`Buttons`](crate::elements::button::Button) at the bottom,
    /// usually labeled "Yes" (`gui.yes` for automatic translation) and "No" (`gui.no` for automatic translation)
    /// While the button text can be customized,
    /// unlike a [`SimpleForm`], they cannot include images next to them.
    #[cfg_attr(feature = "serde", serde(rename = "modal"))]
    #[cfg_attr(feature = "facet", facet(rename = "modal"))]
    Modal(ModalForm),
    /// [`SimpleForm`] represents a form consisting of a title,
    /// body, and a set of buttons beneath the body.
    /// These [`Buttons`](crate::elements::button::Button) can optionally include images alongside them.
    #[cfg_attr(feature = "serde", serde(rename = "form"))]
    #[cfg_attr(feature = "facet", facet(rename = "form"))]
    Simple(SimpleForm),
}

impl Form {
    /// Refuses a form holding a float JSON cannot spell, which `serde_json` and `facet-json` would
    /// both write as `null`, a form the client cannot read.
    #[cfg_attr(
        not(any(feature = "serde", feature = "facet")),
        expect(dead_code, reason = "only the JSON backends write a form")
    )]
    pub(crate) fn check_finite(&self) -> Result<(), FormError> {
        let Self::Custom(form) = self else {
            return Ok(());
        };
        let not_finite = form.elements.iter().position(|element| {
            matches!(element, Element::Slider(slider)
                if ![slider.min, slider.max, slider.step_size, slider.default]
                    .iter()
                    .all(|x| x.is_finite()))
        });
        match not_finite {
            Some(element) => Err(FormError::NotFinite { element }),
            None => Ok(()),
        }
    }
}

#[cfg(all(feature = "facet", not(feature = "serde")))]
use crate::facet as json;
// The backend behind the `TryFrom` conversions: serde when its feature is on, facet otherwise.
#[cfg(feature = "serde")]
use crate::serde as json;

/// Reads a form with `serde_json`, or with `facet-json` when only the `facet` feature is on.
#[cfg(any(feature = "serde", feature = "facet"))]
impl TryFrom<&str> for Form {
    type Error = FormError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        json::from_str(value)
    }
}

/// Reads a form with `serde_json`, or with `facet-json` when only the `facet` feature is on.
#[cfg(any(feature = "serde", feature = "facet"))]
impl TryFrom<String> for Form {
    type Error = FormError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::try_from(value.as_str())
    }
}

/// Writes a form with `serde_json`, or with `facet-json` when only the `facet` feature is on.
#[cfg(any(feature = "serde", feature = "facet"))]
impl TryFrom<Form> for String {
    type Error = FormError;

    fn try_from(value: Form) -> Result<Self, Self::Error> {
        json::to_string(&value)
    }
}

#[cfg(all(test, any(feature = "serde", feature = "facet")))]
mod tests {
    use crate::elements::Element;
    use crate::elements::button::{Button, ButtonImage};
    use crate::elements::dropdown::Dropdown;
    use crate::elements::slider::Slider;
    use crate::elements::toggle::Toggle;
    use crate::error::FormError;
    use crate::forms::Form;
    use crate::forms::custom::CustomForm;
    use crate::forms::modal::ModalForm;
    use crate::forms::simple::SimpleForm;

    type Read = fn(&str) -> Result<Form, FormError>;
    type Write = fn(&Form) -> Result<String, FormError>;

    /// The name, read and write of every backend this build has.
    fn backends() -> Vec<(&'static str, Read, Write)> {
        vec![
            #[cfg(feature = "serde")]
            ("serde", crate::serde::from_str, crate::serde::to_string),
            #[cfg(feature = "facet")]
            ("facet", crate::facet::from_str, crate::facet::to_string),
        ]
    }

    /// Requires every backend to read `json` as `form`.
    fn every_backend_reads(json: &str, form: &Form) {
        for (name, read, _) in backends() {
            assert_eq!(&read(json).unwrap(), form, "{name}");
        }
    }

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

        every_backend_reads(json, &form);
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

        every_backend_reads(json, &form);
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

        every_backend_reads(json, &form);
    }

    #[test]
    fn documents_read_back_unchanged_from_what_they_write() {
        for (name, read, write) in backends() {
            for text in [
                include_str!("../../tests/fixtures/documents/custom.json"),
                include_str!("../../tests/fixtures/documents/modal.json"),
                include_str!("../../tests/fixtures/documents/simple.json"),
            ] {
                let form = read(text).unwrap();
                let written = write(&form).unwrap();
                assert_eq!(read(&written).unwrap(), form, "{name}");
            }
        }
    }

    #[test]
    fn a_slider_that_is_not_finite_is_not_written() {
        let slider = |min| Slider {
            text: String::new(),
            min,
            max: 1.0,
            step_size: 1.0,
            default: 0.0,
        };
        let form = Form::Custom(CustomForm {
            title: String::new(),
            elements: vec![
                Element::Slider(slider(0.0)),
                Element::Slider(slider(f64::INFINITY)),
            ],
        });
        for (name, _, write) in backends() {
            assert!(
                matches!(write(&form), Err(FormError::NotFinite { element: 1 })),
                "{name}"
            );
        }
    }

    #[cfg(feature = "serde")]
    #[test]
    fn try_from_reads_with_serde_when_its_feature_is_on() {
        assert!(matches!(Form::try_from("{"), Err(FormError::Serde(_))));
    }

    #[cfg(all(feature = "facet", not(feature = "serde")))]
    #[test]
    fn try_from_reads_with_facet_when_serde_is_off() {
        assert!(matches!(Form::try_from("{"), Err(FormError::FacetRead(_))));
    }

    #[test]
    fn try_from_writes_what_the_backend_reads_back() {
        let form = Form::Custom(CustomForm {
            title: "t".into(),
            elements: vec![Element::Toggle(Toggle {
                text: "x".into(),
                default: true,
            })],
        });
        let written = String::try_from(form.clone()).unwrap();
        assert_eq!(Form::try_from(written).unwrap(), form);
    }
}
