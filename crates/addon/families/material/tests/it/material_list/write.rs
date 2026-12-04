//! Writing a list back: what was read is written, nothing else, and what the loader would read
//! differently is refused.

use bedrock_addon_core::document::{Content, Document};
use bedrock_addon_family_material::{ListEntry, MaterialList, MaterialListKind};
use bedrock_addon_json::{EncodeError, Value};

use crate::common::{
    Rewrites, Rng, assert_written_as_authored, canonical, fixture_text, parse_list, rendered,
    rewrites,
};
use crate::generate::{Read, VALUES, compared_with_the_input};

#[test]
fn the_vanilla_lists_round_trip() {
    for (name, path) in [
        ("vanilla/common.json", "materials/common.json"),
        ("vanilla/fancy.json", "materials/fancy.json"),
        ("vanilla/sad.json", "materials/sad.json"),
    ] {
        let text = fixture_text(name);
        let first = parse_list(path, &text).expect("a list");
        let written = first.to_json().expect("writes");
        assert_written_as_authored(&text, &written);
        let second = parse_list(path, &written).expect("reads back");
        assert_eq!(*first, *second);
        assert_eq!(rendered(second.diagnostics().iter()), []);
        assert_eq!(second.to_json().unwrap(), written);
    }
}

#[test]
fn a_list_is_written_entry_by_entry_and_reads_back_equal() {
    let value = MaterialList {
        kind: MaterialListKind::Sad,
        entries: vec![
            ListEntry {
                path: "materials/a.material".to_owned(),
                add_defines: Some(vec!["FANCY".to_owned()]),
                ..ListEntry::default()
            },
            ListEntry {
                path: String::new(),
                defines: Some(vec![]),
                sub_defines: Some(vec!["X".to_owned()]),
                ..ListEntry::default()
            },
        ],
    };
    let written = value.to_json().expect("writes");
    assert_eq!(
        written,
        "[\n  {\n    \"path\": \"materials/a.material\",\n    \"+defines\": [\n      \"FANCY\"\n    ]\n  },\n  {\n    \"path\": \"\",\n    \"defines\": [],\n    \"-defines\": [\n      \"X\"\n    ]\n  }\n]\n"
    );
    assert_eq!(*parse_list("materials/sad.json", &written).unwrap(), value);
    // Unknown members and a `tag` are written back.
    let text = r#"[{"path": "a", "tag": "t", "defines": 5, "note": null}]"#;
    let first = parse_list("materials/common.json", text).unwrap();
    let again = first.to_json().unwrap();
    let read = canonical;
    assert_eq!(read(&again), read(text));
}

#[test]
fn a_list_entry_that_would_read_back_differently_is_refused() {
    let list = |entry: ListEntry| MaterialList {
        kind: MaterialListKind::Common,
        entries: vec![ListEntry::default(), entry],
    };
    let mut hidden = ListEntry::default();
    hidden.extra.insert(
        "+defines".to_owned(),
        bedrock_addon_json::from_str_jsonc("[\"A\"]").unwrap(),
    );
    match list(hidden).to_json() {
        Err(EncodeError::NotRepresentable { at, .. }) => assert_eq!(at.to_string(), "1"),
        other => panic!("not refused: {other:?}"),
    }
    let mut path = ListEntry::default();
    path.extra.insert("path".to_owned(), Value::from("b"));
    assert!(matches!(
        list(path).to_json(),
        Err(EncodeError::NotRepresentable { .. })
    ));
}

#[test]
fn every_generated_list_that_loads_writes_text_that_loads_back_equal() {
    let mut rng = Rng(0x0dd_ba11_5eed_cafe);
    let mut loaded = 0;
    let (mut total, mut as_authored) = (Rewrites::default(), 0);
    for n in 0..2000 {
        let entries: Vec<String> = (0..rng.below(5))
            .map(|_| {
                if rng.chance(8) {
                    return rng.pick(VALUES).to_owned();
                }
                let members: Vec<String> = (0..rng.below(5))
                    .map(|_| {
                        let key =
                            rng.pick(&["path", "defines", "+defines", "-defines", "tag", "x"]);
                        let value = if key == "path" && !rng.chance(4) {
                            "\"materials/a.material\""
                        } else {
                            rng.pick(VALUES)
                        };
                        format!("\"{key}\": {value}")
                    })
                    .collect();
                format!("{{{}}}", members.join(", "))
            })
            .collect();
        let text = if rng.chance(20) {
            rng.pick(VALUES).to_owned()
        } else {
            format!("[{}]", entries.join(", "))
        };
        let Ok(first) = parse_list("materials/fancy.json", &text) else {
            continue;
        };
        loaded += 1;
        let written = first
            .to_json()
            .unwrap_or_else(|error| panic!("#{n} not written: {error}\n{text}"));
        let second: Document<MaterialList> =
            parse_list("materials/fancy.json", &written).expect("reads back");
        assert_eq!(*first, *second, "#{n}\n{text}\n{written}");
        assert_eq!(second.to_json().unwrap(), written, "#{n}");
        let findings = rendered(first.diagnostics().iter());
        let found = compared_with_the_input(n, &text, &written, &findings, Read::List);
        as_authored += usize::from(found.is_none());
        total.add(found);
    }
    assert!(loaded > 1500, "{loaded} loaded");
    // A list holds no float: an entry or a define is dropped, a number past the doubles in a
    // member the list keeps is clamped, and nothing else differs.
    eprintln!("generated lists: {loaded} loaded, {as_authored} written as authored, {total:?}");
    assert!(as_authored > 200, "{as_authored} as authored");
    assert!(total.dropped > 100, "{total:?}");
    assert!(total.clamped > 0, "{total:?}");
    assert_eq!(total.rounded, 0, "{total:?}");
}

/// A list: a define that is a number is dropped, an entry whose `path` is one too, and the
/// written text differs from the input in those two drops alone.
#[test]
fn an_integer_beyond_64_bits_where_a_list_takes_text_is_dropped() {
    let number = "18446744073709551616";
    let text = format!(
        r#"[{{"path": "materials/a.material", "defines": ["A", {number}]}}, {{"path": {number}}}]"#
    );
    let list = parse_list("materials/common.json", &text).expect("loads");
    let found: Vec<_> = rendered(list.diagnostics().iter())
        .into_iter()
        .map(|f| (f.0, f.2))
        .collect();
    assert_eq!(
        found,
        [
            ("core/invalid_type", "0/defines/1".to_owned()),
            ("core/invalid_type", "1/path".to_owned())
        ]
    );
    assert_eq!(list.entries.len(), 1);
    assert_eq!(list.entries[0].defines, Some(vec!["A".to_owned()]));
    let written = list.to_json().expect("writes");
    let dropped = Rewrites {
        dropped: 2,
        ..Rewrites::default()
    };
    assert_eq!(rewrites(&text, &written), Ok(dropped));
}
