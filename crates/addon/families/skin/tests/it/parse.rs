//! Reading `skins.json` into a skin pack: its members, the names, the skins of a list or an
//! object, and what the game makes of each member.

use bedrock_addon_core::document::Placed;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackOrigin;
use bedrock_addon_family_skin::{Skin, SkinPack};

use crate::common::{DOCS, codes, json, load, names, pack, parse, skin};

#[test]
fn the_documentation_s_example_pack_reads_without_findings() {
    let doc = parse(DOCS);
    assert_eq!(codes(doc.diagnostics()), []);
    assert_eq!(names(&doc), ["TemplateSkin1", "TemplateSkin2"]);
    assert_eq!(doc.name(), "TemplateSkinPack");
}

#[test]
fn the_documentation_s_first_skin_uses_a_built_in_geometry_and_no_cape() {
    let doc = parse(DOCS);
    let first = &doc.skins.as_ref().unwrap()[0];
    assert!(first.uses_built_in_geometry());
    assert_eq!(first.texture_path(), "skin1.png");
    assert_eq!(first.cape_path(), None);
}

#[test]
fn a_skin_pack_is_kept_at_skins_json() {
    assert_eq!(SkinPack::default().default_path().as_str(), "skins.json");
}

#[test]
fn serialize_name_is_not_read_and_the_name_is_localization_name() {
    let doc = parse(r#"{ "serialize_name": "x", "localization_name": "y" }"#);
    assert_eq!(doc.serialize_name.as_deref(), Some("x"), "kept as written");
    assert_eq!(doc.name().as_ref(), "y");
}

#[test]
fn entries_that_are_no_object_are_left_out_of_the_skins() {
    let doc = parse(&pack(&format!(r#""x", {}, 3, null, []"#, skin(""))));
    assert_eq!(names(&doc), ["a"]);
}

#[test]
fn parsing_alone_keeps_every_skin_whatever_the_pack_holds() {
    let text = pack(&format!(
        "{}, {}",
        skin(r#", "cape": "cape.png""#),
        skin("").replace("\"a\"", "\"b\"").replace("a.png", "b.png")
    ));
    assert_eq!(names(&parse(&text)), ["a", "b"]);
    assert_eq!(codes(parse(&text).diagnostics()), []);
}

#[test]
fn the_optional_members_are_kept_as_written() {
    let members = r#", "animations": { "move.arms": "animation.x" }, "enable_attachables": false, "hide_armor": "yes", "held_item_ignores_lighting": [1]"#;
    let doc = parse(&pack(&skin(members)));
    let first = &doc.skins.as_ref().unwrap()[0];
    assert_eq!(
        first.animations,
        Some(json(r#"{ "move.arms": "animation.x" }"#))
    );
    assert_eq!(first.enable_attachables, Some(json("false")));
    assert_eq!(first.hide_armor, Some(json("\"yes\"")));
    assert_eq!(first.held_item_ignores_lighting, Some(json("[1]")));
}

#[test]
fn a_skin_without_optional_members_has_none() {
    let doc = parse(&pack(&skin("")));
    assert_eq!(doc.skins.as_ref().unwrap()[0].animations, None);
}

#[test]
fn a_user_s_and_a_developer_s_pack_is_free_whatever_the_type() {
    let doc = parse(&pack(&format!(
        "{}, {}",
        skin(r#", "type": "paid""#),
        skin("")
    )));
    let skins = doc.skins.as_ref().unwrap();
    for origin in [PackOrigin::User, PackOrigin::Dev] {
        assert_eq!(skins[0].effective_type(origin), "free", "{origin:?}");
        assert_eq!(skins[1].effective_type(origin), "free", "{origin:?}");
    }
}

#[test]
fn a_packaged_pack_keeps_the_type_it_declares() {
    let doc = parse(&pack(&format!(
        "{}, {}",
        skin(r#", "type": "paid""#),
        skin("")
    )));
    let skins = doc.skins.as_ref().unwrap();
    for origin in [
        PackOrigin::Package,
        PackOrigin::World,
        PackOrigin::PremiumCache,
    ] {
        assert_eq!(skins[0].effective_type(origin), "paid", "{origin:?}");
        assert_eq!(skins[1].effective_type(origin), "", "{origin:?}");
    }
}

#[test]
fn the_type_is_kept_as_written() {
    let doc = parse(&pack(&skin(r#", "type": "paid""#)));
    assert_eq!(
        doc.skins.as_ref().unwrap()[0].type_.as_deref(),
        Some("paid")
    );
}

#[test]
fn the_effective_type_of_a_value_that_is_neither_free_nor_paid() {
    for (written, effective) in [
        ("\"free\"", "free"),
        ("\"paid\"", "paid"),
        ("\"Free\"", "Free"),
        ("\"\"", ""),
        ("true", "true"),
        ("3", ""),
        ("null", ""),
    ] {
        let doc = parse(&pack(&skin(&format!(r#", "type": {written}"#))));
        let skin = &doc.skins.as_ref().unwrap()[0];
        assert_eq!(
            skin.effective_type(PackOrigin::Package),
            effective,
            "{written}"
        );
    }
}

#[test]
fn a_skins_object_gives_its_member_values_by_key() {
    let text = format!(
        r#"{{ "serialize_name": "p", "localization_name": "p", "skins": {{ "y": {}, "x": {}, "w": 4 }} }}"#,
        skin("").replace("\"a\"", "\"second\""),
        skin("").replace("\"a\"", "\"first\"")
    );
    assert_eq!(names(&parse(&text)), ["first", "second"]);
}

#[test]
fn a_skins_scalar_gives_no_skins() {
    for scalar in ["5", "\"s\"", "null", "true"] {
        let doc = parse(&format!(
            r#"{{ "serialize_name": "p", "localization_name": "p", "skins": {scalar} }}"#
        ));
        assert_eq!(doc.skins, Some(Vec::new()), "{scalar}");
    }
}

#[test]
fn a_pack_without_skins_has_no_list() {
    assert_eq!(
        parse(r#"{ "serialize_name": "p", "localization_name": "p" }"#).skins,
        None
    );
}

#[test]
fn a_path_below_the_game_s_buffer_is_read_whole() {
    let long = "p".repeat(1023);
    let doc = parse(&pack(
        &skin(&format!(r#", "cape": "{long}""#)).replace("a.png", &long),
    ));
    let skin = &doc.skins.as_ref().unwrap()[0];
    assert_eq!(skin.texture_path(), long.as_str());
    assert!(skin.cape_path().is_some());
}

#[test]
fn a_path_too_long_for_the_game_s_buffer_reads_as_empty() {
    let long = "p".repeat(1024);
    let doc = parse(&pack(
        &skin(&format!(r#", "cape": "{long}""#)).replace("a.png", &long),
    ));
    let skin = &doc.skins.as_ref().unwrap()[0];
    assert_eq!(skin.texture_path(), "");
    assert!(skin.cape_path().is_none());
}

#[test]
fn string_members_of_another_type_are_read_as_the_game_reads_them() {
    let text = r#"{ "serialize_name": "p", "localization_name": true, "extra": 1, "skins": [{ "localization_name": false, "geometry": 3, "texture": null, "cape": true, "type": [] }] }"#;
    let doc = parse(text);
    assert_eq!(doc.name(), "true");
    let skin: &Skin = &doc.skins.as_ref().unwrap()[0];
    assert_eq!(
        (
            skin.name().as_ref(),
            skin.geometry_name().as_ref(),
            skin.texture_path().as_ref()
        ),
        ("false", "", "")
    );
    assert_eq!(skin.cape_path().as_deref(), Some("true"));
    assert_eq!(skin.localization_name, None);
}

#[test]
fn members_the_family_does_not_know_are_kept() {
    let doc =
        parse(r#"{ "serialize_name": "p", "localization_name": "p", "extra": 1, "skins": [] }"#);
    assert_eq!(doc.extra.get("extra"), Some(&json("1")));
}

#[test]
fn a_custom_geometry_the_geometry_file_names_is_no_built_in() {
    let text = pack(&skin("").replace("geometry.humanoid.custom", "geometry.custom.x"));
    let geometry = r#"{ "format_version": "1.8.0", "geometry.custom.x": { "bones": [] } }"#;
    let doc = load(&text, Some(geometry), &["a.png"]);
    assert!(!doc.skins.as_ref().unwrap()[0].uses_built_in_geometry());
}

/// A skin pack loads in time linear in its skins: the load is called directly, on texts built
/// before any clock starts.
#[test]
fn a_hundred_thousand_skins_load_in_linear_time() {
    let build = |entries: usize| {
        let skins: Vec<String> = (0..entries)
            .map(|i| format!(r#"{{ "localization_name": "s{i}", "geometry": "geometry.c{i}", "texture": "t{i}.png", "cape": "c{i}.png" }}"#))
            .collect();
        let text = pack(&skins.join(","));
        let models: Vec<String> = (0..entries)
            .map(|i| format!(r#""geometry.c{i}": {{}}"#))
            .collect();
        let geometry = format!("{{{}}}", models.join(","));
        let paths: Vec<String> = (0..entries)
            .flat_map(|i| [format!("t{i}.png"), format!("c{i}.png")])
            .collect();
        (text, geometry, paths, entries)
    };
    // 25 000 skins against a hundred thousand.
    bedrock_addon_core::test_cost::assert_linear_at(
        "SkinPack::load",
        25_000,
        build,
        |(text, geometry, paths, entries)| {
            let doc = SkinPack::load(
                Some(text.as_bytes()),
                Some(geometry.as_bytes()),
                paths.iter().map(String::as_str),
                &LoadContext::detached(),
            )
            .unwrap();
            assert_eq!(doc.skins.as_ref().unwrap().len(), *entries);
            // Only the creator rule on the number of skins is found.
            assert_eq!(doc.diagnostics().len(), 1);
        },
    );
}
