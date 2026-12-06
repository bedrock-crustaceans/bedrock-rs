//! The derived writer's text, byte for byte, against the goldens under `tests/fixtures/golden/`.

use bedrock_form::elements::Element;
use bedrock_form::elements::button::{Button, ButtonImage};
use bedrock_form::elements::dropdown::Dropdown;
use bedrock_form::elements::input::Input;
use bedrock_form::elements::label::Label;
use bedrock_form::elements::slider::Slider;
use bedrock_form::elements::step_slider::StepSlider;
use bedrock_form::elements::toggle::Toggle;
use bedrock_form::forms::Form;
use bedrock_form::forms::custom::CustomForm;
use bedrock_form::forms::modal::ModalForm;
use bedrock_form::forms::simple::SimpleForm;

use crate::common::Backend;

/// The text every backend writes for `form`, which must be one text.
fn ours(form: &Form) -> String {
    let mut texts = Backend::all()
        .into_iter()
        .map(|backend| (backend, backend.write()(form).expect("the form writes")));
    let (_, first) = texts.next().expect("a backend");
    for (backend, text) in texts {
        assert_eq!(text, first, "{backend:?} writes another text");
    }
    first
}

fn button(text: &str, image: Option<ButtonImage>) -> Button {
    Button {
        text: text.to_string(),
        image,
    }
}

fn every_element() -> Vec<Element> {
    vec![
        Element::Dropdown(Dropdown {
            text: "d".into(),
            options: vec!["a".into(), "b".into()],
            default: 1,
        }),
        Element::Input(Input {
            text: "i".into(),
            default: "x".into(),
            placeholder: String::new(),
        }),
        Element::Label(Label { text: "l".into() }),
        Element::Slider(Slider {
            text: "s".into(),
            min: 0.5,
            max: 10.25,
            step_size: 0.1,
            default: 2.5,
        }),
        Element::StepSlider(StepSlider {
            text: "ss".into(),
            options: vec!["a".into()],
            default: -1,
        }),
        Element::Toggle(Toggle {
            text: "t".into(),
            default: false,
        }),
    ]
}

/// A spread of forms: every element, every button image, escapes and non-ASCII text.
fn spread() -> Vec<Form> {
    vec![
        Form::Custom(CustomForm {
            title: "everything".into(),
            elements: every_element(),
        }),
        Form::Custom(CustomForm {
            title: String::new(),
            elements: vec![],
        }),
        Form::Modal(ModalForm {
            title: "m".into(),
            body: "b".into(),
            button1: button(
                "yes",
                Some(ButtonImage::Url("https://example.com/a.png".into())),
            ),
            button2: button("no", Some(ButtonImage::Path("textures/ui/x".into()))),
        }),
        Form::Simple(SimpleForm {
            title: "é\"\\\n\t\u{1}</>😀".into(),
            body: "line\r\nbreak §a".into(),
            buttons: vec![
                button("with", Some(ButtonImage::Path("p".into()))),
                button("without", None),
            ],
        }),
    ]
}

/// Sliders holding the floats whose spelling can differ: whole, tiny, huge, negative zero.
fn floats() -> Form {
    Form::Custom(CustomForm {
        title: "floats".into(),
        elements: [
            0.0,
            -0.0,
            1.0,
            0.1,
            1e-7,
            -1e21,
            1e300,
            f64::MAX,
            f64::MIN_POSITIVE,
            123_456.789,
        ]
        .into_iter()
        .map(|x| {
            Element::Slider(Slider {
                text: "s".into(),
                min: x,
                max: x,
                step_size: x,
                default: x,
            })
        })
        .collect(),
    })
}

fn golden(name: &str) -> String {
    let path = format!(
        "{}/tests/fixtures/golden/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"))
}

#[test]
fn a_spread_of_forms_writes_the_golden_text() {
    for (index, form) in spread().iter().enumerate() {
        assert_eq!(ours(form), golden(&format!("spread_{index}")), "{form:?}");
    }
}

#[test]
fn the_documents_of_the_form_tests_write_the_golden_text() {
    for (name, text) in [
        ("custom", include_str!("../fixtures/documents/custom.json")),
        ("modal", include_str!("../fixtures/documents/modal.json")),
        ("simple", include_str!("../fixtures/documents/simple.json")),
    ] {
        for backend in Backend::all() {
            let form = backend.read()(text).expect("the document reads");
            assert_eq!(
                ours(&form),
                golden(&format!("document_{name}")),
                "{backend:?} {text}"
            );
        }
    }
}

#[test]
fn an_absent_image_is_left_out() {
    let form = Form::Simple(SimpleForm {
        title: "t".into(),
        body: "b".into(),
        buttons: vec![button("x", None)],
    });
    assert_eq!(
        ours(&form),
        r#"{"type":"form","title":"t","content":"b","buttons":[{"text":"x"}]}"#
    );
}

#[test]
fn floats_keep_their_real_form() {
    let text = ours(&floats());
    // A real stays a real, with an exponent where that is shorter.
    assert!(text.contains(r#""min":0.0,"#), "{text}");
    assert!(text.contains(r#""min":1.0,"#), "{text}");
    assert!(text.contains(r#""min":1e-7,"#), "{text}");
    assert_eq!(text, golden("floats"));
}
