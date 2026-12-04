//! Older documents upgraded step by step to the shape of 1.26.20: the identity of the steps,
//! what a step drops or fills in, and that an upgraded document is the one read at 1.26.20.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_fog::history::{self, FogHistory, v1_16_100};
use bedrock_addon_family_fog::{DistanceType, FogColor};

use crate::common::{
    AIR, V1_16_100, air, air_color, air_of, as_written, assert_upgrades_by_identity, base_game,
    clean, count, default_fog, doc, era_documents, find, fixture, ice_caves, lines, loaded,
    lush_caves, pack, parse, transition_on,
};

#[test]
fn a_1_16_100_document_is_read_as_written_in_its_own_shape() {
    let written = loaded(as_written(&default_fog(), &base_game()));
    assert_eq!(written.parsed_version(), V1_16_100);
    let FogHistory::V1_16_100(old) = written.value() else {
        panic!("{:?}", written.value());
    };
    assert_eq!(old.format_version, "1.16.100");
    assert_eq!(old.description.identifier, "minecraft:fog_default");
    let old_air = old.distance.as_ref().unwrap().air.as_ref().unwrap();
    assert_eq!(
        old_air.fog_color,
        v1_16_100::FogColorJu::Hex("#ABD2FF".to_owned())
    );
    assert_eq!(old_air.render_distance_type, DistanceType::Render);
}

#[test]
fn upgrading_a_1_16_100_document_gives_what_loading_the_file_gives() {
    let text = default_fog();
    let written = loaded(as_written(&text, &base_game()));
    let upgraded = loaded(history::upgrade(written, &base_game()));
    let direct = loaded(parse(&text, &base_game()));
    assert_eq!(upgraded.value(), direct.value());
    assert_eq!(upgraded.version(), direct.version());
    clean(upgraded.diagnostics());
}

#[test]
fn the_upgrade_from_1_16_100_keeps_every_member_unchanged() {
    let direct = loaded(parse(&default_fog(), &base_game()));
    let air = air_of(&direct);
    assert_eq!(
        (air.fog_start, air.fog_end, air.render_distance_type),
        (Some(0.92), Some(1.0), Some(DistanceType::Render))
    );
    assert_eq!(air.fog_color, Some(FogColor::Hex("#ABD2FF".to_owned())));
}

#[test]
fn the_vanilla_default_fog_upgrades_by_identity() {
    assert_upgrades_by_identity("default_fog_setting.json", &default_fog());
}

#[test]
fn each_era_s_document_upgrades_to_what_loading_it_gives() {
    for (version, members, _) in era_documents() {
        let text = doc(version, &members);
        let written = loaded(as_written(&text, &pack()));
        let upgraded = loaded(history::upgrade(written, &pack()));
        assert_eq!(
            upgraded.value(),
            loaded(parse(&text, &pack())).value(),
            "{version}"
        );
    }
}

/// The document of 1.21.90 whose every distance setting has all four members, and its twin of
/// 1.26.20.
fn upgrade_pair() -> (String, String) {
    (
        fixture("upgrade_from_1_21_90.before.json"),
        fixture("upgrade_from_1_21_90.after.json"),
    )
}

#[test]
fn a_1_21_90_document_upgrades_to_its_1_26_20_twin() {
    let (before, after) = upgrade_pair();
    let before = loaded(parse(&before, &pack()));
    let after = loaded(parse(&after, &pack()));
    assert_eq!(before.value(), after.value());
    assert!(before.version().upgraded && !after.version().upgraded);
}

#[test]
fn an_upgraded_distance_setting_has_every_member_set() {
    let before = loaded(parse(&upgrade_pair().0, &pack()));
    let distance = before.distance.as_ref().unwrap();
    let air = distance.air.as_ref().unwrap();
    assert!(air.fog_start.is_some() && air.fog_end.is_some());
    assert_eq!(air.render_distance_type, Some(DistanceType::Render));
    let transition = distance
        .water
        .as_ref()
        .unwrap()
        .transition_fog
        .as_ref()
        .unwrap();
    let init = transition.init_fog.as_ref().unwrap();
    assert_eq!(
        (init.fog_start, init.fog_end, init.render_distance_type),
        (Some(0.0), Some(0.01), Some(DistanceType::Fixed))
    );
    assert_eq!(
        [
            transition.min_percent,
            transition.mid_seconds,
            transition.mid_percent,
            transition.max_seconds
        ],
        [Some(0.25), Some(5.0), Some(0.6), Some(30.0)]
    );
}

