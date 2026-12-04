//! Writing a document back: `parse(write(parse(x))) == parse(x)` for every document that
//! loads, a stable rewrite, the members in vanilla's bind order, and no member the author
//! left out.

use std::fmt::Debug;

use bedrock_addon_core::document::{Content, Placed};
use bedrock_addon_core::id::{BlockId, PoiTagId, PoiTypeId};
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_poi::{PoiTag, PoiType};
use bedrock_addon_json::{Value, WriteStyle};

use super::common::{block_document, describe, fixture, fixture_dir, loads, tag_of};

/// Loads the fixture file `rest`, writes it, reads the text back and requires the same value,
/// the same findings and a stable rewrite; the written text.
#[track_caller]
fn round_trip<T: Content + Debug + PartialEq>(rest: &str) -> String {
    let first = loads::<T>(&fixture(rest));
    let written = first.to_json().expect("written");
    let second = loads::<T>(&written);
    assert_eq!(first.value(), second.value(), "{rest}");
    assert_eq!(
        first.diagnostics(),
        second.diagnostics(),
        "{rest}: the rewrite loads as the file did"
    );
    assert_eq!(
        second.to_json().unwrap(),
        written,
        "{rest}: a stable rewrite"
    );
    written
}

/// The keys of the object `key` of the written document `text`, in order.
fn payload_keys(text: &str, key: &str) -> Vec<String> {
    let json: Value = bedrock_addon_json::from_str_jsonc(text).expect("the written text is JSON");
    let root = json.as_object().expect("an object");
    let root_keys: Vec<&str> = root.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(root_keys, ["format_version", key], "the envelope");
    assert_eq!(
        root.get("format_version").and_then(Value::as_str),
        Some("1.26.40")
    );
    root.get(key)
        .and_then(Value::as_object)
        .expect("the payload")
        .iter()
        .map(|(k, _)| k.as_str().to_owned())
        .collect()
}

#[test]
fn every_type_that_loads_round_trips() {
    for rest in [
        "block_minimal/poi/blocks/forge.json",
        "block_full/poi/blocks/guild_hall.json",
        "vanilla_meeting/poi/blocks/meeting.json",
        "empty_blocks/poi/blocks/forge.json",
        "unknown_block/poi/blocks/forge.json",
        "type_tag_without_document/poi/blocks/forge.json",
        "vanilla_1_26_20_set/poi/blocks/mason.json",
        "vanilla_1_26_20_set/poi/blocks/beehive.json",
    ] {
        round_trip::<PoiType>(rest);
    }
}

#[test]
fn every_tag_that_loads_round_trips() {
    for rest in [
        "tag_minimal/poi/tags/civic.json",
        "tag_full/poi/tags/acquirable_job_site.json",
        "unknown_tag_reference/poi/tags/a.json",
        "tag_cycle/poi/tags/t1.json",
        "cycle_keeps_direct_types/poi/tags/t1.json",
    ] {
        round_trip::<PoiTag>(rest);
    }
}

#[test]
fn the_fixture_files_are_written_back_byte_for_byte() {
    // The fixtures are written the way the writer writes: two spaces, bind order.
    for rest in [
        "block_minimal/poi/blocks/forge.json",
        "block_full/poi/blocks/guild_hall.json",
    ] {
        assert_eq!(
            round_trip::<PoiType>(rest).trim_end(),
            fixture(rest).trim_end(),
            "{rest}"
        );
    }
    let rest = "tag_full/poi/tags/acquirable_job_site.json";
    assert_eq!(
        round_trip::<PoiTag>(rest).trim_end(),
        fixture(rest).trim_end()
    );
}

#[test]
fn members_the_author_left_out_are_not_written() {
    let written = round_trip::<PoiType>("block_minimal/poi/blocks/forge.json");
    assert_eq!(
        payload_keys(&written, "minecraft:poi_block"),
        ["description", "blocks"]
    );
    let written = round_trip::<PoiTag>("tag_minimal/poi/tags/civic.json");
    assert_eq!(payload_keys(&written, "minecraft:poi_tag"), ["description"]);
}

