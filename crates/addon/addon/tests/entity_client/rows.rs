//! the version gate `v00`–`v09` and the loader rules
//! `l01`–`l23`. Resource pack at `min_engine_version` 1.21.0 unless the row says otherwise.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::document::Placed;
use bedrock_addon::version::FormatVersion;
use bedrock_addon::visual::HeldItemScale;

use super::common::*;
use super::entity_rules::{NOT_VALID, TYPE_ERROR, child, entity_findings, scale_at};
use super::stacks::*;

#[test]
fn v08_prerelease() {
    let members = r#""animations": {"walk": "animation.ghost.walk"}, "animation_controllers": [{"move": "controller.animation.ghost.move"}]"#;
    let document = loaded(entity(&ghost("1.10.0-beta.1", members), &cx()));
    assert!(
        find(
            document.diagnostics(),
            "core/prerelease_format_version",
            Severity::Info
        )
        .is_some()
    );
    // Below 1.10.0, so the 1.8 struct and its step.
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 8, 0));
    assert!(
        document
            .description
            .slots
            .animations
            .as_ref()
            .unwrap()
            .contains_key("controller__move")
    );
}

#[test]
fn rule_9_a_document_without_the_payload_is_rejected() {
    let d = rejected(entity(r#"{"format_version": "1.10.0"}"#, &cx()));
    assert!(find(&d, "visual/no_entity_definition", Severity::Error).is_some());
}

#[test]
fn l11_attachable_payload_in_entity_dir() {
    // l11 and s01f: an `entity/` file whose payload is `minecraft:attachable` is
    // the attachable family's; the client entity registry takes nothing from it and says
    // nothing.
    let attachable = r#"{"format_version": "1.8.0", "minecraft:attachable": {"description": {"identifier": "demo:sword", "animation_controllers": [{"a": "controller.animation.a"}]}}}"#;
    let ghost = ghost("1.10.0", "");
    let files = [
        ("entity/sword.json", attachable),
        ("entity/ghost.json", ghost.as_str()),
    ];
    let set = stack(&[pack(&files)]);
    let entities = set.resource.entities_client();
    assert_eq!(entities.len(), 1);
    assert!(entities.rejected().is_empty());
    assert!(entities.diagnostics().next().is_none());
    // Read directly as a client entity, it has no client entity payload.
    let d = rejected(entity(attachable, &cx()));
    assert!(find(&d, "visual/no_entity_definition", Severity::Error).is_some());
}

#[test]
fn l11_a_file_with_both_payloads_loads_the_entity_client() {
    let text = r#"{"format_version": "1.10.0", "minecraft:client_entity": {"description": {"identifier": "demo:ghost"}}, "minecraft:attachable": {"description": {"identifier": "demo:sword"}}}"#;
    let files = [("entity/both.json", text)];
    let set = stack(&[pack(&files)]);
    assert_eq!(set.resource.entities_client().len(), 1);
    // The attachable payload beside it is not loaded (: "A file with both loads
    // only the client entity"); the game says nothing, we note it at the member.
    for version in ["1.8.0", "1.10.0", "1.26.0"] {
        let text = text.replace("1.10.0", version);
        let document = loaded(entity(&text, &cx()));
        expect_at(
            document.diagnostics(),
            "core/dropped_field",
            Severity::Info,
            "minecraft:attachable",
        );
        let written = bedrock_addon::document::Content::to_json(document.value()).unwrap();
        assert!(!written.contains("attachable"));
    }
}

/// `item` is the attachable's member; no schema
/// declares it under `minecraft:client_entity/description`, so the file is skipped, in an
/// `entity/` folder and in an `attachables/` one alike.
#[test]
fn attachable_rule_23_item_on_an_entity_client_is_not_valid_and_the_file_is_skipped() {
    for version in ["1.8.0", "1.10.0", "1.26.0"] {
        for item in [
            r#""item": "demo:sword""#,
            r#""item": {"demo:sword": "query.is_baby"}"#,
        ] {
            let d = rejected(entity(&ghost(version, item), &cx()));
            expect(&d, NOT_VALID, Severity::Error, &child("item"));
            expect_at(
                &d,
                NOT_VALID,
                Severity::Error,
                "minecraft:client_entity/description/item",
            );
        }
    }
    // In a stack: the file gives no client entity, from either folder, and the one beside it
    // loads.
    let with_item = ghost("1.10.0", r#""item": "demo:sword""#);
    let other = with_item
        .replace("demo:ghost", "demo:other")
        .replace(r#", "item": "demo:sword""#, "");
    for folder in ["entity", "attachables"] {
        let path = format!("{folder}/ghost.json");
        let files = [
            (path.as_str(), with_item.as_str()),
            ("entity/other.json", other.as_str()),
        ];
        let set = stack(&[pack(&files)]);
        let entities = set.resource.entities_client();
        assert_eq!(entities.len(), 1, "{folder}");
        assert!(
            entities
                .get(&bedrock_addon::id::EntityId::parse("demo:other"))
                .is_some(),
            "{folder}"
        );
        assert_eq!(entities.rejected().len(), 1, "{folder}");
        assert_eq!(
            entities.rejected()[0].origin.path.as_str(),
            path,
            "{folder}"
        );
        assert!(
            entities.rejected()[0].diagnostics.iter().any(|f| {
                f.code.id() == NOT_VALID
                    && f.severity == Severity::Error
                    && f.location.json_path.to_string()
                        == "minecraft:client_entity/description/item"
            }),
            "{folder}"
        );
    }
}

#[test]
fn rule_8_an_undeclared_root_or_payload_member_fails_the_file() {
    let text = r#"{"format_version": "1.10.0", "minecraft:client_entity": {"description": {"identifier": "demo:ghost"}}, "extra": 1}"#;
    let d = rejected(entity(text, &cx()));
    expect(&d, NOT_VALID, Severity::Error, &child("extra"));
    let text = r#"{"format_version": "1.10.0", "minecraft:client_entity": {"description": {"identifier": "demo:ghost"}, "components": {}}}"#;
    let d = rejected(entity(text, &cx()));
    expect(&d, NOT_VALID, Severity::Error, &child("components"));
    expect_at(
        &d,
        NOT_VALID,
        Severity::Error,
        "minecraft:client_entity/components",
    );
}

#[test]
fn rule_8_wrong_json_types_fail_the_file() {
    for (members, allowed) in [
        (r#""enable_attachables": "true""#, "bool"),
        (r#""materials": {"default": 3}"#, "string"),
        (r#""spawn_egg": {"texture_index": "3"}"#, "int"),
        (r#""min_engine_version": 3"#, "string, array"),
        (r#""scripts": {"scale": [1]}"#, "molang"),
        (r#""render_controllers": [3]"#, "string, object"),
        (r#""geometry": []"#, "object"),
    ] {
        let d = rejected(entity(&ghost("1.10.0", members), &cx()));
        expect(
            &d,
            "core/unknown_child_option",
            Severity::Error,
            &format!("{TYPE_ERROR}{allowed}"),
        );
    }
    // A string that is no version passes the schema and reads as 0.0.0.
    let document = loaded(entity(
        &ghost("1.10.0", r#""min_engine_version": "soon""#),
        &cx(),
    ));
    silent(document.diagnostics());
    assert_eq!(
        document.min_engine_version(),
        bedrock_addon::version::SemVersion::new(0, 0, 0)
    );
}

/// Forty thousand animations and as many `animate` entries: each entry is looked up among
/// the animations, not searched for. A search
/// per entry is sixteen hundred million key comparisons here, each lower-casing a key.
#[test]
fn r6_many_animate_entries_are_each_looked_up() {
    const ENTRIES: usize = 40_000;
    let animations: Vec<String> = (0..ENTRIES)
        .map(|n| format!(r#""Anim_{n}": "animation.a{n}""#))
        .collect();
    // Every entry but the last names an animation, in another case.
    let mut animate: Vec<String> = (0..ENTRIES - 1).map(|n| format!(r#""ANIM_{n}""#)).collect();
    animate.push(r#""missing""#.to_owned());
    let members = format!(
        r#""animations": {{{}}}, "scripts": {{"animate": [{}]}}"#,
        animations.join(", "),
        animate.join(", ")
    );
    let document = loaded(entity(&ghost("1.26.0", &members), &cx()));
    let unresolved: Vec<String> = document
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() == "core/unresolved_reference")
        .map(|f| f.location.json_path.to_string())
        .collect();
    assert_eq!(
        unresolved,
        [format!(
            "minecraft:client_entity/description/scripts/animate/{}",
            ENTRIES - 1
        )]
    );
}

#[test]
fn the_default_path_is_the_identifier_below_entity() {
    let document = loaded(entity(&ghost("1.26.0", ""), &cx()));
    assert_eq!(document.default_path().as_str(), "entity/demo/ghost.json");
}

#[test]
fn a_clamped_scale_leaves_the_path_of_a_later_wrong_type_where_it_is() {
    // An array is no Molang value: the finding is `scripts.scale`'s, not the clamped
    // member's. (A number beyond `f32` there is now
    // clamped like `held_item_scale`.)
    let members = r#""held_item_scale": 1e39, "scripts": {"scale": [1E400]}"#;
    let text = ghost("1.26.0", members);
    clamp_changes_no_other_finding(&text, &[("1e39", "1e30", &scale_at())], entity_findings);
    let found = entity_findings(&text);
    expect_at(
        &found,
        "core/unknown_child_option",
        Severity::Error,
        "minecraft:client_entity/description/scripts/scale",
    );
    expect(
        &found,
        "core/unknown_child_option",
        Severity::Error,
        "unknown child schema option type.  Allowed types: molang",
    );
}

// ---- a Molang member beyond `f32`, as the attachable family reads it ----

/// The clamp warnings of `d`: the path and the token each is on.
fn clamp_warnings(d: &bedrock_addon::diagnostic::Diagnostics, text: &str) -> Vec<String> {
    d.iter()
        .filter(|f| {
            f.code.id() == "core/invalid_value"
                && f.severity == Severity::Info
                && f.code.to_string() == "invalid value"
        })
        .map(|f| {
            let span = f.location.span.expect("the number's token");
            let (from, to) = (span.offset as usize, (span.offset + span.len) as usize);
            let path = f.location.json_path.to_string();
            let path = path
                .strip_prefix("minecraft:client_entity/description/")
                .unwrap_or(&path)
                .to_owned();
            format!("{path} {}", &text[from..to])
        })
        .collect()
}

#[test]
fn a_molang_member_beyond_f32_is_read_as_the_largest_finite_float_deviation() {
    use bedrock_addon::molang::Molang;
    // A named script, at every version that declares it.
    for version in ["1.8.0", "1.10.0", "1.26.0"] {
        let text = ghost(version, r#""scripts": {"scale": 1e39, "scalex": -1e999}"#);
        let document = loaded(entity(&text, &cx()));
        let scripts = document.description.slots.scripts.as_ref().unwrap();
        assert_eq!(scripts.scale, Some(Molang::Const(f32::MAX)), "{version}");
        assert_eq!(scripts.scalex, Some(Molang::Const(f32::MIN)), "{version}");
        assert_eq!(
            clamp_warnings(document.diagnostics(), &text),
            ["scripts/scale 1e39", "scripts/scalex -1e999"],
            "{version}: {}",
            lines(document.diagnostics()).join("\n")
        );
        // What was read is written, and reads back equal without the finding.
        let written = document.to_json().unwrap();
        let again = loaded(entity(&written, &cx()));
        assert_eq!(again.value(), document.value(), "{written}");
        assert!(clamp_warnings(again.diagnostics(), &written).is_empty());
    }
    // The conditions of `render_controllers[]` and `scripts.animate[]` objects.
    for version in ["1.10.0", "1.26.0"] {
        let text = ghost(
            version,
            r#""animations": {"walk": "animation.walk"}, "render_controllers": ["controller.render.a", {"controller.render.b": 1e39}], "scripts": {"animate": ["walk", {"walk": -1e39}]}"#,
        );
        let document = loaded(entity(&text, &cx()));
        assert_eq!(
            clamp_warnings(document.diagnostics(), &text),
            [
                "render_controllers/1/controller.render.b 1e39",
                "scripts/animate/1/walk -1e39"
            ],
            "{version}: {}",
            lines(document.diagnostics()).join("\n")
        );
        let written = document.to_json().unwrap();
        let again = loaded(entity(&written, &cx()));
        assert_eq!(again.value(), document.value(), "{written}");
    }
    // Before 1.26.0 the elements of `initialize` and `pre_animation` are Molang: the number
    // is clamped like any (and the 1.10 step then drops it as it drops any number).
    for version in ["1.8.0", "1.10.0"] {
        let text = ghost(
            version,
            r#""scripts": {"pre_animation": [1e39, "v.x = 1;"]}"#,
        );
        let document = loaded(entity(&text, &cx()));
        assert_eq!(
            clamp_warnings(document.diagnostics(), &text),
            ["scripts/pre_animation/0 1e39"],
            "{version}: {}",
            lines(document.diagnostics()).join("\n")
        );
    }
    // Where the schema declares no number, the number stays the wrong type it is.
    let text = ghost("1.26.0", r#""scripts": {"pre_animation": [1e39]}"#);
    let d = rejected(entity(&text, &cx()));
    assert!(
        clamp_warnings(&d, &text).is_empty(),
        "{}",
        lines(&d).join("\n")
    );
    let text = ghost(
        "1.8.0",
        r#""render_controllers": [{"controller.render.b": 1e39}]"#,
    );
    let d = rejected(entity(&text, &cx()));
    assert!(
        clamp_warnings(&d, &text).is_empty(),
        "{}",
        lines(&d).join("\n")
    );
    // A number of an undeclared member is that member's finding alone.
    let text = ghost("1.8.0", r#""scripts": {"hide_held_items": 1e39}"#);
    let d = rejected(entity(&text, &cx()));
    assert_eq!(d.len(), 1, "{}", lines(&d).join("\n"));
    assert!(clamp_warnings(&d, &text).is_empty());
    // The largest float itself is no deviation.
    let document = loaded(entity(
        &ghost("1.26.0", r#""scripts": {"scale": 3.4028235e38}"#),
        &cx(),
    ));
    silent(document.diagnostics());
}

/// a `null` where the description declares a member is no value of that member. The
/// strict schema finds the child by name and no type option takes a null, so the file is
/// refused with the schema's text at the null, in every era (as the attachable family
/// refuses it); it is never read as an absent member and written back without it. A
/// `null` in a member the schema does not declare is that member's finding alone.
#[test]
fn a_null_where_a_member_is_declared_fails_the_file() {
    let wrong = "unknown child schema option type.  Allowed types: ";
    for version in ["1.8.0", "1.10.0", "1.26.0"] {
        for (members, tail, allowed) in [
            (r#""materials": null"#, "materials", "object"),
            (
                r#""materials": {"default": null}"#,
                "materials/default",
                "string",
            ),
            (
                r#""textures": {"default": "textures/a"}, "geometry": null"#,
                "geometry",
                "object",
            ),
            (
                r#""render_controllers": [null]"#,
                "render_controllers/0",
                "",
            ),
            (r#""scripts": null"#, "scripts", "object"),
            (
                r#""enable_attachables": null"#,
                "enable_attachables",
                "bool",
            ),
            (
                r#""spawn_egg": {"texture": null}"#,
                "spawn_egg/texture",
                "string",
            ),
        ] {
            let text = ghost(version, members);
            let d = rejected(entity(&text, &cx()));
            let errors: Vec<_> = d.iter().filter(|f| f.severity == Severity::Error).collect();
            assert_eq!(errors.len(), 1, "{version} {members}: {d:#?}");
            let found = errors[0];
            assert_eq!(
                found.code.id(),
                "core/unknown_child_option",
                "{version} {members}"
            );
            assert_eq!(
                found.location.json_path.to_string(),
                format!("minecraft:client_entity/description/{tail}"),
                "{version} {members}"
            );
            let message = found.code.to_string();
            assert!(message.starts_with(wrong), "{version} {members}: {message}");
            if !allowed.is_empty() {
                assert_eq!(&message[wrong.len()..], allowed, "{version} {members}");
            }
            // On the null itself.
            let span = found.location.span.expect("the null's span");
            assert_eq!(
                &text[span.offset as usize..(span.offset + span.len) as usize],
                "null",
                "{version} {members}"
            );
        }
        // Undeclared: "child 'nonsense' not valid here.", and no word about the null.
        let d = rejected(entity(&ghost(version, r#""nonsense": null"#), &cx()));
        let errors: Vec<_> = d
            .iter()
            .filter(|f| f.severity == Severity::Error)
            .map(|f| f.code.id())
            .collect();
        assert_eq!(errors, ["core/child_not_valid"], "{version}");
    }
    // The member left out is the absent member.
    loaded(entity(&ghost("1.26.0", ""), &cx()));
}

/// The clamped number is found by its place, not by its text. Here
/// the token's text stands three times before the number itself (in a key, in a string and
/// as a number of another member that a float holds once its sign is read): only the scale
/// is replaced, and the warning is on the scale's own token.
#[test]
fn a_clamped_number_is_located_by_its_path_when_its_text_occurs_before_it() {
    let members = r#""materials": {"1e39": "1e39"}, "textures": {"default": "textures/1e39"}, "held_item_scale": 1e39, "hide_armor": true"#;
    let text = ghost("1.26.0", members);
    assert_eq!(text.matches("1e39").count(), 4);
    let document = loaded(entity(&text, &cx()));
    assert_eq!(
        document.description.slots.held_item_scale,
        Some(HeldItemScale::Number(f32::MAX))
    );
    let found: Vec<_> = document
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() == "core/invalid_value")
        .collect();
    assert_eq!(
        found.len(),
        1,
        "{}",
        lines(document.diagnostics()).join("\n")
    );
    assert_eq!(
        found[0].location.json_path.to_string(),
        "minecraft:client_entity/description/held_item_scale"
    );
    let span = found[0].location.span.expect("the number's token");
    assert_eq!(span.offset as usize, text.rfind("1e39").unwrap());
    assert_eq!(span.len, 4);
    // The three earlier occurrences are what the author wrote.
    let written = bedrock_addon::document::Content::to_json(document.value()).unwrap();
    assert_eq!(written.matches("1e39").count(), 3, "{written}");
    assert!(written.contains(r#""1e39": "1e39""#), "{written}");
    assert!(written.contains("textures/1e39"), "{written}");
}
