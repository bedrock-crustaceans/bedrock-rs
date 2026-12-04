//! What format version a block document parses as: the chain of structs and the range each
//! one reads, the floor and the ceiling, pre-releases, the beta literal, a document without a
//! version, and the envelope of the document.

use bedrock_addon_core::diagnostic::Kind;
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::version::ENGINE_VERSION;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::version::FormatVersionInput;
use bedrock_addon_core::versioning::RangeModel;
use bedrock_addon_core::versioning::Selection;
use bedrock_addon_core::versioning::VersionChain;
use bedrock_addon_core::versioning::check_chain;
use bedrock_addon_core::versioning::select;
use bedrock_addon_family_block_server::component::Friction;
use bedrock_addon_family_block_server::history::BlockFamily;
use bedrock_addon_family_block_server::history::BlockHistory;

#[allow(unused_imports)]
use crate::common::*;

/// The chain's versions, in order.
const VERSIONS: [(u16, u16, u16); 16] = [
    (1, 16, 0),
    (1, 16, 100),
    (1, 18, 0),
    (1, 19, 10),
    (1, 19, 20),
    (1, 19, 30),
    (1, 19, 40),
    (1, 19, 80),
    (1, 20, 10),
    (1, 20, 60),
    (1, 21, 30),
    (1, 21, 60),
    (1, 21, 90),
    (1, 26, 0),
    (1, 26, 20),
    (1, 26, 60),
];

/// What `version` selects.
fn selects(version: &str) -> Selection {
    select::<BlockFamily>(&FormatVersionInput::parse(version).expect("a version"))
}

#[test]
fn the_chain_is_contiguous_and_ends_at_1_26_60() {
    const HAS_BETA: bool = <BlockHistory as VersionChain<BlockFamily>>::HAS_BETA;

    check_chain::<BlockFamily>().expect("the chain is well formed");
    let versions: Vec<_> = VERSIONS
        .iter()
        .map(|&(a, b, c)| FormatVersion::new(a, b, c))
        .collect();
    assert_eq!(
        <BlockHistory as VersionChain<BlockFamily>>::VERSIONS,
        versions.as_slice()
    );
    let has_beta = HAS_BETA;
    assert!(!has_beta, "Beta = Infallible");
}

#[test]
fn each_version_selects_the_struct_whose_range_holds_it() {
    for (index, &(a, b, c)) in VERSIONS.iter().enumerate() {
        assert_eq!(selects(&format!("{a}.{b}.{c}")), Selection::Struct(index));
    }
    // Inside a range, up to but excluding the next struct's version.
    assert_eq!(selects("1.19.60"), Selection::Struct(6));
    assert_eq!(selects("1.21.120"), Selection::Struct(12));
    // A pre-release sorts below its release (1.21.60-beta.3 is parsed by v1_21_30).
    assert_eq!(selects("1.21.60-beta.3"), Selection::Struct(10));
    // Stamps from 1.26.20 below 1.26.60 parse as 1.26.20; from 1.26.60 up to the engine as
    // the newest struct; the model closes at the engine.
    assert_eq!(selects("1.26.30"), Selection::Struct(14));
    assert_eq!(selects("1.26.55"), Selection::Struct(14));
    assert_eq!(selects("1.26.59"), Selection::Struct(14));
    assert_eq!(selects(&ENGINE_VERSION.to_string()), Selection::Struct(15));
    assert_eq!(selects("1.26.61"), Selection::Unsupported);
    assert_eq!(selects("1.15.0"), Selection::BelowFloor);
    assert_eq!(
        <BlockFamily as bedrock_addon_core::versioning::Family>::RANGE_MODEL,
        RangeModel::ClosedToEngine
    );
}

#[test]
fn a_prerelease_loads_through_the_struct_below_it_with_an_info() {
    let block = loads(
        &document(
            "1.21.60-beta.3",
            r#"{"description": {"identifier": "demo:x"}, "components": {}}"#,
        ),
        &context(),
    );
    assert_eq!(block.version().parsed_as, FormatVersion::new(1, 21, 30));
    assert!(
        block
            .diagnostics()
            .iter()
            .any(|f| matches!(f.code.id(), "core/prerelease_format_version")
                && f.severity == Severity::Info)
    );
}

