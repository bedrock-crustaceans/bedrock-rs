//! `description.item`: the string form, the object form and its conditions, the key pattern,
//! and which member binds.

use bedrock_addon_core::diagnostic::{Diagnostics, Disposition, Kind, Severity};
use bedrock_addon_core::document::Content;
use bedrock_addon_core::molang::Molang;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_attachable::{Attachable, Condition, ItemBinding};
use bedrock_addon_json::JsonPathSegment;

use crate::common::*;

const ITEM_AT: &str = "minecraft:attachable/description/item";
const NOT_VALID: &str = "core/child_not_valid";
const TYPE_ERROR: &str = "unknown child schema option type.  Allowed types: ";

/// The two versions whose structs declare `item`.
const WITH_ITEM: [&str; 2] = ["1.10.0", "1.26.0"];

fn child(name: &str) -> String {
    format!("child '{name}' not valid here.")
}

/// Requires no finding of `kind`.
#[track_caller]
fn none_of_kind(d: &Diagnostics, kind: Kind) {
    assert!(
        d.iter().all(|f| f.kind() != kind),
        "{}",
        lines(d).join("\n")
    );
}

/// The text of a binding's Molang condition.
fn condition_text(condition: &Condition) -> &str {
    match condition {
        Condition::Molang(source) => source.as_str(),
        other => panic!("{other:?}"),
    }
}

