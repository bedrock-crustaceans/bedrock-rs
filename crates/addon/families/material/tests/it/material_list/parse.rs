//! The list files read on their own.

use bedrock_addon_core::diagnostic::Severity::{Error, Info};
use bedrock_addon_core::document::Placed;
use bedrock_addon_family_material::{ListEntry, MaterialListKind};

use crate::common::{
    finding, fixture_text, found_in_list, list, owned, parse_list, rendered, trailing,
};

// The vanilla file is gdk-retail 1.26.45 `resource_packs/vanilla/materials/fancy.json`, copied
// unchanged.
#[test]
fn the_vanilla_fancy_list_is_read() {
    let text = fixture_text("vanilla/fancy.json");
    let document = parse_list("materials/fancy.json", &text).expect("a list");
    assert_eq!(rendered(document.diagnostics().iter()), []);
    assert_eq!(document.kind, MaterialListKind::Fancy);
    let paths: Vec<&str> = document.entries.iter().map(|e| e.path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "materials/fancy.material",
            "materials/entity.material",
            "materials/terrain.material",
            "materials/hologram.material",
            "materials/portal.material",
            "materials/cameraFacingSprite.material",
            "materials/wireframe.material",
        ]
    );
    assert_eq!(document.entries[1].add_defines, Some(owned(&["FANCY"])));
    assert_eq!(document.entries[1].defines, None);
    assert_eq!(document.entries[1].base_defines(), ["FANCY"]);
    assert_eq!(document.entries[3].add_defines, None);
    assert!(document.entries[3].base_defines().is_empty());
}

#[test]
fn the_path_says_which_list_a_file_is_and_the_kind_says_where_it_goes() {
    for kind in MaterialListKind::ALL {
        let document = parse_list(kind.path(), "[]").expect("a list");
        assert_eq!(document.kind, kind);
        assert_eq!(document.default_path().as_str(), kind.path());
        assert_eq!(MaterialListKind::from_path(kind.path()), Some(kind));
    }
    assert_eq!(
        MaterialListKind::ALL.map(MaterialListKind::path),
        [
            "materials/common.json",
            "materials/fancy.json",
            "materials/sad.json",
            "materials/gameface.json"
        ]
    );
}

#[test]
fn a_list_at_any_other_path_is_read_as_the_common_list() {
    assert_eq!(MaterialListKind::from_path("materials/other.json"), None);
    assert_eq!(MaterialListKind::from_path("common.json"), None);
    let other = parse_list("materials/other.json", "[]").expect("a list");
    assert_eq!(other.kind, MaterialListKind::Common);
}

#[test]
fn the_three_define_keys_are_read_and_combine_in_the_client_s_order() {
    let text = r#"[{"path": "materials/a.material",
                    "-defines": ["B", "X"], "+defines": ["C", "A"], "defines": ["A", "B"]}]"#;
    assert_eq!(found_in_list(text), []);
    let entry = &list(text).entries[0];
    assert_eq!(entry.defines, Some(owned(&["A", "B"])));
    assert_eq!(entry.add_defines, Some(owned(&["C", "A"])));
    assert_eq!(entry.sub_defines, Some(owned(&["B", "X"])));
    // `defines` first, then `+defines`, then `-defines` removes; each name once.
    assert_eq!(entry.base_defines(), ["A", "C"]);
}

#[test]
fn each_define_key_alone_gives_its_base_defines() {
    let entry = |defines: &[&str], add: &[&str], sub: &[&str]| ListEntry {
        path: "x".to_owned(),
        defines: (!defines.is_empty()).then(|| owned(defines)),
        add_defines: (!add.is_empty()).then(|| owned(add)),
        sub_defines: (!sub.is_empty()).then(|| owned(sub)),
        ..ListEntry::default()
    };
    assert_eq!(entry(&["A", "B", "A"], &[], &[]).base_defines(), ["A", "B"]);
    assert_eq!(entry(&[], &["B", "A"], &[]).base_defines(), ["B", "A"]);
    assert!(entry(&[], &[], &["A"]).base_defines().is_empty());
    assert!(entry(&["A"], &["A"], &["A"]).base_defines().is_empty());
    assert_eq!(entry(&["A"], &["B"], &["C"]).base_defines(), ["A", "B"]);
}

