//! Reading `credits/credits.json` into sections, disciplines, titles and names.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::{Content, Placed};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_credits::Credits;
use bedrock_addon_test_support::json;

use super::common::{CREDITS, codes, parse, shown};

#[test]
fn a_credits_file_reads_without_findings() {
    assert_eq!(codes(&parse(CREDITS)), []);
}

#[test]
fn a_credits_file_reads_into_its_sections_disciplines_and_titles() {
    let doc = parse(CREDITS);
    let section = &doc.sections[0];
    assert_eq!(section.section.as_deref(), Some("Mojang"));
    let title = &section.disciplines.as_ref().unwrap()[0]
        .titles
        .as_ref()
        .unwrap()[0];
    assert_eq!(title.title.as_deref(), Some("Game Designer"));
    assert_eq!(title.names.as_ref().unwrap(), &["A. Person", "B. Person"]);
    assert_eq!(doc.sections[1].disciplines, None);
}

#[test]
fn a_root_object_has_no_sections_and_is_kept_as_written() {
    let doc = parse("{}");
    assert_eq!(doc.sections, []);
    assert_eq!(*doc.written, Some(json("{}")));
}

#[test]
fn non_string_members_are_read_as_text() {
    let doc = parse(
        r#"[ {}, 3,
             { "section": "s", "disciplines": 5 },
             { "section": true, "disciplines": [ {}, { "discipline": "d", "titles": {} },
               { "titles": [ null, { "title": "t", "names": "n" }, { "title": 1, "names": ["a", 2, false] } ] } ] } ]"#,
    );
    assert_eq!(doc.sections.len(), 2);
    assert_eq!(doc.sections[1].section.as_deref(), Some("true"));
    let titles = doc.sections[1].disciplines.as_ref().unwrap()[1]
        .titles
        .as_ref()
        .unwrap();
    assert_eq!(titles[1].names.as_ref().unwrap(), &["a", "", "false"]);
    assert_eq!(titles[1].title.as_deref(), Some(""));
}

/// An empty file and a file that is no JSON are refused, each with its own finding.
#[test]
fn an_empty_file_and_a_file_that_is_not_json_are_refused() {
    for (bytes, id, text) in [
        (
            &b""[..],
            "credits/empty_file",
            "File is not supposed to be empty",
        ),
        (
            &b"[ nope"[..],
            "credits/not_json",
            "Failed to load json file",
        ),
    ] {
        let rejected = Credits::parse(
            &PackPath::from_static("credits/credits.json"),
            bytes,
            &LoadContext::detached(),
        )
        .unwrap_err();
        let found: Vec<_> = rejected.diagnostics.iter().map(shown).collect();
        assert_eq!(found, [(id, Severity::Error, text.to_owned())]);
    }
}

#[test]
fn credits_are_placed_at_their_own_path() {
    assert_eq!(
        Credits::default().default_path().as_str(),
        "credits/credits.json"
    );
}
