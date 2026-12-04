//! The findings of a list read on its own.

use bedrock_addon_core::diagnostic::Severity::Error;
use bedrock_addon_core::document::Content;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_material::MaterialList;

use crate::common::{assert_in_the_file, finding, found_in_list, list, named, parse_list, text_of};

#[test]
fn a_tag_is_reported_with_the_client_s_text_and_the_entry_loads() {
    // the game logs it at level 3 as a deprecated schema keyword; the
    // entry still loads: a kept error.
    let text = r#"[{"path": "materials/a.material", "tag": "x"}]"#;
    assert_eq!(
        found_in_list(text),
        [finding(
            "material/key_removed",
            Error,
            "0/tag",
            "key \"tag\" is no longer supported, please remove"
        )]
    );
    let read = list(text);
    assert_eq!(read.entries.len(), 1);
    assert_eq!(read.entries[0].path, "materials/a.material");
    assert!(read.entries[0].extra.get("tag").is_some());
    // Whatever its value, and in each entry that has one.
    let more = r#"[{"path": "a.material"}, {"path": "b.material", "tag": null}, {"tag": 1, "path": "c.material"}]"#;
    let at: Vec<String> = found_in_list(more).into_iter().map(|f| f.2).collect();
    assert_eq!(at, ["1/tag", "2/tag"]);
}

#[test]
fn a_finding_of_a_list_read_alone_is_in_its_pack_and_file() {
    let list = "materials/common.json";
    let rejected = parse_list(list, "{").expect_err("no JSON");
    assert_in_the_file(list, rejected.diagnostics.iter());
}

#[test]
fn a_finding_of_a_list_read_alone_has_the_span_of_the_value_its_path_names() {
    let text = r#"[{"path": "materials/a.material", "+defines": [1]}, []]"#;
    let path = PackPath::new("materials/common.json").unwrap();
    let document =
        MaterialList::parse(&path, text.as_bytes(), &LoadContext::detached()).expect("it loads");
    let found: Vec<_> = document.diagnostics().iter().collect();
    assert!(!found.is_empty());
    for finding in found {
        let value = named(finding, text).expect("the path names a value");
        let covered = text_of(finding, text).expect("a span");
        assert_eq!(
            bedrock_addon_json::from_str_jsonc(covered).unwrap(),
            value,
            "{finding:#?}"
        );
    }
}
