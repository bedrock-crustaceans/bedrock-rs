//! Writing a spawn group back: round trips and what is kept for the write.

use bedrock_addon_core::document::Content;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_spawn_groups::SpawnGroup;

use super::common::{context, loads, round_trip, template};

#[test]
fn a_group_writes_back_to_an_equal_group() {
    let document = loads(&template(
        r#""minecraft:herd": {"min_size": 3, "max_size": 3, "event": "minecraft:spawn_for_raid"}, "minecraft:permute_type": [{"weight": 100, "entity_type": "minecraft:pillager"}]"#,
    ));
    let text = round_trip(
        document.value(),
        "definitions/spawn_groups/x.json",
        &context(),
    );
    let again = SpawnGroup::parse(
        &PackPath::from_static("definitions/spawn_groups/x.json"),
        text.as_bytes(),
        &context(),
    )
    .unwrap();
    assert_eq!(again.spawn_rules(), document.spawn_rules());
}

#[test]
fn members_the_game_never_reads_are_kept_for_the_write_back() {
    let text = r#"{"format_version": "1.11.0", "minecraft:spawn_groups": {"description": {"identifier": "x:g", "note": 1}, "conditions": [{}], "other": 2}, "extra": 1}"#;
    let document = loads(text);
    assert!(document.root_extra.get("extra").is_some());
    let written = round_trip(
        document.value(),
        "definitions/spawn_groups/x.json",
        &context(),
    );
    assert!(written.contains("\"extra\"") && written.contains("\"other\""));
}