#[test]
fn an_entry_the_client_cannot_use_is_dropped_with_a_warning() {
    let text = r#"[5, {"path": "materials/a.material"}, {}, {"path": 7}, {"path": null},
                   "materials/b.material", {"path": ""}]"#;
    let wrong = |at: &str| finding("core/invalid_type", Info, at, "wrong JSON type");
    let missing = |at: &str| {
        finding(
            "core/missing_required_field",
            Info,
            at,
            "missing required field",
        )
    };
    assert_eq!(
        found_in_list(text),
        [
            wrong("0"),
            missing("2/path"),
            wrong("3/path"),
            missing("4/path"),
            wrong("5"),
        ]
    );
    let paths: Vec<String> = list(text).entries.into_iter().map(|e| e.path).collect();
    // An empty path is a path: the client asks the packs for it and finds nothing.
    assert_eq!(paths, ["materials/a.material", ""]);
}

#[test]
fn defines_of_the_wrong_type_are_kept_and_entries_that_are_no_string_dropped() {
    let text =
        r#"[{"path": "a", "defines": "FANCY", "+defines": ["A", 5, null, "B"], "-defines": {}}]"#;
    let wrong = |at: &str| finding("core/invalid_type", Info, at, "wrong JSON type");
    assert_eq!(
        found_in_list(text),
        [
            wrong("0/defines"),
            wrong("0/+defines/1"),
            wrong("0/+defines/2"),
            wrong("0/-defines"),
        ]
    );
    let entry = &list(text).entries[0];
    assert_eq!(entry.defines, None);
    assert_eq!(entry.add_defines, Some(owned(&["A", "B"])));
    assert_eq!(entry.sub_defines, None);
    assert!(entry.extra.get("defines").is_some());
    assert!(entry.extra.get("-defines").is_some());
    assert_eq!(entry.base_defines(), ["A", "B"]);
}

#[test]
fn other_members_of_an_entry_are_kept_and_say_nothing() {
    let text = r#"[{"path": "a", "comment": "x", "defines": null, "extra": 1}]"#;
    assert_eq!(found_in_list(text), []);
    let entry = &list(text).entries[0];
    let extra: Vec<&str> = entry.extra.iter().map(|(key, _)| key).collect();
    assert_eq!(extra, ["comment", "defines", "extra"]);
}

#[test]
fn a_list_whose_root_is_no_array_is_rejected() {
    for text in ["{}", "5", "\"materials/a.material\"", "null"] {
        let rejected = parse_list("materials/common.json", text).expect_err("no list");
        assert_eq!(
            rendered(rejected.diagnostics.iter()),
            [finding("core/invalid_type", Error, "", "wrong JSON type")],
            "{text}"
        );
    }
}

#[test]
fn an_empty_array_is_a_list() {
    // vanilla_base ships `gameface.json` as `[\n]`.
    assert!(list("[\n]").entries.is_empty());
    assert_eq!(found_in_list("[\n]"), []);
}

#[test]
fn a_list_that_is_no_json_is_rejected_with_the_client_s_text() {
    let rejected = parse_list("materials/sad.json", "[{").expect_err("no JSON");
    let findings = rendered(rejected.diagnostics.iter());
    assert_eq!(findings.len(), 1);
    assert_eq!(
        (findings[0].0, findings[0].1),
        ("material/parse_error", Error)
    );
    assert!(
        findings[0]
            .3
            .starts_with("Error parsing materials/sad.json :\n "),
        "{}",
        findings[0].3
    );
}

#[test]
fn content_after_the_root_value_of_a_list_is_reported_and_the_list_loads() {
    let list = parse_list("materials/common.json", "[] x").expect("loads");
    assert_eq!(rendered(list.diagnostics().iter()), [trailing("")]);
}