// `1.26.20-beta.1` sorts below 1.26.20, so the legacy struct
// reads it from the whole text, as it reads every document below the envelope minimum.
#[test]
fn a_prerelease_of_1_26_20_is_read_from_the_raw_text_by_the_legacy_struct() {
    let block = loads(
        r#"{"format_version": "1.26.20-beta.1", "minecraft:block": {"description": {"identifier": "demo:x"}, "components": {"minecraft:friction": 0.5}}, "x": 1}"#,
        &context(),
    );
    assert_eq!(block.version().parsed_as, FormatVersion::new(1, 26, 0));
    assert_eq!(block.value().description.identifier.as_str(), "demo:x");
    assert!(
        block.components.get::<Friction>().is_some(),
        "the legacy struct read the payload's components"
    );
}

/// From the release 1.26.20 on the envelope is checked: a third root member refuses the
/// document.
#[test]
fn a_third_root_member_of_a_1_26_20_document_is_refused() {
    let d = rejected(
        r#"{"format_version": "1.26.20", "minecraft:block": {"description": {"identifier": "demo:x"}, "components": {}}, "x": 1}"#,
        &context(),
    );
    assert!(
        d.iter()
            .any(|f| matches!(f.code.id(), "core/document_member_count"))
    );
}

/// The block loader has no Beta slice: selection comes before the permission, so `beta` has
/// no parser with or without the Beta APIs.
#[test]
fn the_beta_literal_has_no_struct_whatever_the_beta_apis() {
    let text = document(
        "beta",
        r#"{"description": {"identifier": "demo:x"}, "components": {}}"#,
    );
    let mut cx = context();
    cx.beta_apis = true;
    for cx in [context(), cx] {
        let d = rejected(&text, &cx);
        assert!(
            d.iter()
                .any(|f| matches!(f.code.id(), "core/no_parser_for_version")),
            "{d:#?}"
        );
        assert!(!d.iter().any(|f| f.code.kind() == Kind::Toggle), "{d:#?}");
    }
}

/// The game ignores a third root member of a legacy document silently, on its raw-text path;
/// we tell of it as an unknown member.
#[test]
fn a_third_root_member_of_a_1_20_0_document_is_an_unknown_member() {
    let block = loads(
        r#"{"format_version": "1.20.0", "minecraft:block": {"description": {"identifier": "demo:x"}, "components": {}}, "x": 1}"#,
        &context(),
    );
    assert!(
        block
            .diagnostics()
            .iter()
            .any(|f| matches!(f.code.id(), "core/unrecognized_field"))
    );
}

/// The game has no floor (its 1.19.10 unwraps discard the object-form components); we refuse
/// a document below 1.16.0, in the words of the game's version check.
#[test]
fn a_document_below_1_16_0_is_refused_in_the_game_s_words() {
    let payload = r##"{"description": {"identifier": "demo:x", "is_experimental": true},
        "components": {"minecraft:destroy_time": {"value": 3}, "minecraft:loot": {"table": "loot_tables/x.json"},
                       "minecraft:map_color": {"color": "#ffffff"}}}"##;
    for version in ["1.10.0", "1.12.0", "1.15.0"] {
        let d = rejected(&document(version, payload), &context());
        expect(
            &d,
            |c| matches!(c.id(), "core/use_format_version"),
            Severity::Error,
            "To use block 'demo:x', use json format version 1.16.0 or higher",
        );
    }
}

/// A small block with one component, the payload of the envelope tests.
const FRICTION_PAYLOAD: &str =
    r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:friction": 0.4}}"#;

