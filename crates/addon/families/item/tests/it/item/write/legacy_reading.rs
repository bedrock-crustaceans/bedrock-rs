//! The legacy reading of a component-based item (`LegacyItemData`): every member the legacy
//! reader takes is in the written text, or the load says at the member that it is not, with
//! the code and severity pinned, through the newest writer (the item upgraded) and the writer
//! of the file's own struct (the item as it was read).

use bedrock_addon_core::document::JsonDocument;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_item::Item;

use super::super::common::*;

/// The names of the fields of `LegacyItemData`, from its `Debug`.
fn fields() -> Vec<String> {
    let debug = format!("{:?}", bedrock_addon_family_item::LegacyItemData::default());
    let body = debug
        .strip_prefix("LegacyItemData { ")
        .and_then(|rest| rest.strip_suffix(" }"))
        .expect("the Debug of a struct");
    let mut fields = Vec::new();
    let (mut depth, mut start) = (0usize, 0);
    for (index, c) in body.char_indices() {
        match c {
            '{' | '[' | '(' => depth += 1,
            '}' | ']' | ')' => depth -= 1,
            ':' if depth == 0 && body[index..].starts_with(": ") => {
                if let Some(name) = body[start..index].rsplit(", ").next() {
                    fields.push(name.to_owned());
                }
                start = index;
            }
            _ => {}
        }
    }
    fields
}