#[test]
fn a_type_member_the_author_wrote_as_its_default_stays() {
    let text = block_document(
        "1.26.40",
        r#"{"description": {"identifier": "test:forge"}, "tickets": 0, "usable_distance": 1, "blocks": [], "tags": []}"#,
    );
    let explicit = loads::<PoiType>(&text).to_json().unwrap();
    assert_eq!(
        payload_keys(&explicit, "minecraft:poi_block"),
        [
            "description",
            "tickets",
            "usable_distance",
            "blocks",
            "tags"
        ]
    );
}

#[test]
fn a_tag_member_the_author_wrote_empty_stays() {
    let empty = loads::<PoiTag>(&tag_of("test:civic", r#", "parents": [], "children": []"#))
        .to_json()
        .unwrap();
    assert_eq!(
        payload_keys(&empty, "minecraft:poi_tag"),
        ["description", "children", "parents"]
    );
}

#[test]
fn a_built_type_is_written_in_bind_order_at_1_26_40() {
    // Members out of order in, vanilla's bind order (the schema ordinals) out.
    let shuffled = block_document(
        "1.26.50",
        r#"{"tags": ["test:civic"], "blocks": ["minecraft:bell"], "usable_distance": 4, "tickets": 3, "description": {"identifier": "test:hall"}}"#,
    );
    let hall = loads::<PoiType>(&shuffled);
    assert_eq!(hall.version().written, Some(FormatVersion::new(1, 26, 50)));
    let built = PoiType {
        tickets: Some(3),
        usable_distance: Some(4),
        tags: Some(vec![PoiTagId::from_static("test:civic")]),
        ..PoiType::new(
            PoiTypeId::from_static("test:hall"),
            vec![BlockId::from_static("minecraft:bell")],
        )
    };
    assert_eq!(*hall.value(), built);
    let written = built.to_json().unwrap();
    assert_eq!(
        payload_keys(&written, "minecraft:poi_block"),
        [
            "description",
            "tickets",
            "usable_distance",
            "blocks",
            "tags"
        ]
    );
    assert_eq!(*loads::<PoiType>(&written).value(), built);
}

#[test]
fn a_built_tag_is_written_in_bind_order_at_1_26_40() {
    let tag = PoiTag {
        parents: Some(vec![PoiTagId::from_static("test:town")]),
        children: Some(vec![PoiTagId::from_static("test:job")]),
        ..PoiTag::new(PoiTagId::from_static("test:civic"))
    };
    let written = tag.to_json().unwrap();
    assert_eq!(
        payload_keys(&written, "minecraft:poi_tag"),
        ["description", "children", "parents"]
    );
    assert_eq!(*loads::<PoiTag>(&written).value(), tag);
}

#[test]
fn write_json_writes_what_to_json_gives() {
    let forge = PoiType::new(
        PoiTypeId::from_static("test:forge"),
        vec![BlockId::from_static("minecraft:anvil")],
    );
    let mut out = Vec::new();
    forge.write_json(&mut out, WriteStyle::default()).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), forge.to_json().unwrap());
    let civic = PoiTag::new(PoiTagId::from_static("test:civic"));
    let mut out = Vec::new();
    civic.write_json(&mut out, WriteStyle::default()).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), civic.to_json().unwrap());
}

#[test]
fn a_repeated_block_the_load_removed_is_not_written_back() {
    let written = round_trip_lossy::<PoiType>("duplicate_block_in_list/poi/blocks/forge.json");
    assert_eq!(written.matches("minecraft:bell").count(), 1);
}

#[test]
fn the_edge_to_itself_the_load_removed_is_not_written_back() {
    let written = round_trip_lossy::<PoiTag>("tag_self_parent/poi/tags/a.json");
    assert_eq!(
        payload_keys(&written, "minecraft:poi_tag"),
        ["description", "parents"],
        "the member stays, empty"
    );
    assert_eq!(written.matches("test:a").count(), 1, "only the identifier");
}

