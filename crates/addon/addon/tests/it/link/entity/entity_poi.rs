//! The point of interest a Brain memory sensor looks for.

use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::super::common::{hosted, link_with};
use super::{FILE, poi_options as options, poi_sensor as sensor, said_of, unresolved};

const FORGE: &str = r#"{"format_version": "1.26.40", "minecraft:poi_block": {"description": {"identifier": "demo:forge"}, "blocks": ["minecraft:anvil"], "tags": ["demo:smithy"]}}"#;
const CRAFT: &str = r#"{"format_version": "1.26.40", "minecraft:poi_tag": {"description": {"identifier": "demo:craft"}, "children": ["demo:smithy"]}}"#;

/// A name is a POI type, a tag with a document, or a tag a type carries (a leaf tag, made on
/// its first use); any other name is missing.
/// The sensor logs nothing for a name it lacks (the game makes a tag of it on first
/// use): an information of ours.
#[test]
fn a_poi_name_that_is_no_type_and_no_tag_is_an_information() {
    let text = sensor(&[
        "demo:forge",
        "demo:craft",
        "demo:smithy",
        "demo:none",
        "demo:Forge",
    ]);
    let found = link_with(
        &[
            (FILE, &text),
            ("poi/blocks/forge.json", FORGE),
            ("poi/tags/craft.json", CRAFT),
        ],
        &[],
        options(),
        LinkOptions::default(),
    );
    let at = "components/minecraft:memory_sensor.find_nearest_poi/sensor_entries";
    assert_eq!(
        said_of(&found, "poi type"),
        [
            unresolved(&format!("{at}/3/poi_name"), "poi type", "demo:none"),
            unresolved(&format!("{at}/4/poi_name"), "poi type", "demo:Forge"),
        ],
        "{found:?}"
    );
}

/// The game's own POI types are the host's to answer for, as a type or as a tag.
#[test]
fn a_host_answers_for_the_game_s_poi_types_and_tags() {
    let text = sensor(&[
        "minecraft:bed",
        "minecraft:acquirable_job_site",
        "minecraft:none",
    ]);
    let files = [(FILE, &*text)];
    let found = link_with(&files, &[], options(), LinkOptions::default());
    let at = "components/minecraft:memory_sensor.find_nearest_poi/sensor_entries";
    assert_eq!(
        said_of(&found, "poi type"),
        [
            unresolved(&format!("{at}/0/poi_name"), "poi type", "minecraft:bed"),
            unresolved(
                &format!("{at}/1/poi_name"),
                "poi type",
                "minecraft:acquirable_job_site"
            ),
            unresolved(&format!("{at}/2/poi_name"), "poi type", "minecraft:none"),
        ]
    );
    let host = LoadOptions {
        built_ins: hosted(&[
            ("poi type", "minecraft:bed"),
            ("poi tag", "minecraft:acquirable_job_site"),
        ])
        .built_ins,
        ..options()
    };
    let found = link_with(&files, &[], host, LinkOptions::default());
    assert_eq!(
        said_of(&found, "poi type"),
        [unresolved(
            &format!("{at}/2/poi_name"),
            "poi type",
            "minecraft:none"
        )]
    );
}