/// The game refuses a block without a version ("no valid version passed by the caller or
/// found in the input"); we read it as 1.16.0, with an information of ours.
#[test]
fn a_document_without_a_format_version_parses_as_1_16_0() {
    let payload = FRICTION_PAYLOAD;
    let block = loads(&format!(r#"{{"minecraft:block": {payload}}}"#), &context());
    assert_eq!(block.version().parsed_as, FormatVersion::new(1, 16, 0));
    assert_eq!(block.version().effective, FormatVersion::new(1, 16, 0));
    expect_at(
        block.diagnostics(),
        |c| matches!(c.id(), "core/missing_format_version"),
        Severity::Info,
        "",
    );
}

/// A number is read as its text on the document input: `1.26` is 1.26.0, the legacy struct's.
#[test]
fn a_number_format_version_is_read_as_its_text() {
    let payload = FRICTION_PAYLOAD;
    let numeric = loads(
        &format!(r#"{{"format_version": 1.26, "minecraft:block": {payload}}}"#),
        &context(),
    );
    assert_eq!(numeric.version().parsed_as, FormatVersion::new(1, 26, 0));
}

#[test]
fn a_format_version_that_is_no_version_is_malformed() {
    let payload = FRICTION_PAYLOAD;
    for version in [r#""one.two.three""#, "true", "[1, 26]", "[1, 26, -1]"] {
        let text = format!(r#"{{"format_version": {version}, "minecraft:block": {payload}}}"#);
        let d = rejected(&text, &context());
        expect(
            &d,
            |c| matches!(c.id(), "core/malformed_format_version"),
            Severity::Error,
            "Malformed format version",
        );
    }
}

/// An array of three integers reads as the version string.
#[test]
fn an_array_of_three_integers_is_the_format_version() {
    let payload = FRICTION_PAYLOAD;
    let array = loads(
        &format!(r#"{{"format_version": [1, 26, 30], "minecraft:block": {payload}}}"#),
        &context(),
    );
    let string = loads(&document("1.26.30", payload), &context());
    assert_eq!(array.value(), string.value());
}

/// The document `payload` of `version` with a third root member, `extra`.
fn with_a_third_root_member(version: &str, payload: &str) -> String {
    format!(r#"{{"format_version": "{version}", "minecraft:block": {payload}, "extra": {{}}}}"#)
}

#[test]
fn a_third_root_member_of_a_1_26_30_document_is_refused() {
    let third = |version: &str| with_a_third_root_member(version, FRICTION_PAYLOAD);
    let d = rejected(&third("1.26.30"), &context());
    expect(
        &d,
        |c| matches!(c.id(), "core/document_member_count"),
        Severity::Error,
        "A Minecraft Document must have exactly two members: \"format_version\" and a payload member",
    );
}

/// The same member at 1.21.60: an unknown member, the block loads.
#[test]
fn a_third_root_member_of_a_1_21_60_document_is_an_unknown_member() {
    let third = |version: &str| with_a_third_root_member(version, FRICTION_PAYLOAD);
    let block = loads(&third("1.21.60"), &context());
    expect_at(
        block.diagnostics(),
        |c| matches!(c.id(), "core/unrecognized_field"),
        Severity::Info,
        "extra",
    );
}

/// Above the engine version there is no parser, in the game's words.
#[test]
fn a_format_version_above_the_engine_has_no_parser() {
    let payload = FRICTION_PAYLOAD;
    let d = rejected(&document("1.26.61", payload), &context());
    expect(
        &d,
        |c| matches!(c.id(), "core/no_parser_for_version"),
        Severity::Error,
        "unsupported version: no parser available for version 1.26.61",
    );
}

/// The two blocks stamped 1.26.30.
const STAMPED_1_26_30: [&str; 2] = ["shelf_mushroom_1_26_30.json", "red_shrub_1_26_30.json"];

/// A 1.26.30 stamp parses as 1.26.20 and runs the 1.26.20 → 1.26.60 step without a warning.
#[test]
fn a_1_26_30_stamp_parses_as_1_26_20_and_upgrades_without_a_warning() {
    for name in STAMPED_1_26_30 {
        let text = fixture(name);
        let block = loads(&text, &ucf());
        assert_eq!(
            block.version().parsed_as,
            FormatVersion::new(1, 26, 20),
            "{name}"
        );
        // Every document below 1.26.60 runs the 1.26.20 → 1.26.60 step.
        assert!(block.version().upgraded);
        assert_eq!(block.source_format_version, FormatVersion::new(1, 26, 30));
        assert!(
            warnings(block.diagnostics()).is_empty(),
            "{name}: {:#?}",
            brief(block.diagnostics())
        );
    }
}

/// Written back, a 1.26.30 block keeps its stamp and reads back as itself.
#[test]
fn a_1_26_30_block_is_written_with_its_stamp() {
    for name in STAMPED_1_26_30 {
        let block = loads(&fixture(name), &ucf());
        let written: bedrock_addon_json::Value = bedrock_addon_json::from_str_jsonc(
            &bedrock_addon_core::document::Content::to_json(block.value()).unwrap(),
        )
        .unwrap();
        assert_eq!(
            written.as_object().and_then(|o| o.get("format_version")),
            Some(&bedrock_addon_json::Value::from("1.26.30"))
        );
        let reread = loads(&bedrock_addon_json::to_text(&written).unwrap(), &ucf());
        assert_eq!(reread.value(), block.value(), "{name}");
    }
}

/// A block stamped 1.26.20 is the 1.26.30 one but for the source version.
#[test]
fn a_1_26_20_stamp_gives_the_block_of_a_1_26_30_stamp() {
    for name in STAMPED_1_26_30 {
        let text = fixture(name);
        let block = loads(&text, &ucf());
        let older = loads(&text.replacen("\"1.26.30\"", "\"1.26.20\"", 1), &ucf());
        let mut same = older.into_value();
        same.source_format_version = FormatVersion::new(1, 26, 30);
        assert_eq!(&same, block.value(), "{name}");
    }
}

/// An unknown member is a warning up to 1.26.19 and an error from 1.26.20, where the strict
/// slices begin.
#[test]
fn an_unknown_member_is_an_error_from_1_26_20() {
    let with = |version: &str, payload: &str| document(version, payload);
    let colour = r#"{"description": {"identifier": "demo:x", "colour": 1}, "components": {}}"#;
    let block = loads(&with("1.26.19", colour), &context());
    assert!(
        block
            .diagnostics()
            .iter()
            .any(|f| unrecognized_field(&f.code) && f.severity == Severity::Warning)
    );
    let d = rejected(&with("1.26.20", colour), &context());
    assert_eq!(
        errors_at(&d, unrecognized_field, "description/colour").len(),
        1
    );
}

/// A `null` member is read as absent up to 1.26.19 and is a type error from 1.26.20.
#[test]
fn a_null_member_is_a_type_error_from_1_26_20() {
    let with = |version: &str, payload: &str| document(version, payload);
    let null = r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:tick": {"interval_range": [1, 2], "looping": null}}}"#;
    let block = loads(&with("1.26.19", null), &context());
    assert!(!block.diagnostics().iter().any(|f| invalid_type(&f.code)));
    let d = rejected(&with("1.26.20", null), &context());
    assert_eq!(
        errors_at(&d, invalid_type, "components/minecraft:tick/looping").len(),
        1
    );
}

/// `ordered_v1_custom_components` is read up to 1.26.19 and deprecated from 1.26.20.
#[test]
fn ordered_v1_custom_components_is_deprecated_from_1_26_20() {
    let with = |version: &str, payload: &str| document(version, payload);
    let ordered = r#"{"description": {"identifier": "demo:x"}, "components": {}, "ordered_v1_custom_components": []}"#;
    let _ = loads(&with("1.26.19", ordered), &context());
    let d = rejected(&with("1.26.20", ordered), &context());
    assert_eq!(
        errors_at(&d, deprecated, "ordered_v1_custom_components").len(),
        1
    );
}

/// `deprecated_event_handlers` is an unknown member, an information up to 1.26.19 and an error
/// from 1.26.20.
#[test]
fn deprecated_event_handlers_is_refused_from_1_26_20() {
    let with = |version: &str, payload: &str| document(version, payload);
    let handlers = r#"{"description": {"identifier": "demo:x"}, "components": {}, "deprecated_event_handlers": {}}"#;
    let block = loads(&with("1.26.19", handlers), &context());
    assert!(
        block
            .diagnostics()
            .iter()
            .any(|f| unrecognized_field(&f.code) && f.severity == Severity::Info)
    );
    let d = rejected(&with("1.26.20", handlers), &context());
    assert_eq!(
        errors_at(&d, unrecognized_field, "deprecated_event_handlers").len(),
        1
    );
}
