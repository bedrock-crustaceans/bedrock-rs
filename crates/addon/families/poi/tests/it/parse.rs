//! Reading a document into the typed value: the members each document takes, their defaults,
//! and the shapes that are refused.

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Severity, codes};
use bedrock_addon_core::document::Content;
use bedrock_addon_core::id::{BlockId, PoiTagId, PoiTypeId};
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::{FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{ParseCx, VersionStruct};
use bedrock_addon_family_poi::{PoiDescription, PoiTag, PoiType};
use bedrock_addon_json::{JsonPath, JsonSlice};

use super::common::{
    FORGE, block, block_of, context, context_with, describe, errors_at, fixture, forge_with,
    is_closing, load_with, loads, names, poi_options, rejected, tag, tag_of,
};

/// Requires `text` to be rejected as a type with exactly the error `code` at `path`.
#[track_caller]
fn type_error(text: &str, code: &str, path: &str) {
    let d = rejected::<PoiType>(text);
    assert_eq!(errors_at(&d), [(code, path.to_owned())], "{text}");
}

/// Requires `text` to be rejected as a tag with exactly the error `code` at `path`.
#[track_caller]
fn tag_error(text: &str, code: &str, path: &str) {
    let d = rejected::<PoiTag>(text);
    assert_eq!(errors_at(&d), [(code, path.to_owned())], "{text}");
}

/// The one error of `findings`, the closing line left out.
#[track_caller]
fn only_error(findings: &Diagnostics) -> &Diagnostic {
    let errors: Vec<&Diagnostic> = findings
        .iter()
        .filter(|d| d.severity == Severity::Error && !is_closing(d))
        .collect();
    assert_eq!(errors.len(), 1, "one error: {}", describe(findings.iter()));
    errors[0]
}

/// Parses `payload` with the struct's own parse, below `key`.
fn parse_struct<T: VersionStruct>(key: &str, payload: &str) -> (Option<T>, Diagnostics) {
    let load = context();
    let mut at = JsonPath::new();
    at.push(key);
    let cx = ParseCx {
        load: &load,
        written: FormatVersionInput {
            version: Some(FormatVersion::new(1, 26, 40)),
            beta_literal: false,
            prerelease: false,
        },
        original_version: FormatVersion::new(1, 26, 40),
        at,
    };
    let mut d = Diagnostics::default();
    let value = T::parse(JsonSlice::new(payload), &cx, &mut d);
    (value, d)
}

/// Identifiers `^\w+:\w+$` takes.
const GOOD_NAMES: &[&str] = &[
    "test:forge",
    "Test_1:Forge_2",
    "a:b",
    "_:_",
    "9:9",
    "minecraft:oak_log",
];
/// Identifiers it refuses.
const BAD_NAMES: &[&str] = &[
    "",
    "forge",
    "test:",
    ":forge",
    "a:b:c",
    "te st:forge",
    "test:for ge",
    "test:forge-2",
    "te-st:forge",
    "test:forge.x",
    "te.st:forge",
    "test:forge/x",
    "t\u{e9}st:forge",
    "test:forg\u{e9}",
    "test:forge\n",
    " test:forge",
];

// ---- the documents of the fixtures ----------------------------------------------------------

#[test]
fn a_minimal_type_loads_with_the_defaults() {
    let forge = loads::<PoiType>(&fixture("block_minimal/poi/blocks/forge.json"));
    assert_eq!(
        forge.description.identifier,
        PoiTypeId::from_static("test:forge")
    );
    assert_eq!(forge.blocks, [BlockId::from_static("minecraft:anvil")]);
    assert_eq!(forge.tickets(), 0, "tickets defaults to 0");
    assert_eq!(forge.usable_distance(), 1, "usable_distance defaults to 1");
    assert!(forge.tags().is_empty(), "tags defaults to none");
    assert_eq!(
        (forge.tickets, forge.usable_distance, forge.tags.clone()),
        (None, None, None),
        "the members the file leaves out stay absent"
    );
    assert!(
        forge.diagnostics().is_empty(),
        "{}",
        describe(forge.diagnostics().iter())
    );
}

#[test]
fn a_full_type_loads_with_every_member_as_given() {
    let hall = loads::<PoiType>(&fixture("block_full/poi/blocks/guild_hall.json"));
    assert_eq!(
        *hall.value(),
        PoiType {
            description: PoiDescription {
                identifier: PoiTypeId::from_static("test:guild_hall"),
            },
            tickets: Some(3),
            usable_distance: Some(4),
            blocks: vec![
                BlockId::from_static("minecraft:lectern"),
                BlockId::from_static("minecraft:bell"),
            ],
            tags: Some(vec![PoiTagId::from_static("test:civic")]),
        }
    );
    assert_eq!(hall.tickets(), 3);
    assert_eq!(hall.usable_distance(), 4);
    assert_eq!(hall.tags(), [PoiTagId::from_static("test:civic")]);
    assert!(hall.diagnostics().is_empty());
}

#[test]
fn a_type_of_the_game_loads_in_a_base_game_pack() {
    let text = fixture("vanilla_meeting/poi/blocks/meeting.json");
    let meeting = load_with::<PoiType>(&text, &context_with(&poi_options(), true))
        .unwrap_or_else(|r| panic!("rejected: {}", describe(r.diagnostics.iter())));
    assert_eq!(meeting.tickets(), 32);
    assert_eq!(meeting.usable_distance(), 6);
    assert_eq!(meeting.blocks, [BlockId::from_static("minecraft:bell")]);
    assert_eq!(meeting.tags(), [PoiTagId::from_static("minecraft:village")]);
}

#[test]
fn a_minimal_tag_loads_without_parents_or_children() {
    let civic = loads::<PoiTag>(&fixture("tag_minimal/poi/tags/civic.json"));
    assert_eq!(
        civic.description.identifier,
        PoiTagId::from_static("test:civic")
    );
    assert!(civic.parents().is_empty(), "parents defaults to none");
    assert!(civic.children().is_empty(), "children defaults to none");
    assert_eq!(
        (civic.parents.clone(), civic.children.clone()),
        (None, None),
        "the members the file leaves out stay absent"
    );
    assert!(civic.diagnostics().is_empty());
}

#[test]
fn a_full_tag_loads_with_its_parent() {
    let sites = loads::<PoiTag>(&fixture("tag_full/poi/tags/acquirable_job_site.json"));
    assert_eq!(
        sites.description.identifier,
        PoiTagId::from_static("minecraft:acquirable_job_site")
    );
    assert_eq!(
        sites.parents(),
        [PoiTagId::from_static("minecraft:village")]
    );
    assert!(sites.children().is_empty());
    assert!(sites.diagnostics().is_empty());
}

#[test]
fn a_third_root_member_is_rejected_for_a_type() {
    let d = rejected::<PoiType>(&fixture("third_root_member/poi/blocks/forge.json"));
    let error = only_error(&d);
    assert!(
        error.code.is(&codes::DOCUMENT_MEMBER_COUNT),
        "{:?}",
        error.code
    );
}

#[test]
fn a_third_root_member_is_rejected_for_a_tag() {
    let text = r#"{"format_version": "1.26.40", "minecraft:poi_tag": {"description": {"identifier": "test:civic"}}, "more": {}}"#;
    let d = rejected::<PoiTag>(text);
    assert!(
        d.iter().any(|f| f.code.is(&codes::DOCUMENT_MEMBER_COUNT)),
        "{}",
        describe(d.iter())
    );
}

#[test]
fn a_payload_under_an_unknown_key_is_rejected_for_both_documents() {
    let text = fixture("unknown_payload/poi/blocks/forge.json");
    for d in [rejected::<PoiType>(&text), rejected::<PoiTag>(&text)] {
        let error = only_error(&d);
        assert_eq!(error.code.id(), "core/payload_under_other_key");
    }
}

#[test]
fn a_tag_payload_under_the_type_key_is_rejected() {
    let d = rejected::<PoiTag>(&block(FORGE));
    assert_eq!(
        names(d.iter(), Severity::Error),
        ["core/payload_under_other_key"]
    );
}

#[test]
fn a_type_payload_under_the_tag_key_is_rejected() {
    let d = rejected::<PoiType>(&tag_of("test:civic", ""));
    assert_eq!(
        names(d.iter(), Severity::Error),
        ["core/payload_under_other_key"]
    );
}

#[test]
fn a_type_without_blocks_is_rejected() {
    let d = rejected::<PoiType>(&fixture("missing_blocks/poi/blocks/forge.json"));
    let error = only_error(&d);
    assert_eq!(error.code.id(), "core/missing_required_field");
    assert!(
        error
            .location
            .json_path
            .to_string()
            .starts_with("minecraft:poi_block"),
        "{}",
        error.location.json_path
    );
}

// ---- the text of a file ---------------------------------------------------------------------

#[test]
fn an_empty_file_is_rejected() {
    assert_eq!(
        names(rejected::<PoiType>("").iter(), Severity::Error),
        ["core/empty_document"]
    );
}

#[test]
fn a_file_that_is_not_an_object_is_rejected() {
    assert_eq!(
        names(rejected::<PoiTag>(r#""a string""#).iter(), Severity::Error),
        ["core/document_json"]
    );
}

#[test]
fn json_nested_past_the_limit_is_a_syntax_error() {
    let deep = "[".repeat(200);
    assert_eq!(
        names(rejected::<PoiType>(&deep).iter(), Severity::Error),
        ["core/syntax"]
    );
}

#[test]
fn well_formed_json_nested_past_the_limit_is_refused_before_anything_reads_it() {
    let nested = |depth: usize| {
        block_of(
            "test:forge",
            "",
            &format!("{}{}", "[".repeat(depth), "]".repeat(depth)),
        )
    };
    let d = rejected::<PoiType>(&nested(200));
    assert_eq!(names(d.iter(), Severity::Error), ["core/syntax"]);
    // One level inside the limit the member gets its own error.
    let d = rejected::<PoiType>(&nested(20));
    assert_eq!(
        errors_at(&d),
        [(
            "core/invalid_type",
            "minecraft:poi_block/blocks/0".to_owned()
        )]
    );
}

#[test]
fn a_file_that_is_not_utf_8_is_a_syntax_error() {
    let d = <PoiType as Content>::parse(
        &PackPath::new("poi/latin1.json").unwrap(),
        b"{\"format_version\": \"1.26.40\", \"minecraft:poi_block\": \xff}",
        &context(),
    )
    .expect_err("not UTF-8")
    .diagnostics;
    assert_eq!(names(d.iter(), Severity::Error), ["core/syntax"]);
}

#[test]
fn a_byte_order_mark_and_comments_are_read_through() {
    let text = format!("\u{feff}// a type\n{}", block(FORGE));
    let forge = loads::<PoiType>(&text);
    assert_eq!(
        forge.description.identifier,
        PoiTypeId::from_static("test:forge")
    );
}

// ---- minecraft:poi_block --------------------------------------------------------------------

#[test]
fn a_type_without_a_description_is_rejected() {
    let d = rejected::<PoiType>(&block(r#"{"blocks": ["minecraft:anvil"]}"#));
    assert_eq!(
        names(d.iter(), Severity::Error),
        ["core/missing_required_field"]
    );
}

#[test]
fn a_type_without_an_identifier_is_rejected() {
    let d = rejected::<PoiType>(&block(
        r#"{"description": {}, "blocks": ["minecraft:anvil"]}"#,
    ));
    assert_eq!(
        names(d.iter(), Severity::Error),
        ["core/missing_required_field"]
    );
    assert!(
        d.iter()
            .next()
            .unwrap()
            .location
            .json_path
            .to_string()
            .starts_with("minecraft:poi_block/description")
    );
}

#[test]
fn a_type_identifier_of_word_colon_word_is_taken() {
    for name in GOOD_NAMES {
        let loaded = loads::<PoiType>(&block_of(name, "", r#"["minecraft:anvil"]"#));
        assert_eq!(loaded.description.identifier.as_str(), *name);
    }
}

#[test]
fn a_type_identifier_that_is_not_word_colon_word_is_refused() {
    for name in BAD_NAMES {
        let text = block_of(&name.replace('\n', "\\n"), "", r#"["minecraft:anvil"]"#);
        type_error(
            &text,
            "core/invalid_value",
            "minecraft:poi_block/description/identifier",
        );
    }
}

#[test]
fn a_type_identifier_that_is_not_a_string_is_a_type_error() {
    for value in ["5", "true", "null", "[]", "{}"] {
        let text = block(&format!(
            r#"{{"description": {{"identifier": {value}}}, "blocks": ["minecraft:anvil"]}}"#
        ));
        let d = rejected::<PoiType>(&text);
        assert_eq!(
            names(d.iter(), Severity::Error),
            ["core/invalid_type"],
            "{value}"
        );
    }
}

#[test]
fn blocks_that_are_not_an_array_is_a_type_error() {
    for value in [r#""minecraft:anvil""#, "5", "{}", "null"] {
        let text = block(&format!(
            r#"{{"description": {{"identifier": "test:forge"}}, "blocks": {value}}}"#
        ));
        let d = rejected::<PoiType>(&text);
        assert_eq!(
            names(d.iter(), Severity::Error),
            ["core/invalid_type"],
            "{value}"
        );
    }
}

#[test]
fn a_block_that_is_not_a_string_is_a_type_error() {
    for value in ["5", "true", "null", r#"["minecraft:anvil"]"#, "{}"] {
        let text = block_of(
            "test:forge",
            "",
            &format!(r#"["minecraft:anvil", {value}]"#),
        );
        let d = rejected::<PoiType>(&text);
        assert_eq!(
            names(d.iter(), Severity::Error),
            ["core/invalid_type"],
            "{value}"
        );
    }
}

#[test]
fn a_block_name_of_word_colon_word_is_taken() {
    for name in GOOD_NAMES {
        loads::<PoiType>(&block_of("test:forge", "", &format!(r#"["{name}"]"#)));
    }
}

#[test]
fn a_block_name_that_is_not_word_colon_word_is_refused_at_its_entry() {
    for name in BAD_NAMES {
        let name = name.replace('\n', "\\n");
        let text = block_of(
            "test:forge",
            "",
            &format!(r#"["minecraft:anvil", "{name}"]"#),
        );
        type_error(&text, "core/invalid_value", "minecraft:poi_block/blocks/1");
    }
}

#[test]
fn a_tag_entry_that_is_not_a_string_is_a_type_error() {
    for value in ["5", "false", "null", "{}"] {
        let d = rejected::<PoiType>(&forge_with(&format!(r#""tags": [{value}]"#)));
        assert_eq!(
            names(d.iter(), Severity::Error),
            ["core/invalid_type"],
            "{value}"
        );
    }
}

#[test]
fn tags_that_are_not_an_array_is_a_type_error() {
    for value in [r#""test:civic""#, "null", "5", "{}"] {
        type_error(
            &forge_with(&format!(r#""tags": {value}"#)),
            "core/invalid_type",
            "minecraft:poi_block/tags",
        );
    }
}

#[test]
fn a_tag_name_of_word_colon_word_is_taken() {
    for name in GOOD_NAMES {
        let loaded = loads::<PoiType>(&forge_with(&format!(r#""tags": ["{name}"]"#)));
        assert_eq!(loaded.tags(), [PoiTagId::parse(*name)]);
    }
}

#[test]
fn a_tag_name_that_is_not_word_colon_word_is_refused_at_its_entry() {
    for name in BAD_NAMES {
        let name = name.replace('\n', "\\n");
        type_error(
            &forge_with(&format!(r#""tags": ["test:civic", "{name}"]"#)),
            "core/invalid_value",
            "minecraft:poi_block/tags/1",
        );
    }
}

#[test]
fn tickets_from_0_to_255_are_taken() {
    for (value, expected) in [("0", 0), ("1", 1), ("255", 255)] {
        let loaded = loads::<PoiType>(&forge_with(&format!(r#""tickets": {value}"#)));
        assert_eq!(loaded.tickets(), expected);
        assert_eq!(loaded.tickets, Some(expected));
        assert!(loaded.diagnostics().is_empty());
    }
}

#[test]
fn tickets_outside_0_to_255_are_an_invalid_value() {
    for value in ["256", "-1", "1000", "-256", "4294967296"] {
        type_error(
            &forge_with(&format!(r#""tickets": {value}"#)),
            "core/invalid_value",
            "minecraft:poi_block/tickets",
        );
    }
}

#[test]
fn tickets_that_are_not_an_integer_are_a_type_error() {
    for value in ["1.5", r#""3""#, "true", "null", "[1]", "{}"] {
        type_error(
            &forge_with(&format!(r#""tickets": {value}"#)),
            "core/invalid_type",
            "minecraft:poi_block/tickets",
        );
    }
}

#[test]
fn a_usable_distance_from_0_to_255_is_taken() {
    for (value, expected) in [("0", 0), ("1", 1), ("255", 255)] {
        let loaded = loads::<PoiType>(&forge_with(&format!(r#""usable_distance": {value}"#)));
        assert_eq!(loaded.usable_distance(), expected);
        assert_eq!(loaded.usable_distance, Some(expected));
        assert!(loaded.diagnostics().is_empty());
    }
}

#[test]
fn a_usable_distance_outside_0_to_255_is_an_invalid_value() {
    for value in ["256", "300", "-1"] {
        type_error(
            &forge_with(&format!(r#""usable_distance": {value}"#)),
            "core/invalid_value",
            "minecraft:poi_block/usable_distance",
        );
    }
}

#[test]
fn a_usable_distance_that_is_not_an_integer_is_a_type_error() {
    for value in ["2.5", r#""1""#, "false", "null"] {
        type_error(
            &forge_with(&format!(r#""usable_distance": {value}"#)),
            "core/invalid_type",
            "minecraft:poi_block/usable_distance",
        );
    }
}

#[test]
fn an_unknown_member_of_a_type_is_refused() {
    type_error(
        &block(
            r#"{"description": {"identifier": "test:forge", "name": "x"}, "blocks": ["minecraft:anvil"]}"#,
        ),
        "core/unrecognized_field",
        "minecraft:poi_block/description/name",
    );
    // A member named like nothing the struct has, `extra` included.
    type_error(
        &forge_with(r#""extra": 1"#),
        "core/unrecognized_field",
        "minecraft:poi_block/extra",
    );
    // A member of the tag document is unknown to the type.
    type_error(
        &forge_with(r#""children": []"#),
        "core/unrecognized_field",
        "minecraft:poi_block/children",
    );
}

#[test]
fn two_unknown_members_are_two_errors() {
    let d = rejected::<PoiType>(&forge_with(r#""radius": 2, "range": 3"#));
    assert_eq!(
        errors_at(&d),
        [
            (
                "core/unrecognized_field",
                "minecraft:poi_block/radius".to_owned()
            ),
            (
                "core/unrecognized_field",
                "minecraft:poi_block/range".to_owned()
            )
        ]
    );
}

#[test]
fn every_failed_pattern_of_a_document_is_reported() {
    let d = rejected::<PoiType>(&block(
        r#"{"description": {"identifier": "forge"}, "blocks": ["anvil", "minecraft:bell", "b-ell"], "tags": ["Village"]}"#,
    ));
    assert_eq!(
        errors_at(&d),
        [
            (
                "core/invalid_value",
                "minecraft:poi_block/description/identifier".to_owned()
            ),
            (
                "core/invalid_value",
                "minecraft:poi_block/blocks/0".to_owned()
            ),
            (
                "core/invalid_value",
                "minecraft:poi_block/blocks/2".to_owned()
            ),
            (
                "core/invalid_value",
                "minecraft:poi_block/tags/0".to_owned()
            ),
        ]
    );
}

/// A non-string entry anywhere in a list keeps the typed parse away, so it is reported once,
/// whatever follows it.
#[test]
fn a_non_string_block_is_one_type_error_whatever_follows_it() {
    let d = rejected::<PoiType>(&block_of("test:forge", "", r#"[5, "minecraft:anvil"]"#));
    assert_eq!(
        errors_at(&d),
        [(
            "core/invalid_type",
            "minecraft:poi_block/blocks/0".to_owned()
        )]
    );
}

#[test]
fn a_non_string_type_tag_is_one_type_error_whatever_follows_it() {
    let d = rejected::<PoiType>(&block_of(
        "test:forge",
        r#""tags": [{}, "test:civic"],"#,
        r#"["minecraft:anvil"]"#,
    ));
    assert_eq!(
        errors_at(&d),
        [("core/invalid_type", "minecraft:poi_block/tags/0".to_owned())]
    );
}

#[test]
fn a_non_string_parent_or_child_is_a_type_error_at_each_entry() {
    for member in ["children", "parents"] {
        let d = rejected::<PoiTag>(&tag_of(
            "test:civic",
            &format!(r#", "{member}": [[], "test:a", true, "test:b"]"#),
        ));
        assert_eq!(
            errors_at(&d),
            [
                ("core/invalid_type", format!("minecraft:poi_tag/{member}/0")),
                ("core/invalid_type", format!("minecraft:poi_tag/{member}/2")),
            ]
        );
    }
}

#[test]
fn an_empty_tags_list_keeps_its_presence() {
    let loaded = loads::<PoiType>(&forge_with(r#""tags": []"#));
    assert_eq!(loaded.tags, Some(Vec::new()));
    assert!(loaded.tags().is_empty());
    assert!(loaded.diagnostics().is_empty());
}

#[test]
fn a_new_type_has_the_documented_defaults() {
    let forge = PoiType::new(
        PoiTypeId::from_static("test:forge"),
        vec![BlockId::from_static("minecraft:anvil")],
    );
    assert_eq!(forge.tickets(), 0);
    assert_eq!(forge.usable_distance(), 1);
    assert!(forge.tags().is_empty());
    assert_eq!(
        (forge.tickets, forge.usable_distance, forge.tags.clone()),
        (None, None, None)
    );
    let set = PoiType {
        tickets: Some(7),
        usable_distance: Some(0),
        tags: Some(vec![PoiTagId::from_static("test:civic")]),
        ..forge
    };
    assert_eq!((set.tickets(), set.usable_distance()), (7, 0));
    assert_eq!(set.tags(), [PoiTagId::from_static("test:civic")]);
}

// ---- the struct's own parse -----------------------------------------------------------------

#[test]
fn the_struct_parse_gives_no_value_after_a_pattern_miss_in_a_type() {
    let (value, d) = parse_struct::<PoiType>(
        "minecraft:poi_block",
        r#"{"description": {"identifier": "forge"}, "blocks": ["minecraft:anvil"]}"#,
    );
    assert!(value.is_none(), "a pattern miss");
    assert_eq!(names(d.iter(), Severity::Error), ["core/invalid_value"]);
}

#[test]
fn the_struct_parse_gives_no_value_after_a_pattern_miss_in_a_tag_list() {
    let (value, d) = parse_struct::<PoiTag>(
        "minecraft:poi_tag",
        r#"{"description": {"identifier": "test:civic"}, "parents": ["Village"]}"#,
    );
    assert!(value.is_none(), "a pattern miss in a list");
    assert_eq!(names(d.iter(), Severity::Error), ["core/invalid_value"]);
}

/// An unknown member is the struct's warning; the slice's mask makes it the loader's error.
#[test]
fn an_unknown_member_is_the_structs_warning_and_the_loaders_error() {
    let (value, d) = parse_struct::<PoiType>(
        "minecraft:poi_block",
        r#"{"description": {"identifier": "test:forge"}, "blocks": ["minecraft:anvil"], "radius": 2}"#,
    );
    assert!(value.is_some(), "an unknown member alone");
    assert_eq!(
        names(d.iter(), Severity::Warning),
        ["core/unrecognized_field"]
    );
    let d = rejected::<PoiType>(&block(
        r#"{"description": {"identifier": "test:forge"}, "blocks": ["minecraft:anvil"], "radius": 2}"#,
    ));
    assert_eq!(
        names(d.iter(), Severity::Error),
        ["core/unrecognized_field"]
    );
}

#[test]
fn the_struct_parse_of_a_clean_payload_gives_a_value_and_no_finding() {
    let (value, d) = parse_struct::<PoiTag>(
        "minecraft:poi_tag",
        r#"{"description": {"identifier": "test:civic"}, "parents": ["test:town"]}"#,
    );
    assert!(value.is_some() && d.is_empty());
}

// ---- minecraft:poi_tag ----------------------------------------------------------------------

#[test]
fn a_tag_without_a_description_is_rejected() {
    for payload in ["{}", r#"{"parents": []}"#] {
        let d = rejected::<PoiTag>(&tag(payload));
        assert_eq!(
            names(d.iter(), Severity::Error),
            ["core/missing_required_field"],
            "{payload}"
        );
    }
}

#[test]
fn a_tag_without_an_identifier_is_rejected() {
    let d = rejected::<PoiTag>(&tag(r#"{"description": {}}"#));
    assert_eq!(
        names(d.iter(), Severity::Error),
        ["core/missing_required_field"]
    );
}

#[test]
fn a_tag_identifier_of_word_colon_word_is_taken() {
    for name in GOOD_NAMES {
        let loaded = loads::<PoiTag>(&tag_of(name, ""));
        assert_eq!(loaded.description.identifier.as_str(), *name);
    }
}

#[test]
fn a_tag_identifier_that_is_not_word_colon_word_is_refused() {
    for name in BAD_NAMES {
        tag_error(
            &tag_of(&name.replace('\n', "\\n"), ""),
            "core/invalid_value",
            "minecraft:poi_tag/description/identifier",
        );
    }
}

#[test]
fn a_tag_identifier_that_is_not_a_string_is_a_type_error() {
    let d = rejected::<PoiTag>(&tag(r#"{"description": {"identifier": 5}}"#));
    assert_eq!(names(d.iter(), Severity::Error), ["core/invalid_type"]);
}

#[test]
fn a_parent_or_child_that_is_not_a_string_is_a_type_error() {
    for member in ["parents", "children"] {
        for value in ["5", "true", "null", "{}"] {
            let d = rejected::<PoiTag>(&tag_of(
                "test:civic",
                &format!(r#", "{member}": [{value}]"#),
            ));
            assert_eq!(
                names(d.iter(), Severity::Error),
                ["core/invalid_type"],
                "{member} {value}"
            );
        }
    }
}

#[test]
fn parents_or_children_that_are_not_an_array_are_a_type_error() {
    for member in ["parents", "children"] {
        for value in [r#""test:a""#, "null", "5", "{}"] {
            tag_error(
                &tag_of("test:civic", &format!(r#", "{member}": {value}"#)),
                "core/invalid_type",
                &format!("minecraft:poi_tag/{member}"),
            );
        }
    }
}

#[test]
fn a_parent_or_child_name_of_word_colon_word_is_taken() {
    for member in ["parents", "children"] {
        for name in GOOD_NAMES {
            loads::<PoiTag>(&tag_of(
                "test:civic",
                &format!(r#", "{member}": ["{name}"]"#),
            ));
        }
    }
}

#[test]
fn a_parent_or_child_name_that_is_not_word_colon_word_is_refused_at_its_entry() {
    for member in ["parents", "children"] {
        for name in BAD_NAMES {
            let name = name.replace('\n', "\\n");
            tag_error(
                &tag_of(
                    "test:civic",
                    &format!(r#", "{member}": ["test:a", "{name}"]"#),
                ),
                "core/invalid_value",
                &format!("minecraft:poi_tag/{member}/1"),
            );
        }
    }
}

#[test]
fn an_unknown_member_of_a_tag_is_refused() {
    tag_error(
        &tag_of("test:civic", r#", "blocks": []"#),
        "core/unrecognized_field",
        "minecraft:poi_tag/blocks",
    );
    tag_error(
        &tag(r#"{"description": {"identifier": "test:civic", "note": 1}}"#),
        "core/unrecognized_field",
        "minecraft:poi_tag/description/note",
    );
    tag_error(
        &tag_of("test:civic", r#", "extra": {}"#),
        "core/unrecognized_field",
        "minecraft:poi_tag/extra",
    );
}

#[test]
fn a_new_tag_has_no_edges() {
    let civic = PoiTag::new(PoiTagId::from_static("test:civic"));
    assert!(civic.parents().is_empty() && civic.children().is_empty());
    assert_eq!(
        (civic.parents.clone(), civic.children.clone()),
        (None, None)
    );
    let wired = PoiTag {
        parents: Some(vec![PoiTagId::from_static("test:town")]),
        children: Some(vec![PoiTagId::from_static("test:job")]),
        ..civic
    };
    assert_eq!(wired.parents(), [PoiTagId::from_static("test:town")]);
    assert_eq!(wired.children(), [PoiTagId::from_static("test:job")]);
}