/// [`round_trip`] for a document whose load reports something: the rewrite loads cleanly.
#[track_caller]
fn round_trip_lossy<T: Content + Debug + PartialEq>(rest: &str) -> String {
    let first = loads::<T>(&fixture(rest));
    assert!(!first.diagnostics().is_empty(), "{rest}: the load reports");
    let written = first.to_json().expect("written");
    let second = loads::<T>(&written);
    assert_eq!(first.value(), second.value(), "{rest}");
    assert!(
        second.diagnostics().is_empty(),
        "{rest}: the rewrite is clean"
    );
    written
}

#[test]
fn a_type_written_by_hand_reads_as_its_twin_in_the_set() {
    for (written, decoded) in [
        ("vanilla-cleric", "blocks/cleric"),
        ("vanilla-home", "blocks/home"),
        ("vanilla-lightning_rod", "blocks/lightning_rod"),
    ] {
        let written = fixture(&format!("engine/{written}.json"));
        let ours = fixture(&format!("experimental_poi/poi/{decoded}.json"));
        assert_eq!(
            loads::<PoiType>(&written).value(),
            loads::<PoiType>(&ours).value(),
            "{decoded}"
        );
    }
}

#[test]
fn a_tag_written_by_hand_reads_as_its_twin_in_the_set() {
    let written = fixture("engine/vanilla-tag-village.json");
    let ours = fixture("experimental_poi/poi/tags/village.json");
    assert_eq!(
        loads::<PoiTag>(&written).value(),
        loads::<PoiTag>(&ours).value()
    );
}

#[test]
fn the_hand_written_documents_round_trip() {
    for name in ["vanilla-cleric", "vanilla-home", "vanilla-lightning_rod"] {
        round_trip_clean::<PoiType>(&fixture(&format!("engine/{name}.json")));
    }
    round_trip_clean::<PoiTag>(&fixture("engine/vanilla-tag-village.json"));
}

#[test]
fn the_hand_written_cleric_has_one_ticket_and_distance_one() {
    let cleric = loads::<PoiType>(&fixture("engine/vanilla-cleric.json"));
    assert_eq!((cleric.tickets(), cleric.usable_distance()), (1, 1));
}

/// Loads, writes, loads again without a finding: the value is the same and the second write is
/// the first.
#[track_caller]
fn round_trip_clean<T: Content + Debug + PartialEq>(text: &str) -> String {
    let first = loads::<T>(text);
    assert!(
        first.diagnostics().is_empty(),
        "{}",
        describe(first.diagnostics().iter())
    );
    let written = first.to_json().unwrap();
    let again = loads::<T>(&written);
    assert_eq!(again.value(), first.value());
    assert_eq!(
        again.to_json().unwrap(),
        written,
        "the second write differs"
    );
    written
}

#[test]
fn every_document_of_the_experimental_set_round_trips_at_the_value_level() {
    let dir = fixture_dir("experimental_poi").join("poi");
    let mut count = 0;
    for (kind, is_tag) in [("blocks", false), ("tags", true)] {
        let mut names: Vec<_> = std::fs::read_dir(dir.join(kind))
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        for name in names {
            let text = fixture(&format!("experimental_poi/poi/{kind}/{name}"));
            if is_tag {
                round_trip_clean::<PoiTag>(&text);
            } else {
                round_trip_clean::<PoiType>(&text);
            }
            count += 1;
        }
    }
    assert_eq!(count, 20);
}

#[test]
fn types_and_tags_are_placed_directly_in_their_own_directories() {
    // The walks read no sub-folder: `<directory>/<namespace>_<name>.json`, and
    // vanilla's own `<directory>/<name>.json`.
    let forge = PoiType::new(PoiTypeId::from_static("test:forge"), Vec::new());
    assert_eq!(forge.default_path().as_str(), "poi/blocks/test_forge.json");
    let tag = PoiTag::new(PoiTagId::from_static("test:forge"));
    assert_eq!(tag.default_path().as_str(), "poi/tags/test_forge.json");
    let cleric = PoiType::new(PoiTypeId::from_static("minecraft:cleric"), Vec::new());
    assert_eq!(cleric.default_path().as_str(), "poi/blocks/cleric.json");
}