/// The one finding of the pair: the transition of `air`, dropped.
#[test]
fn the_upgrade_notes_only_the_dropped_transition_of_air() {
    let (before, after) = upgrade_pair();
    let before = loaded(parse(&before, &pack()));
    let after = loaded(parse(&after, &pack()));
    assert_eq!(
        count(before.diagnostics(), "core/dropped_field", Severity::Info),
        1
    );
    clean(before.diagnostics());
    assert!(
        after.diagnostics().is_empty(),
        "{:?}",
        lines(after.diagnostics())
    );
}

/// The game keeps a transition in `FogSetting::mTransitionSetting` for every distance type; the
/// newest shape has one on water alone, so the upgrade drops any other and says so.
#[test]
fn a_transition_on_a_setting_other_than_water_is_dropped_with_an_info() {
    for entry in ["air", "weather", "lava", "lava_resistance", "powder_snow"] {
        let document = loaded(parse(&transition_on(entry), &pack()));
        let dropped = find(document.diagnostics(), "core/dropped_field", Severity::Info).unwrap();
        assert_eq!(
            dropped.location.json_path.to_string(),
            format!("minecraft:fog_settings/distance/{entry}/transition_fog")
        );
        assert_eq!(
            count(document.diagnostics(), "core/dropped_field", Severity::Info),
            1
        );
    }
}

#[test]
fn water_keeps_its_transition_without_a_finding() {
    let document = loaded(parse(&transition_on("water"), &pack()));
    assert!(document.diagnostics().is_empty());
    assert!(
        document
            .distance
            .as_ref()
            .unwrap()
            .water
            .as_ref()
            .unwrap()
            .transition_fog
            .is_some()
    );
}

#[test]
fn an_integer_colour_array_reads_alike_in_both_eras() {
    let members = air(&AIR.replace("\"#ABD2FF\"", "[128, 64, 255]"));
    let old = loaded(parse(&doc("1.21.90", &members), &pack()));
    assert!(
        old.diagnostics().is_empty(),
        "{:?}",
        lines(old.diagnostics())
    );
    assert_eq!(air_color(&old), FogColor::Array([128, 64, 255]));
    assert_eq!(
        air_color(&old).unit_rgb(),
        [128.0 / 255.0, 64.0 / 255.0, 1.0]
    );
    let new = loaded(parse(&doc("1.26.20", &members), &pack()));
    assert_eq!(old.value(), new.value());
}

#[test]
fn a_hex_colour_reads_alike_in_both_eras() {
    let members = air(&AIR.replace("#ABD2FF", "#44AFF5"));
    let old = loaded(parse(&doc("1.21.90", &members), &pack()));
    assert_eq!(air_color(&old), FogColor::Hex("#44AFF5".to_owned()));
    let new = loaded(parse(&doc("1.26.20", &members), &pack()));
    assert_eq!(old.value(), new.value());
    assert_eq!(
        air_color(&new).unit_rgb(),
        [68.0 / 255.0, 175.0 / 255.0, 245.0 / 255.0]
    );
}

#[test]
fn the_upgraded_lush_caves_fog_is_the_one_read_at_1_26_20() {
    let converted = loaded(parse(&lush_caves(), &base_game()));
    let direct = loaded(parse(
        &lush_caves().replace("1.21.90", "1.26.20"),
        &base_game(),
    ));
    assert!(converted.version().upgraded);
    assert_eq!(direct.value(), converted.value());
}

#[test]
fn the_upgraded_ice_caves_fog_is_the_one_read_at_1_26_20() {
    let text = ice_caves();
    let converted = loaded(parse(&text, &base_game()));
    let direct = loaded(parse(&text.replace("1.21.90", "1.26.20"), &base_game()));
    assert_eq!(direct.value(), converted.value());
}