/// What becomes of one member of the legacy reading when the item is written.
enum Kept {
    /// The written text has it: this text is in what the document is written as.
    Written(&'static str),
    /// The load says, at this member, that the written text does not have it.
    Told(&'static str, &'static str),
    /// Nothing of the file is in it: why.
    Derived(&'static str),
}

use Kept::{Derived, Told, Written};

/// A row of [`LEGACY_ROWS`]: field, version, allow-listed, components (or a description member),
/// what becomes of it.
type Row = (&'static str, &'static str, bool, &'static str, Kept);

/// What becomes of each member of the legacy reading, one row per field of `LegacyItemData`.
const LEGACY_ROWS: &[Row] = &[
    (
        "format",
        "",
        false,
        "",
        Derived("which of the two formats the item is written in"),
    ),
    (
        "format_item",
        "",
        false,
        "",
        Derived(
            "the legacy document, written whole (the round trips of a new item and of a 1.10 document)",
        ),
    ),
    (
        "left_empty_by_the_load",
        "",
        false,
        "",
        Derived(
            "a mark of the load; the writer refuses the item (an item of custom components alone)",
        ),
    ),
    (
        "expressions",
        "",
        false,
        "",
        Derived("the compiled Molang of members that are written where they are"),
    ),
    // (at 1.26.30 an unknown description member rejects the item)
    (
        "category",
        "1.21.90",
        false,
        "description:\"category\": \"Nature\"",
        Written(r#""category": "Nature""#),
    ),
    (
        "category",
        "1.20.0",
        true,
        "description:\"category\": \"Nature\"",
        Told("core/invalid_value", "minecraft:item/description/category"),
    ),
    (
        "block",
        "1.26.30",
        false,
        r#""minecraft:block": "minecraft:stone""#,
        Written(r#""minecraft:block": "minecraft:stone""#),
    ),
    (
        "block",
        "1.20.0",
        true,
        r#""minecraft:block": "minecraft:stone""#,
        Written(r#""minecraft:block": "minecraft:stone""#),
    ),
    (
        "mining_speed",
        "1.20.0",
        true,
        r#""minecraft:mining_speed": 2"#,
        Told(
            "core/dropped_field",
            "minecraft:item/components/minecraft:mining_speed",
        ),
    ),
    (
        "mining_speed",
        "1.26.30",
        false,
        r#""minecraft:mining_speed": 2"#,
        Told(
            "item/mining_speed_deprecated",
            "minecraft:item/components/minecraft:mining_speed",
        ),
    ),
    (
        "frame_count",
        "1.26.30",
        false,
        r#""minecraft:frame_count": 3"#,
        Written(r#""minecraft:frame_count": 3"#),
    ),
    (
        "frame_count",
        "1.20.0",
        true,
        r#""minecraft:frame_count": 3"#,
        Written(r#""minecraft:frame_count": 3"#),
    ),
    (
        "creative_category",
        "1.20.0",
        true,
        r#""minecraft:creative_category": {"parent": "x"}"#,
        Told(
            "core/dropped_field",
            "minecraft:item/components/minecraft:creative_category",
        ),
    ),
    (
        "creative_category",
        "1.26.30",
        false,
        r#""minecraft:creative_category": {"parent": "x"}"#,
        Told(
            "item/creative_category_deprecated",
            "minecraft:item/components/minecraft:creative_category",
        ),
    ),
    (
        "tags",
        "1.20.0",
        true,
        r#""tag:a": {}"#,
        Written(r#""minecraft:tags": { "tags": [ "a" ] }"#),
    ),
    (
        "tags",
        "1.26.30",
        false,
        r#""tag:a": {}"#,
        Told("item/tag_deprecated", "minecraft:item/components/tag:a"),
    ),
    (
        "is_glint",
        "1.20.0",
        true,
        r#""minecraft:foil": true"#,
        Told(
            "core/dropped_field",
            "minecraft:item/components/minecraft:foil",
        ),
    ),
    (
        "is_glint",
        "1.26.30",
        false,
        r#""minecraft:foil": true"#,
        Told(
            "item/foil_deprecated",
            "minecraft:item/components/minecraft:foil",
        ),
    ),
    (
        "seed",
        "1.16.100",
        true,
        r#""minecraft:seed": {"crop_result": "a"}"#,
        Told(
            "core/dropped_field",
            "minecraft:item/components/minecraft:seed",
        ),
    ),
    (
        "seed",
        "1.26.30",
        false,
        r#""minecraft:seed": {"crop_result": "a"}"#,
        Told(
            "item/seed_deprecated",
            "minecraft:item/components/minecraft:seed",
        ),
    ),
    (
        "shared",
        "1.26.30",
        false,
        r#""minecraft:use_duration": 1.6"#,
        Written(r#""minecraft:use_duration": 1.6"#),
    ),
    (
        "shared",
        "1.20.0",
        true,
        r#""minecraft:use_modifiers": {"use_duration": 1.6, "movement_modifier": 0.5}"#,
        Told(
            "core/dropped_field",
            "minecraft:item/components/minecraft:use_modifiers",
        ),
    ),
    (
        "held_in_shared_alone",
        "",
        false,
        "",
        Derived("a mark of the newest parse: which keys of `shared` the writer writes"),
    ),
];

/// The table has a row for every field of `LegacyItemData`, in its order, so a field added
/// later fails here until it has one.
#[test]
fn every_field_of_the_legacy_reading_has_a_row_of_what_becomes_of_it() {
    let mut named: Vec<&str> = LEGACY_ROWS.iter().map(|row| row.0).collect();
    named.dedup();
    assert_eq!(
        named,
        fields(),
        "a row for every field of `LegacyItemData`, in its order"
    );
}

/// Every member of the legacy reading of a component-based item is written back, or the load
/// says at the member of the file that it is not.
#[test]
fn every_member_of_the_legacy_reading_is_written_or_told() {
    for (field, version, listed, member, kept) in LEGACY_ROWS {
        let (description, components) = match member.strip_prefix("description:") {
            Some(member) => (format!(", {member}"), String::new()),
            None => (String::new(), format!("{member}, ")),
        };
        let cx = if *listed {
            allowlisted()
        } else {
            third_party()
        };
        match kept {
            Derived(why) => assert!(!why.is_empty()),
            Written(text) => {
                // Kept: in the newest writer's text, or, for a member the strict 1.26.50 format
                // does not bind, in the payload the item holds, where the newest writer refuses
                // it.
                let document = loads(&legacy_probe(version, &description, &components), &cx);
                let written = document
                    .to_json()
                    .unwrap_or_else(|_| newest_payload(&document));
                let line = written.split_whitespace().collect::<Vec<_>>().join(" ");
                assert!(line.contains(text), "{field} at {version}: {line}");
            }
            Told(code, at) => {
                // The game discards a `seed` at 1.16.100 too (an information). A member the
                // library does not carry is an information of ours (the steps' notes); a
                // deprecated member is the game's level-3 line with the item kept (a kept
                // error), an unknown one its level-2 line (a warning).
                use bedrock_addon_core::diagnostic::Severity;
                let severity = match *code {
                    "item/mining_speed_deprecated"
                    | "item/creative_category_deprecated"
                    | "item/tag_deprecated"
                    | "item/foil_deprecated" => Severity::Error,
                    // (`seed`'s is the level-2 `upgradeJson` line)
                    "item/seed_deprecated"
                    | "core/unrecognized_field"
                    | "core/member_not_kept"
                    | "core/member_not_kept_worded" => Severity::Warning,
                    _ => Severity::Info,
                };
                let document = loads(&legacy_probe(version, &description, &components), &cx);
                assert!(
                    document.diagnostics().iter().any(|f| f.code.id() == *code
                        && f.severity == severity
                        && f.location.json_path.to_string() == *at),
                    "{field} at {version}: no {code} at {at} in {:?}",
                    document.diagnostics()
                );
            }
        }
    }
}

/// An item document with `description` members after the identifier and `components` before
/// a registered component.
fn legacy_probe(version: &str, description: &str, components: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:item": {{"description": {{"identifier": "demo:x"{description}}}, "components": {{{components}"minecraft:max_stack_size": 16}}}}}}"#
    )
}

/// Every format version with a struct of its own, oldest first.
const VERSIONS: &[&str] = &[
    "1.16.100", "1.19.83", "1.20.0", "1.20.10", "1.20.20", "1.20.30", "1.20.40", "1.20.50",
    "1.20.60", "1.20.80", "1.21.10", "1.21.30", "1.21.40", "1.21.50", "1.21.60", "1.21.80",
    "1.21.90", "1.21.110", "1.26.0", "1.26.30",
];

/// The members the legacy reader takes: the field of `LegacyItemData` it fills, where it is
/// (`description:` or a key of `components`), its JSON, and a text that is in a written
/// document exactly when the value is.
const MEMBERS: &[(&str, &str, &str, &str)] = &[
    ("category", "description:category", r#""Nature""#, "Nature"),
    (
        "block",
        "minecraft:block",
        r#""minecraft:stone""#,
        "minecraft:stone",
    ),
    ("mining_speed", "minecraft:mining_speed", "2.625", "2.625"),
    ("frame_count", "minecraft:frame_count", "37", "37"),
    (
        "creative_category",
        "minecraft:creative_category",
        r#"{"parent": "zz.parent"}"#,
        "zz.parent",
    ),
    ("tags", "tag:zz_tag", "{}", "zz_tag"),
    ("is_glint", "minecraft:foil", "true", "minecraft:foil"),
    (
        "seed",
        "minecraft:seed",
        r#"{"crop_result": "zz:crop"}"#,
        "zz:crop",
    ),
    // (A whole number of ticks: the game holds the duration in ticks.)
    ("shared", "minecraft:use_duration", "1.65", "1.65"),
    ("shared", "minecraft:rarity", r#""epic""#, "epic"),
    (
        "shared",
        "minecraft:use_modifiers",
        r#"{"use_duration": 1.65, "movement_modifier": 0.375}"#,
        "0.375",
    ),
    (
        "shared",
        "minecraft:hover_text_color",
        r#""light_purple""#,
        "light_purple",
    ),
    (
        "shared",
        "minecraft:use_animation",
        r#""crossbow""#,
        "crossbow",
    ),
    (
        "shared",
        "minecraft:enchantable",
        r#"{"slot": "bow", "value": 13}"#,
        "13",
    ),
    (
        "shared",
        "minecraft:interact_button",
        r#""zz button""#,
        "zz button",
    ),
    ("shared", "minecraft:damage", "13", "13"),
    (
        "shared",
        "minecraft:stacked_by_data",
        "true",
        "stacked_by_data",
    ),
    (
        "shared",
        "minecraft:should_despawn",
        "false",
        "should_despawn",
    ),
    (
        "shared",
        "minecraft:liquid_clipped",
        "true",
        "liquid_clipped",
    ),
    ("shared", "minecraft:hand_equipped", "true", "hand_equipped"),
    // (With its quotes: the key, which `is_glint` of every item's `Debug` is not.)
    ("shared", "minecraft:glint", "true", "\"minecraft:glint\""),
    (
        "shared",
        "minecraft:can_destroy_in_creative",
        "false",
        "can_destroy_in_creative",
    ),
    (
        "shared",
        "minecraft:allow_off_hand",
        "true",
        "allow_off_hand",
    ),
];

fn document(version: &str, at: &str, json: &str) -> String {
    let (description, components) = match at.strip_prefix("description:") {
        Some(member) => (format!(r#", "{member}": {json}"#), String::new()),
        None => (String::new(), format!(r#""{at}": {json}, "#)),
    };
    format!(
        r#"{{"format_version": "{version}", "minecraft:item": {{"description": {{"identifier": "demo:x"{description}}}, "components": {{{components}"minecraft:max_stack_size": 16, "minecraft:icon": "zz_icon"}}}}}}"#
    )
}

/// What becomes of the member: `written` (the text has it, and the text read back by
/// `reread` holds it), or what the load tells at it, or `LOST`.
fn outcome(
    diagnostics: &bedrock_addon_core::diagnostic::Diagnostics,
    written: Result<String, bedrock_addon_json::EncodeError>,
    reread: &dyn Fn(&str) -> Option<String>,
    at: &str,
    token: &str,
) -> String {
    let member = at.strip_prefix("description:").unwrap_or(at);
    let told: Vec<String> = diagnostics
        .iter()
        .filter(|f| {
            f.location.json_path.segments().any(|segment| {
                matches!(segment, bedrock_addon_json::JsonPathSegment::Key(key) if key == member)
            })
        })
        .map(|f| format!("{} {:?}", f.code.id(), f.severity))
        .collect();
    match written {
        Ok(text) if text.contains(token) => {
            // In the text is not enough: the reader of that text must hold it.
            match reread(&text) {
                // (`foil` is held as the flag it sets, not under its key.)
                Some(held)
                    if held.contains(token)
                        || (token == "minecraft:foil" && held.contains("is_glint: Some(true)")) => {
                }
                Some(_) => return "LOST (written where no reader takes it)".to_owned(),
                None => return "LOST (the written text does not load)".to_owned(),
            }
            if told.is_empty() {
                "written".to_owned()
            } else {
                format!("written, told {}", told.join(" + "))
            }
        }
        Ok(_) if !told.is_empty() => format!("told {}", told.join(" + ")),
        Ok(_) => "LOST".to_owned(),
        Err(_) => "refused".to_owned(),
    }
}

/// The outcomes of one member over the versions in the context `cx`, as bands:
/// `from version: newest | as read`.
fn bands(
    cx: &bedrock_addon_core::load::LoadContext,
    at: &str,
    json: &str,
    token: &str,
) -> Vec<String> {
    let path = PackPath::new("items/x.json").unwrap();
    let newest_again = |text: &str| load(text, cx).ok().map(|d| format!("{:?}", d.value()));
    let as_read_again = |text: &str| {
        Item::parse_as_written(&path, text.as_bytes(), cx)
            .ok()
            .map(|d| format!("{:?}", d.value()))
    };
    let mut out: Vec<String> = Vec::new();
    let mut last = String::new();
    for version in VERSIONS {
        let text = document(version, at, json);
        let newest = match load(&text, cx) {
            Ok(document) => outcome(
                document.diagnostics(),
                document.to_json(),
                &newest_again,
                at,
                token,
            ),
            Err(_) => "rejected".to_owned(),
        };
        let as_read = match Item::parse_as_written(&path, text.as_bytes(), cx) {
            Ok(document) => outcome(
                document.diagnostics(),
                document.to_json(),
                &as_read_again,
                at,
                token,
            ),
            Err(_) => "rejected".to_owned(),
        };
        let now = format!("{newest} | {as_read}");
        if now != last {
            out.push(format!("{version}: {now}"));
            last = now;
        }
    }
    out
}

/// The fields of `LegacyItemData` that are no row of the table: `format` and `format_item`
/// are what a document of the legacy item format fills (it has no components to audit by
/// version; `a_legacy_format_item_is_written_whole_by_both_writers` holds them), the two
/// marks are set by the load, and `expressions` is the compiled Molang of members that are
/// written where they are.
const DERIVED: &[&str] = &[
    "format",
    "format_item",
    "left_empty_by_the_load",
    "expressions",
    "held_in_shared_alone",
];

/// Every field of the struct is a row of the audit or is named as derived: a field added later
/// fails here until it is one or the other.
#[test]
fn every_field_of_the_legacy_reading_has_a_row_or_a_reason_in_the_audit() {
    let mut covered: Vec<&str> = MEMBERS
        .iter()
        .map(|row| row.0)
        .chain(DERIVED.iter().copied())
        .collect();
    covered.sort_unstable();
    covered.dedup();
    let mut of_the_struct = fields();
    of_the_struct.sort();
    assert_eq!(
        covered, of_the_struct,
        "a row or a reason for every field of `LegacyItemData`"
    );
}

/// The audit over every format version, in an allow-listed and a third-party pack: no member
/// is lost in silence, and each outcome is the one pinned.
#[test]
fn every_member_of_the_legacy_reading_is_written_or_told_by_both_writers_at_every_version() {
    let mut lost = Vec::new();
    let mut found = Vec::new();
    for (context, cx) in [
        ("allow-listed", allowlisted()),
        ("third-party", third_party()),
    ] {
        for (field, at, json, token) in MEMBERS {
            for band in bands(&cx, at, json, token) {
                let line = format!("{context}: {field} `{at}` {band}");
                if line.contains("LOST") {
                    lost.push(line.clone());
                }
                found.push(line);
            }
        }
    }
    for line in &found {
        println!("    {line:?},");
    }
    assert!(lost.is_empty(), "lost in silence:\n{}", lost.join("\n"));
    let found: Vec<&str> = found.iter().map(String::as_str).collect();
    assert_eq!(found, EXPECTED);
}

/// What becomes of each member in each context, by the version the outcome starts at:
/// `newest | as read`. (A third-party component-based item below 1.20.0 is rejected.)
const EXPECTED: &[&str] = &[
    "allow-listed: category `description:category` 1.16.100: told core/invalid_value Info | written",
    "allow-listed: category `description:category` 1.20.20: told core/dropped_field Info | written",
    "allow-listed: category `description:category` 1.20.60: written, told core/unrecognized_field Warning + core/invalid_value Info | written, told core/unrecognized_field Warning",
    "allow-listed: category `description:category` 1.21.60: refused | written, told core/unrecognized_field Warning",
    "allow-listed: category `description:category` 1.21.110: written, told core/unrecognized_field Warning + core/invalid_value Info | written, told core/unrecognized_field Warning",
    "allow-listed: category `description:category` 1.26.30: rejected | rejected",
    "allow-listed: block `minecraft:block` 1.16.100: written | written",
    "allow-listed: mining_speed `minecraft:mining_speed` 1.16.100: told core/dropped_field Info | written",
    "allow-listed: mining_speed `minecraft:mining_speed` 1.20.30: told item/mining_speed_deprecated Error | told item/mining_speed_deprecated Error",
    "allow-listed: frame_count `minecraft:frame_count` 1.16.100: written | written",
    "allow-listed: creative_category `minecraft:creative_category` 1.16.100: told core/dropped_field Info | written",
    "allow-listed: creative_category `minecraft:creative_category` 1.20.20: told item/creative_category_deprecated Error | told item/creative_category_deprecated Error",
    "allow-listed: tags `tag:zz_tag` 1.16.100: written | written",
    "allow-listed: tags `tag:zz_tag` 1.20.50: told item/tag_deprecated Error | told item/tag_deprecated Error",
    "allow-listed: is_glint `minecraft:foil` 1.16.100: told core/dropped_field Info | written",
    "allow-listed: is_glint `minecraft:foil` 1.20.20: told item/foil_deprecated Error | told item/foil_deprecated Error",
    "allow-listed: seed `minecraft:seed` 1.16.100: told core/dropped_field Info | told core/dropped_field Info",
    "allow-listed: seed `minecraft:seed` 1.19.83: told item/seed_deprecated Warning | told item/seed_deprecated Warning",
    "allow-listed: shared `minecraft:use_duration` 1.16.100: written | written",
    "allow-listed: shared `minecraft:rarity` 1.16.100: written | written",
    "allow-listed: shared `minecraft:use_modifiers` 1.16.100: told core/dropped_field Info | written, told core/dropped_field Info",
    "allow-listed: shared `minecraft:use_modifiers` 1.20.50: written | written",
    "allow-listed: shared `minecraft:hover_text_color` 1.16.100: written | written",
    "allow-listed: shared `minecraft:use_animation` 1.16.100: written | written",
    "allow-listed: shared `minecraft:enchantable` 1.16.100: written | written",
    "allow-listed: shared `minecraft:interact_button` 1.16.100: written | written",
    "allow-listed: shared `minecraft:damage` 1.16.100: written | written",
    "allow-listed: shared `minecraft:stacked_by_data` 1.16.100: written | written",
    "allow-listed: shared `minecraft:should_despawn` 1.16.100: written | written",
    "allow-listed: shared `minecraft:liquid_clipped` 1.16.100: written | written",
    "allow-listed: shared `minecraft:hand_equipped` 1.16.100: written | written",
    "allow-listed: shared `minecraft:glint` 1.16.100: written | written",
    "allow-listed: shared `minecraft:can_destroy_in_creative` 1.16.100: written | written",
    "allow-listed: shared `minecraft:allow_off_hand` 1.16.100: written | written",
    "third-party: category `description:category` 1.16.100: rejected | rejected",
    "third-party: category `description:category` 1.20.0: told core/invalid_value Info | written",
    "third-party: category `description:category` 1.20.20: told core/dropped_field Info | written",
    "third-party: category `description:category` 1.20.60: written, told core/unrecognized_field Warning + core/invalid_value Info | written, told core/unrecognized_field Warning",
    "third-party: category `description:category` 1.21.60: refused | written, told core/unrecognized_field Warning",
    "third-party: category `description:category` 1.21.110: written, told core/unrecognized_field Warning + core/invalid_value Info | written, told core/unrecognized_field Warning",
    "third-party: category `description:category` 1.26.30: rejected | rejected",
    "third-party: block `minecraft:block` 1.16.100: rejected | rejected",
    "third-party: block `minecraft:block` 1.20.0: written | written",
    "third-party: mining_speed `minecraft:mining_speed` 1.16.100: rejected | rejected",
    "third-party: mining_speed `minecraft:mining_speed` 1.20.0: told core/dropped_field Info | written",
    "third-party: mining_speed `minecraft:mining_speed` 1.20.30: told item/mining_speed_deprecated Error | told item/mining_speed_deprecated Error",
    "third-party: frame_count `minecraft:frame_count` 1.16.100: rejected | rejected",
    "third-party: frame_count `minecraft:frame_count` 1.20.0: written | written",
    "third-party: creative_category `minecraft:creative_category` 1.16.100: rejected | rejected",
    "third-party: creative_category `minecraft:creative_category` 1.20.0: told core/dropped_field Info | written",
    "third-party: creative_category `minecraft:creative_category` 1.20.20: told item/creative_category_deprecated Error | told item/creative_category_deprecated Error",
    "third-party: tags `tag:zz_tag` 1.16.100: rejected | rejected",
    "third-party: tags `tag:zz_tag` 1.20.0: written | written",
    "third-party: tags `tag:zz_tag` 1.20.50: told item/tag_deprecated Error | told item/tag_deprecated Error",
    "third-party: is_glint `minecraft:foil` 1.16.100: rejected | rejected",
    "third-party: is_glint `minecraft:foil` 1.20.0: told item/foil_ignored Info | told item/foil_ignored Info",
    "third-party: is_glint `minecraft:foil` 1.20.20: told item/foil_deprecated Error | told item/foil_deprecated Error",
    "third-party: seed `minecraft:seed` 1.16.100: rejected | rejected",
    "third-party: seed `minecraft:seed` 1.20.0: told item/seed_deprecated Warning | told item/seed_deprecated Warning",
    "third-party: shared `minecraft:use_duration` 1.16.100: rejected | rejected",
    "third-party: shared `minecraft:use_duration` 1.20.0: written | written",
    "third-party: shared `minecraft:rarity` 1.16.100: rejected | rejected",
    "third-party: shared `minecraft:rarity` 1.20.0: written | written",
    "third-party: shared `minecraft:use_modifiers` 1.16.100: rejected | rejected",
    "third-party: shared `minecraft:use_modifiers` 1.20.0: told core/dropped_field Info | written, told core/dropped_field Info",
    "third-party: shared `minecraft:use_modifiers` 1.20.50: written | written",
    "third-party: shared `minecraft:hover_text_color` 1.16.100: rejected | rejected",
    "third-party: shared `minecraft:hover_text_color` 1.20.0: written | written",
    "third-party: shared `minecraft:use_animation` 1.16.100: rejected | rejected",
    "third-party: shared `minecraft:use_animation` 1.20.0: written | written",
    "third-party: shared `minecraft:enchantable` 1.16.100: rejected | rejected",
    "third-party: shared `minecraft:enchantable` 1.20.0: written | written",
    "third-party: shared `minecraft:interact_button` 1.16.100: rejected | rejected",
    "third-party: shared `minecraft:interact_button` 1.20.0: written | written",
    "third-party: shared `minecraft:damage` 1.16.100: rejected | rejected",
    "third-party: shared `minecraft:damage` 1.20.0: written | written",
    "third-party: shared `minecraft:stacked_by_data` 1.16.100: rejected | rejected",
    "third-party: shared `minecraft:stacked_by_data` 1.20.0: written | written",
    "third-party: shared `minecraft:should_despawn` 1.16.100: rejected | rejected",
    "third-party: shared `minecraft:should_despawn` 1.20.0: written | written",
    "third-party: shared `minecraft:liquid_clipped` 1.16.100: rejected | rejected",
    "third-party: shared `minecraft:liquid_clipped` 1.20.0: written | written",
    "third-party: shared `minecraft:hand_equipped` 1.16.100: rejected | rejected",
    "third-party: shared `minecraft:hand_equipped` 1.20.0: written | written",
    "third-party: shared `minecraft:glint` 1.16.100: rejected | rejected",
    "third-party: shared `minecraft:glint` 1.20.0: written | written",
    "third-party: shared `minecraft:can_destroy_in_creative` 1.16.100: rejected | rejected",
    "third-party: shared `minecraft:can_destroy_in_creative` 1.20.0: written | written",
    "third-party: shared `minecraft:allow_off_hand` 1.16.100: rejected | rejected",
    "third-party: shared `minecraft:allow_off_hand` 1.20.0: written | written",
];
