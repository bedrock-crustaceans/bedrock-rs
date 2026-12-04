//! Writing an atomic client entity back: round trips, what write-back keeps and never
//! invents, and a value built by hand.

use bedrock_addon_core::document::{Content, Placed};
use bedrock_addon_family_entity_client_atomic::{AabbDimensions, Components, EntityClientAtomic};

use crate::common::*;

mod seeded;

/// Every document the reading tests read loads again from what it writes, to an equal value.
#[test]
fn every_document_read_round_trips() {
    for text in [
        box_of_1_by_2(),
        avoidance_with_defaults(),
        avoidance_with_every_member(),
        empty_clipping(),
        clipping_with_one_boundary_member(),
        fixture("wisp_with_the_three_components.json"),
        partial_scripts(),
    ] {
        let document = loaded(atomic(&text, &cx()));
        round_trip(&document, |text| atomic(text, &cx()));
    }
}

/// The members with a presence of their own keep their empty forms.
#[test]
fn the_full_document_writes_back_what_it_read() {
    let text = fixture("wisp_with_every_member.json");
    let document = loaded(atomic(&text, &cx()));
    let written = round_trip(&document, |text| atomic(text, &cx()));
    let json = |text: &str| bedrock_addon_json::from_str_jsonc(text).unwrap();
    assert_eq!(json(&written), json(&text));
}

/// Written back as written: no member is invented.
#[test]
fn a_partial_scripts_object_is_written_without_invented_members() {
    let document = loaded(atomic(&partial_scripts(), &cx()));
    let written = round_trip(&document, |text| atomic(text, &cx()));
    assert!(!written.contains("initialize"), "{written}");
}

#[test]
fn a_default_anchor_switch_cooldown_is_not_written() {
    let document = loaded(atomic(&avoidance_with_defaults(), &cx()));
    let written = round_trip(&document, |text| atomic(text, &cx()));
    assert!(!written.contains("anchor_switch_cooldown"), "{written}");
}

#[test]
fn an_empty_companion_block_clipping_is_written_empty() {
    let document = loaded(atomic(&empty_clipping(), &cx()));
    let written = round_trip(&document, |text| atomic(text, &cx()));
    assert!(
        written.contains(r#""minecraft:companion_block_clipping": {}"#),
        "{written}"
    );
}

/// A wisp built by hand with a box.
fn built_wisp() -> EntityClientAtomic {
    EntityClientAtomic {
        components: Some(Components {
            aabb_dimensions: Some(AabbDimensions::new(0.5, 1.0)),
            ..Components::default()
        }),
        ..EntityClientAtomic::new(id("demo:wisp"))
    }
}

#[test]
fn a_built_entity_writes_a_beta_document_at_its_default_path() {
    assert_eq!(
        built_wisp().default_path().as_str(),
        "atomic_client_entities/demo/wisp.json"
    );
}

#[test]
fn a_built_entity_writes_a_beta_document_that_reads_back_as_itself() {
    let wisp = built_wisp();
    let text = wisp.to_json().unwrap();
    assert!(text.contains(r#""format_version": "beta""#), "{text}");
    let again = loaded(atomic(&text, &cx()));
    assert_eq!(again.value(), &wisp);
    assert_eq!(again.to_json().unwrap(), text);
}

/// The four `Visuals` maps and `render_controllers`, each empty.
const EMPTY_VISUALS: [&str; 5] = [
    r#""materials": {}"#,
    r#""textures": {}"#,
    r#""geometry": {}"#,
    r#""animations": {}"#,
    r#""render_controllers": []"#,
];

/// The four `Visuals` maps and `render_controllers` keep their presence, so an empty one the
/// author wrote is written as it was read. One member at a time, then all five.
#[test]
fn an_authored_empty_visuals_member_is_written_back() {
    let all = EMPTY_VISUALS.join(", ");
    for members in EMPTY_VISUALS.iter().copied().chain([all.as_str()]) {
        let document = loaded(atomic(&wisp(members, ""), &cx()));
        silent(document.diagnostics());
        let written = round_trip(&document, |text| atomic(text, &cx()));
        assert_eq!(
            description_of(&written),
            description_of(&wisp(members, "")),
            "{members}"
        );
    }
}

/// A document without the members gets none.
#[test]
fn a_document_without_the_visuals_members_writes_none() {
    let document = loaded(atomic(&wisp("", ""), &cx()));
    let written = round_trip(&document, |text| atomic(text, &cx()));
    assert_eq!(description_of(&written), description_of(&wisp("", "")));
}

/// The members that always had a presence of their own keep their empty forms beside them.
#[test]
fn the_members_with_a_presence_of_their_own_keep_their_empty_forms_beside_them() {
    let all = EMPTY_VISUALS.join(", ");
    let kept = r#""particle_effects": {}, "sound_effects": {}, "scripts": {}"#;
    let members = format!("{all}, {kept}");
    let document = loaded(atomic(&wisp(&members, ""), &cx()));
    let written = round_trip(&document, |text| atomic(text, &cx()));
    assert_eq!(
        description_of(&written),
        description_of(&wisp(&members, ""))
    );
}

#[test]
fn a_visuals_member_that_is_not_empty_is_written() {
    let full = r#""materials": {"default": "m"}, "textures": {"default": "t"}, "geometry": {"default": "g"}, "animations": {"idle": "a"}, "render_controllers": ["c"]"#;
    let document = loaded(atomic(&wisp(full, ""), &cx()));
    let written = round_trip(&document, |text| atomic(text, &cx()));
    assert_eq!(description_of(&written), description_of(&wisp(full, "")));
}

/// What the load clamped is in the text: nothing is noted the second time.
#[test]
fn a_clamped_box_is_written_and_reads_back_without_a_note() {
    let document = loaded(atomic(&boxed("1e39", "1e300"), &cx()));
    let written = round_trip(&document, |text| atomic(text, &cx()));
    silent(loaded(atomic(&written, &cx())).diagnostics());
}

/// Every other occurrence of the clamped sides' text is written as the author wrote it.
#[test]
fn the_text_of_clamped_sides_elsewhere_is_written_as_the_author_wrote_it() {
    for token in ["1e39", "1e300"] {
        let document = loaded(atomic(&sides_after_their_own_text(token), &cx()));
        let written = document.to_json().unwrap();
        for kept in [
            format!(r#""{token}": "{token}""#),
            format!(r#""default": "textures/{token}""#),
            format!(r#""variable.width = {token};""#),
        ] {
            assert!(written.contains(&kept), "{kept} in {written}");
        }
        assert_eq!(written.matches(token).count(), 4, "{written}");
    }
}