/// A `demo:ghost` of `version` whose `item` is `{ "example:wand": <condition> }`.
fn bound(version: &str, condition: &str) -> String {
    ghost(
        version,
        &format!(r#""item": {{"example:wand": {condition}}}"#),
    )
}

/// The stored condition of `example:wand`.
fn stored(document: &Attachable) -> &Molang {
    match &document.description.own.item {
        Some(ItemBinding::Conditional(members)) => &members["example:wand"],
        other => panic!("{other:?}"),
    }
}

/// `item` is no member of the 1.8.0 struct, in either form.
#[test]
fn item_is_no_member_below_1_10_0() {
    for item in [r#""item": "demo:wand""#, r#""item": {"demo:wand": "1.0"}"#] {
        for version in ["1.8.0", "1.9.9"] {
            let d = rejected(attachable(&ghost(version, item), &cx()));
            expect(&d, NOT_VALID, Severity::Error, &child("item"));
            expect_at(&d, NOT_VALID, Severity::Error, ITEM_AT);
            assert_eq!(d.len(), 1, "{version} {item}");
        }
    }
}

#[test]
fn the_item_string_form_binds_always() {
    let members = r#""item": "example:wand""#;
    for version in WITH_ITEM {
        let document = loaded(attachable(&ghost(version, members), &cx()));
        silent(document.diagnostics());
        let (item, condition) = document.binding().unwrap();
        assert_eq!(item.as_str(), "example:wand");
        assert_eq!(condition, Condition::Always);
        assert!(condition.is_always() && !condition.is_never());
        assert_eq!(
            document.description.own.item,
            Some(ItemBinding::Item("example:wand".to_owned()))
        );
        let item = document.description.own.item.as_ref().unwrap();
        assert_eq!(item.ignored().count(), 0);
    }
}

#[test]
fn the_item_string_form_is_bound_as_written() {
    // Not lower-cased, no `minecraft:` added: vanilla compares bytes.
    for written in ["Minecraft:Bow", "bow", "a:b:c"] {
        let members = format!(r#""item": "{written}""#);
        let document = loaded(attachable(&ghost("1.10.0", &members), &cx()));
        assert_eq!(document.binding().unwrap().0.as_str(), written);
    }
}

#[test]
fn of_several_item_members_the_smallest_key_binds() {
    // Vanilla: std::map<CZString> order (strcmp): the member read is the smallest
    // key by bytes, not the first written; we add an information at each other member.
    let members = r#""item": {"example:b": "1.0", "example:a": "q.is_sneaking"}"#;
    for version in WITH_ITEM {
        let document = loaded(attachable(&ghost(version, members), &cx()));
        let (item, condition) = document.binding().unwrap();
        assert_eq!(item.as_str(), "example:a");
        assert_eq!(condition_text(&condition), "q.is_sneaking");
        expect_at(
            document.diagnostics(),
            "core/dropped_field",
            Severity::Info,
            "minecraft:attachable/description/item/example:b",
        );
        assert_eq!(
            document.diagnostics().at_least(Severity::Warning).count(),
            0
        );
        // Both members are kept as written.
        let item = document.description.own.item.as_ref().unwrap();
        assert!(matches!(item, ItemBinding::Conditional(members) if members.len() == 2));
        assert_eq!(item.ignored().collect::<Vec<_>>(), ["example:b"]);
    }
}

#[test]
fn bytes_decide_which_item_member_binds_and_every_other_is_dropped() {
    // `B` (0x42) sorts before `a` (0x61); three members leave two dropped.
    let members = r#""item": {"example:a": "1.0", "example:c": "1.0", "example:B": "2.0"}"#;
    let document = loaded(attachable(&ghost("1.10.0", members), &cx()));
    assert_eq!(document.binding().unwrap().0.as_str(), "example:B");
    let dropped: Vec<String> = document
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() == "core/dropped_field")
        .map(|f| {
            assert_eq!(f.severity, Severity::Info);
            f.location.json_path.to_string()
        })
        .collect();
    assert_eq!(
        dropped,
        [
            "minecraft:attachable/description/item/example:a",
            "minecraft:attachable/description/item/example:c"
        ]
    );
    // One member: nothing dropped.
    let one = loaded(attachable(
        &ghost("1.10.0", r#""item": {"example:a": "1.0"}"#),
        &cx(),
    ));
    none_of_kind(one.diagnostics(), Kind::UnknownMember(Disposition::Dropped));
}

#[test]
fn an_empty_item_object_is_refused() {
    for version in WITH_ITEM {
        let d = rejected(attachable(&ghost(version, r#""item": {}"#), &cx()));
        expect(
            &d,
            "core/required_child",
            Severity::Error,
            "Required child [a-zA-Z0-9_.:-]+ not found",
        );
        expect_at(&d, "core/required_child", Severity::Error, ITEM_AT);
        assert_eq!(d.len(), 1, "{}", lines(&d).join("\n"));
    }
}

#[test]
fn an_item_of_the_wrong_json_type_is_refused() {
    for version in WITH_ITEM {
        for value in [
            "5",
            "null",
            "[]",
            "true",
            "1.5",
            "-1",
            r#"["example:wand"]"#,
        ] {
            let members = format!(r#""item": {value}"#);
            let d = rejected(attachable(&ghost(version, &members), &cx()));
            expect(
                &d,
                "attachable/unknown_item_type",
                Severity::Error,
                &format!("{TYPE_ERROR}string, object"),
            );
            expect_at(&d, "attachable/unknown_item_type", Severity::Error, ITEM_AT);
            assert_eq!(d.len(), 1, "{value}: {}", lines(&d).join("\n"));
        }
    }
}

/// A number passes the schema and reads as the empty text: never true. The stored value keeps
/// its JSON type; the binding holds vanilla's `asString("")`.
#[test]
fn a_number_item_condition_binds_as_the_empty_text_and_is_noted() {
    for version in WITH_ITEM {
        for number in ["1", "0", "1.5", "-2"] {
            let members = format!(r#""item": {{"example:wand": {number}}}"#);
            let document = loaded(attachable(&ghost(version, &members), &cx()));
            expect_at(
                document.diagnostics(),
                "core/invalid_value",
                Severity::Info,
                "minecraft:attachable/description/item/example:wand",
            );
            assert_eq!(
                document.diagnostics().at_least(Severity::Warning).count(),
                0
            );
            let (item, condition) = document.binding().unwrap();
            assert_eq!(item.as_str(), "example:wand");
            assert_eq!(condition_text(&condition), "");
            assert!(condition.is_never() && !condition.is_always(), "{number}");
        }
    }
    let number = loaded(attachable(&bound("1.10.0", "1"), &cx()));
    assert_eq!(stored(&number), &Molang::Const(1.0));
    // The empty text is not compiled, so not reported as Molang: the information is the one
    // finding.
    none(number.diagnostics(), "core/invalid_molang");
    let told: Vec<_> = number
        .diagnostics()
        .at_least(Severity::Info)
        .map(|f| f.code.id())
        .collect();
    assert_eq!(told, ["core/invalid_value"]);
}

/// A boolean reads as its text and is said nothing about; the stored value keeps its JSON
/// type.
#[test]
fn a_boolean_item_condition_binds_as_its_text() {
    for version in WITH_ITEM {
        for (boolean, text) in [("true", "true"), ("false", "false")] {
            let members = format!(r#""item": {{"example:wand": {boolean}}}"#);
            let document = loaded(attachable(&ghost(version, &members), &cx()));
            clean(document.diagnostics());
            none_of_kind(document.diagnostics(), Kind::InvalidValue);
            let (_, condition) = document.binding().unwrap();
            assert_eq!(condition_text(&condition), text);
            assert!(!condition.is_never());
        }
    }
    let boolean = loaded(attachable(&bound("1.10.0", "true"), &cx()));
    assert_eq!(stored(&boolean), &Molang::Bool(true));
    let (_, condition) = boolean.binding().unwrap();
    assert!(matches!(&condition, Condition::Molang(source) if source.as_str() == "true"));
    none(boolean.diagnostics(), "core/invalid_molang");
}

#[test]
fn only_the_item_member_that_binds_is_noted_as_a_number() {
    // `example:b` is dropped; its number binds nothing and gets no second finding.
    let members = r#""item": {"example:b": 1, "example:a": "q.is_sneaking"}"#;
    let document = loaded(attachable(&ghost("1.10.0", members), &cx()));
    none_of_kind(document.diagnostics(), Kind::InvalidValue);
    // the drop is an information: nothing at warning level
    assert_eq!(
        document.diagnostics().at_least(Severity::Warning).count(),
        0
    );
    // The other way round the number binds.
    let members = r#""item": {"example:b": "q.is_sneaking", "example:a": 1}"#;
    let document = loaded(attachable(&ghost("1.10.0", members), &cx()));
    expect_at(
        document.diagnostics(),
        "core/invalid_value",
        Severity::Info,
        "minecraft:attachable/description/item/example:a",
    );
    assert!(document.binding().unwrap().1.is_never());
}

#[test]
fn an_item_condition_that_is_no_number_boolean_or_string_fails_the_file() {
    // `item` (object form): "null, array, object → unknown child schema option
    // type"; every member is validated, the one that binds or not.
    for version in WITH_ITEM {
        for value in ["null", "[]", "{}", r#"["1.0"]"#] {
            for (members, key) in [
                (
                    format!(r#""item": {{"example:wand": {value}}}"#),
                    "example:wand",
                ),
                (
                    format!(r#""item": {{"example:a": "1.0", "example:b": {value}}}"#),
                    "example:b",
                ),
            ] {
                let d = rejected(attachable(&ghost(version, &members), &cx()));
                expect(
                    &d,
                    "core/unknown_child_option",
                    Severity::Error,
                    &format!("{TYPE_ERROR}molang"),
                );
                expect_at(
                    &d,
                    "core/unknown_child_option",
                    Severity::Error,
                    &format!("{ITEM_AT}/{key}"),
                );
            }
        }
    }
}

#[test]
fn an_item_key_of_another_case_is_kept_as_written_and_loads_clean() {
    // The unresolved reference needs the item index: `bedrock_addon`'s link tests. Loading keeps the
    // binding (which never matches) and says nothing.
    let members = r#""item": {"Minecraft:Bow": "1"}"#;
    let document = loaded(attachable(&ghost("1.10.0", members), &cx()));
    clean(document.diagnostics());
    assert_eq!(document.binding().unwrap().0.as_str(), "Minecraft:Bow");
}

/// `[a-zA-Z0-9_.:-]+` in full: every class.
#[test]
fn every_character_class_of_the_key_pattern_is_accepted() {
    let ok = r#""item": {"aZ09_.:-": "1"}"#;
    clean(loaded(attachable(&ghost("1.10.0", ok), &cx())).diagnostics());
}

/// Each key outside the pattern (and the empty key: the pattern takes one character at
/// least) is the file's one finding: an error at the key, with vanilla's text naming it.
#[test]
fn a_key_outside_the_pattern_is_the_file_s_one_finding_at_the_key() {
    for bad in [
        "",
        "a b",
        "example:wand sword",
        "a/b",
        "a+b",
        "é",
        "wand!",
        "@a",
        "a,b",
    ] {
        for version in WITH_ITEM {
            let members = format!(r#""item": {{"{bad}": "1"}}"#);
            let d = rejected(attachable(&ghost(version, &members), &cx()));
            // The path writes a `/` inside the key as `~1`; the game's text names the key.
            let key = bad.replace('/', "~1");
            assert_eq!(
                lines(&d),
                [format!(
                    "Error {NOT_VALID} {ITEM_AT}/{key} child '{bad}' not valid here."
                )],
                "{version} {bad:?}"
            );
            // The key is one segment of the path, whatever it holds (`a/b` too): the
            // fourth, below `item`.
            let path = &d.iter().next().unwrap().location.json_path;
            assert_eq!(path.len(), 4, "{version} {bad:?}");
            assert_eq!(
                path.segments().last(),
                Some(JsonPathSegment::Key(bad)),
                "{version} {bad:?}"
            );
        }
    }
}

/// Every member's key is checked, the one that binds or not: the error, and the note that the
/// member is not the one read.
#[test]
fn a_key_outside_the_pattern_is_refused_whether_its_member_binds_or_not() {
    // A member that does not bind (it sorts after the one that does).
    let members = r#""item": {"example:a": "1", "example:b c": "1"}"#;
    let d = rejected(attachable(&ghost("1.10.0", members), &cx()));
    assert_eq!(
        lines(&d),
        [
            format!("Error {NOT_VALID} {ITEM_AT}/example:b c child 'example:b c' not valid here."),
            format!("Info core/dropped_field {ITEM_AT}/example:b c field dropped"),
        ]
    );
    // And one that would bind, beside a member that is fine.
    let members = r#""item": {"example:a": "1", "example b": "1"}"#;
    let d = rejected(attachable(&ghost("1.10.0", members), &cx()));
    assert_eq!(
        lines(&d),
        [
            format!("Error {NOT_VALID} {ITEM_AT}/example b child 'example b' not valid here."),
            format!("Info core/dropped_field {ITEM_AT}/example:a field dropped"),
        ]
    );
}

#[test]
fn an_item_string_outside_the_key_pattern_is_noted_and_kept() {
    // The string form: vanilla takes any string.
    for version in WITH_ITEM {
        for written in ["example:wand sword", "", "wand!"] {
            let members = format!(r#""item": "{written}""#);
            let document = loaded(attachable(&ghost(version, &members), &cx()));
            expect_at(
                document.diagnostics(),
                "core/invalid_value",
                Severity::Info,
                ITEM_AT,
            );
            assert_eq!(
                document.diagnostics().at_least(Severity::Warning).count(),
                0
            );
            let (item, condition) = document.binding().unwrap();
            assert_eq!(item.as_str(), written);
            assert!(condition.is_always());
        }
        // Every character of the pattern is fine.
        let document = loaded(attachable(&ghost(version, r#""item": "aZ09_.:-""#), &cx()));
        silent(document.diagnostics());
    }
}

/// A document read alone has no stack binding; its own is `binding()`.
#[test]
fn a_document_read_alone_has_its_own_binding_and_no_stack_s() {
    let text = doc(
        "1.10.0",
        r#"{"identifier": "Example:A", "item": {"example:x": true}}"#,
    );
    let alone = loaded(Attachable::parse(
        &PackPath::from_static("attachables/a.json"),
        text.as_bytes(),
        &cx(),
    ));
    assert!(alone.bound_items().is_empty());
    assert!(alone.binding().is_some());
}
