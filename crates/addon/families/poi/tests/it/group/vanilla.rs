//! The POI documents the game ships, loaded as a game pack.

use super::{bl, sorted, tg, ty};
use crate::common::{clean, fixture_group_with, poi_options};

#[test]
fn the_vanilla_1_26_20_set_loads_and_resolves_its_tags() {
    let poi = fixture_group_with("vanilla_1_26_20_set", &poi_options(), true);
    assert_eq!((poi.types.len(), poi.tags.len()), (19, 3));
    clean(&poi);
    let job_sites = [
        "minecraft:armorer",
        "minecraft:butcher",
        "minecraft:cartographer",
        "minecraft:cleric",
        "minecraft:farmer",
        "minecraft:fisherman",
        "minecraft:fletcher",
        "minecraft:leatherworker",
        "minecraft:librarian",
        "minecraft:mason",
        "minecraft:shepherd",
        "minecraft:toolsmith",
        "minecraft:weaponsmith",
    ];
    assert_eq!(
        sorted(poi.members(&tg("minecraft:acquirable_job_site"))),
        job_sites
    );
    let mut village: Vec<&str> = job_sites.to_vec();
    village.extend(["minecraft:home", "minecraft:meeting"]);
    village.sort_unstable();
    assert_eq!(sorted(poi.members(&tg("minecraft:village"))), village);
    assert_eq!(
        sorted(poi.members(&tg("minecraft:bee_home"))),
        ["minecraft:bee_nest", "minecraft:beehive"]
    );
    assert_eq!(
        sorted(&poi.tag_names().cloned().collect::<Vec<_>>()),
        [
            "minecraft:acquirable_job_site",
            "minecraft:bee_home",
            "minecraft:village"
        ]
    );
    // The values of the game's built-in point-of-interest types.
    let meeting = poi.types.get(&ty("minecraft:meeting")).unwrap();
    assert_eq!((meeting.tickets(), meeting.usable_distance()), (32, 6));
    let beehive = poi.types.get(&ty("minecraft:beehive")).unwrap();
    assert_eq!((beehive.tickets(), beehive.usable_distance()), (0, 1));
    assert_eq!(
        poi.type_of_block(&bl("minecraft:stonecutter_block")),
        Some(&ty("minecraft:mason"))
    );
    assert_eq!(poi.type_of_block(&bl("minecraft:stonecutter")), None);
    assert!(poi.has_tag(&ty("minecraft:mason"), &tg("minecraft:village")));
    assert!(!poi.has_tag(&ty("minecraft:mason"), &tg("minecraft:bee_home")));
    assert!(!poi.has_tag(&ty("minecraft:lodestone"), &tg("minecraft:village")));
}

#[test]
fn a_game_pack_type_loads_without_a_finding() {
    let poi = fixture_group_with("vanilla_meeting", &poi_options(), true);
    let loaded = poi
        .types
        .get(&ty("minecraft:meeting"))
        .expect("minecraft:meeting loads");
    assert_eq!((loaded.tickets(), loaded.usable_distance()), (32, 6));
    clean(&poi);
}

#[test]
fn the_experimental_poi_set_loads_from_a_game_pack_without_a_finding() {
    let poi = fixture_group_with("experimental_poi", &poi_options(), true);
    assert_eq!(
        (poi.types.len(), poi.tags.len(), poi.rejected().count()),
        (19, 1, 0)
    );
    clean(&poi);
    let village = tg("minecraft:village");
    // `village` holds `home` and `meeting` itself and the job sites through its child.
    for member in ["minecraft:home", "minecraft:meeting", "minecraft:cleric"] {
        assert!(poi.has_tag(&ty(member), &village), "{member}");
    }
    assert!(poi.contains_tag(&tg("minecraft:acquirable_job_site")));
    assert_eq!(
        poi.type_of_block(&bl("minecraft:waxed_oxidized_lightning_rod")),
        Some(&ty("minecraft:lightning_rod"))
    );
}
