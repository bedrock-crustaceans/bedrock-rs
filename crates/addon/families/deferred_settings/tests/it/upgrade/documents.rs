//! Older documents upgraded step by step to the newest shape of their payload: the fixture
//! pairs of an older file and the same settings in the newest shape, the game's own files of
//! older versions, and each older struct of a chain read as written.

use bedrock_addon_core::document::{Content, Document, JsonDocument};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_family_deferred_settings::history;
use bedrock_addon_family_deferred_settings::{
    AtmosphereSettings, ColorGradingSettings, Keyframe, Keyframes, LightingSettings, Rgb8, Rgba8,
    TemperatureType, WaterSettings,
};

use crate::common::*;

/// The fixture pairs: `<name>.before.json` of an older version, `<name>.after.json` the same
/// settings in the newest shape.
const LIGHTING_PAIRS: [&str; 5] = [
    "lighting/rgba_to_rgb_from_1_21_40",
    "lighting/sky_inserted_from_1_21_60",
    "lighting/nether_from_1_21_70",
    "lighting/global_from_1_21_80",
    "lighting/no_ambient_from_1_21_80",
];
const WATER_PAIRS: [&str; 1] = ["water/from_1_21_40_to_latest"];
const GRADING_PAIRS: [&str; 1] = ["color_grading/temperature_inserted_from_1_21_40"];

/// The older file of the pair `name`, loaded.
#[track_caller]
fn before<T: Content + std::fmt::Debug>(name: &str) -> Document<T> {
    loads::<T>(&fixture(&format!("{name}.before.json")))
}

/// The newest-shape file of the pair `name`, loaded.
#[track_caller]
fn after<T: Content + std::fmt::Debug>(name: &str) -> Document<T> {
    loads::<T>(&fixture(&format!("{name}.after.json")))
}

/// Runs `check` on every fixture pair, each loaded as its payload.
fn each_pair(check: &dyn Fn(&str, bool, bool, bool)) {
    for name in LIGHTING_PAIRS {
        let (old, new) = (
            before::<LightingSettings>(name),
            after::<LightingSettings>(name),
        );
        check(
            name,
            old.version().upgraded,
            new.version().upgraded,
            old.value() == new.value(),
        );
    }
    for name in WATER_PAIRS {
        let (old, new) = (before::<WaterSettings>(name), after::<WaterSettings>(name));
        check(
            name,
            old.version().upgraded,
            new.version().upgraded,
            old.value() == new.value(),
        );
    }
    for name in GRADING_PAIRS {
        let (old, new) = (
            before::<ColorGradingSettings>(name),
            after::<ColorGradingSettings>(name),
        );
        check(
            name,
            old.version().upgraded,
            new.version().upgraded,
            old.value() == new.value(),
        );
    }
}

#[test]
fn the_older_file_of_each_pair_is_marked_upgraded() {
    each_pair(&|name, upgraded, _, _| assert!(upgraded, "{name}"));
}

#[test]
fn the_newest_shape_file_of_each_pair_is_read_without_an_upgrade() {
    each_pair(&|name, _, upgraded, _| assert!(!upgraded, "{name}"));
}

#[test]
fn the_older_file_of_each_pair_upgrades_to_the_newest_shape_file() {
    each_pair(&|name, _, _, equal| assert!(equal, "{name}"));
}

#[test]
fn the_newest_shape_file_of_each_pair_loads_clean() {
    for name in LIGHTING_PAIRS {
        let document = after::<LightingSettings>(name);
        assert!(
            document.diagnostics().is_empty(),
            "{name}: {:?}",
            document.diagnostics()
        );
    }
    for name in WATER_PAIRS {
        let document = after::<WaterSettings>(name);
        assert!(
            document.diagnostics().is_empty(),
            "{name}: {:?}",
            document.diagnostics()
        );
    }
    for name in GRADING_PAIRS {
        let document = after::<ColorGradingSettings>(name);
        assert!(
            document.diagnostics().is_empty(),
            "{name}: {:?}",
            document.diagnostics()
        );
    }
}

#[test]
fn the_1_21_40_lighting_alpha_is_dropped_with_an_info() {
    // The game drops it silently; we say so with an information.
    let document = before::<LightingSettings>("lighting/rgba_to_rgb_from_1_21_40");
    assert_eq!(document.version().parsed_as, version(1, 21, 40));
    assert_eq!(
        infos(document.diagnostics()),
        [finding(
            "core/dropped_field",
            "minecraft:lighting_settings/directional_lights/sun/color/0.0",
            "field dropped"
        )]
    );
    assert!(warnings(document.diagnostics()).is_empty());
}

#[test]
fn a_1_21_60_lighting_file_upgrades_clean() {
    let document = before::<LightingSettings>("lighting/sky_inserted_from_1_21_60");
    assert_eq!(document.version().parsed_as, version(1, 21, 60));
    assert!(
        document.diagnostics().is_empty(),
        "{:?}",
        document.diagnostics()
    );
}

#[test]
fn the_vanilla_nether_lighting_moves_under_orbital() {
    let document = before::<LightingSettings>("lighting/nether_from_1_21_70");
    assert_eq!(document.version().parsed_as, version(1, 21, 70));
    assert!(
        document.diagnostics().is_empty(),
        "{:?}",
        document.diagnostics()
    );
    let lights = document.directional_lights.clone().unwrap();
    assert!(lights.flash.is_none(), "flash is not written by the step");
    assert!(lights.orbital.unwrap().sun.is_some());
}

#[test]
fn the_vanilla_1_21_80_global_lighting_keeps_its_flash() {
    let document = before::<LightingSettings>("lighting/global_from_1_21_80");
    assert_eq!(document.version().parsed_as, version(1, 21, 80));
    assert!(
        document.diagnostics().is_empty(),
        "{:?}",
        document.diagnostics()
    );
    let flash = document.directional_lights.clone().unwrap().flash.unwrap();
    assert_eq!(flash.color, Some(Rgb8::new(228, 93, 255)));
    assert_eq!(flash.illuminance, Some(10.0));
}

#[test]
fn a_1_21_80_lighting_file_without_ambient_and_sky_upgrades_clean() {
    let document = before::<LightingSettings>("lighting/no_ambient_from_1_21_80");
    assert!(
        document.diagnostics().is_empty(),
        "{:?}",
        document.diagnostics()
    );
}

/// A 1.21.40 lighting file whose sun colour has two keyframes with an alpha each.
fn alpha_keyframes() -> String {
    lighting(
        "1.21.40",
        r#""directional_lights": {"sun": {"color": {"0.0": [1, 2, 3, 4], "0.5": [5, 6, 7, 8]}}}"#,
    )
}

#[test]
fn the_1_21_40_lighting_struct_keeps_the_alpha_as_written() {
    let document = lighting_as_written(&alpha_keyframes());
    let history::lighting::LightingHistory::V1_21_40(old) = document.value() else {
        panic!("{:?}", document.value())
    };
    assert_eq!(
        old.directional_lights.clone().unwrap().sun.unwrap().color,
        Some(Keyframes::Keys(vec![
            Keyframe {
                time: 0.0,
                value: Rgba8::new(1, 2, 3, 4)
            },
            Keyframe {
                time: 0.5,
                value: Rgba8::new(5, 6, 7, 8)
            },
        ]))
    );
}

#[test]
fn the_1_21_40_step_drops_the_alpha_of_each_keyframe_with_an_info_at_its_key() {
    let document = lighting_as_written(&alpha_keyframes());
    let upgraded = history::lighting::upgrade(document, &LoadContext::detached()).unwrap();
    assert_eq!(
        at(&infos(upgraded.diagnostics())),
        [
            (
                "core/dropped_field",
                "minecraft:lighting_settings/directional_lights/sun/color/0.0"
            ),
            (
                "core/dropped_field",
                "minecraft:lighting_settings/directional_lights/sun/color/0.5"
            ),
        ]
    );
}

#[test]
fn a_1_21_40_lighting_struct_upgrades_to_what_the_loader_reads() {
    let text = alpha_keyframes();
    let upgraded =
        history::lighting::upgrade(lighting_as_written(&text), &LoadContext::detached()).unwrap();
    assert_eq!(upgraded.value(), loads::<LightingSettings>(&text).value());
}

#[test]
fn a_sky_is_keyframed_by_the_1_21_80_step() {
    let document = loads::<LightingSettings>(&lighting("1.21.80", r#""sky": {}"#));
    assert_eq!(
        document.sky.clone().unwrap().intensity,
        Some(Keyframes::at_noon(1.0))
    );
    let written = loads::<LightingSettings>(&lighting("1.21.70", r#""sky": {"intensity": 0.5}"#));
    assert_eq!(
        written.sky.clone().unwrap().intensity,
        Some(Keyframes::at_noon(0.5))
    );
}

#[test]
fn the_water_sample_width_is_dropped_by_the_steps_with_an_info() {
    // The game drops it silently; we say so with an information.
    let document = before::<WaterSettings>("water/from_1_21_40_to_latest");
    assert_eq!(document.version().parsed_as, version(1, 21, 40));
    assert_eq!(
        infos(document.diagnostics()),
        [finding(
            "core/dropped_field",
            "minecraft:water_settings/waves/sampleWidth",
            "field dropped"
        )]
    );
    assert!(document.caustics.is_none(), "nothing is inserted");
    assert_eq!(document.waves.clone().unwrap().direction_increment, None);
    // At 1.21.80 the member is dropped the same way.
    let later = loads::<WaterSettings>(&water(
        "1.21.80",
        r#""waves": {"sampleWidth": 0.5, "direction_increment": 90}"#,
    ));
    assert_eq!(
        at(&infos(later.diagnostics())),
        [(
            "core/dropped_field",
            "minecraft:water_settings/waves/sampleWidth"
        )]
    );
    assert_eq!(later.waves.clone().unwrap().direction_increment, Some(90.0));
    // Without the member the steps report nothing.
    let none = loads::<WaterSettings>(&water("1.21.40", r#""waves": {"enabled": true}"#));
    assert!(none.diagnostics().is_empty());
}

/// The game's 1.21.80 water file of the older pack layer still has `sampleWidth`, at the lower
/// bound of its range: the step drops it, and the rest is the 1.21.120 file.
#[test]
fn the_vanilla_1_21_80_water_file_upgrades_to_the_1_21_120_one() {
    let newer = loads::<WaterSettings>(&fixture("water/vanilla_1_21_120.json"));
    let older = loads::<WaterSettings>(&fixture("water/vanilla_1_21_80.json"));
    assert_eq!(
        found(
            older.diagnostics(),
            bedrock_addon_core::diagnostic::Severity::Info
        ),
        [finding(
            "core/dropped_field",
            "minecraft:water_settings/waves/sampleWidth",
            "field dropped"
        )]
    );
    assert_eq!(older.diagnostics().len(), 1);
    assert_eq!(older.value(), newer.value());
}

#[test]
fn every_water_struct_upgrades_to_what_the_loader_reads() {
    for (version, members) in water_of_every_struct() {
        let text = water(version, &members);
        let document = WaterSettings::parse_as_written(
            &bedrock_addon_core::pack_identity::PackPath::from_static("water/x.json"),
            text.as_bytes(),
            &LoadContext::detached(),
        )
        .unwrap();
        let upgraded = history::water::upgrade(document, &LoadContext::detached()).unwrap();
        assert_eq!(
            upgraded.value(),
            loads::<WaterSettings>(&text).value(),
            "{version}"
        );
    }
}

#[test]
fn the_vanilla_atmosphere_file_upgrades_unchanged() {
    let text = fixture("atmosphere/vanilla_default.json");
    let document = loads::<AtmosphereSettings>(&text);
    assert_eq!(document.version().parsed_as, version(1, 21, 40));
    assert!(document.version().upgraded);
    assert!(
        document.diagnostics().is_empty(),
        "{:?}",
        document.diagnostics()
    );
    // The same text stamped 1.26.20 is the same value.
    let stamped = loads::<AtmosphereSettings>(&text.replace("1.21.40", "1.26.20"));
    assert_eq!(stamped.value(), document.value());
}

#[test]
fn the_1_21_40_atmosphere_struct_upgrades_to_what_the_loader_reads_keeping_unknown_members() {
    let text = atmosphere_1_21_40();
    let document = AtmosphereSettings::parse_as_written(
        &bedrock_addon_core::pack_identity::PackPath::from_static("atmospherics/x.json"),
        text.as_bytes(),
        &LoadContext::detached(),
    )
    .unwrap();
    let upgraded = history::atmosphere::upgrade(document, &LoadContext::detached()).unwrap();
    assert_eq!(upgraded.value(), loads::<AtmosphereSettings>(&text).value());
    assert!(upgraded.to_json().unwrap().contains("\"more\""));
}

#[test]
fn a_1_21_40_grading_file_gets_the_temperature_switched_off() {
    let document =
        before::<ColorGradingSettings>("color_grading/temperature_inserted_from_1_21_40");
    assert_eq!(document.version().parsed_as, version(1, 21, 40));
    assert!(
        document.diagnostics().is_empty(),
        "{:?}",
        document.diagnostics()
    );
    let temperature = document.color_grading.clone().unwrap().temperature.unwrap();
    assert_eq!(temperature.enabled, Some(false));
    assert_eq!(temperature.temperature, Some(6500.0));
    assert_eq!(temperature.kind, Some(TemperatureType::WhiteBalance));
    // Also when the file has no `color_grading` at all.
    let bare = loads::<ColorGradingSettings>(&grading("1.21.40", ""));
    assert_eq!(
        bare.color_grading.clone().unwrap().temperature,
        Some(temperature)
    );
}

#[test]
fn the_1_21_40_grading_struct_upgrades_to_what_the_loader_reads() {
    let text = grading_1_21_40();
    let document = ColorGradingSettings::parse_as_written(
        &bedrock_addon_core::pack_identity::PackPath::from_static("color_grading/x.json"),
        text.as_bytes(),
        &LoadContext::detached(),
    )
    .unwrap();
    let upgraded = history::color_grading::upgrade(document, &LoadContext::detached()).unwrap();
    assert_eq!(
        upgraded.value(),
        loads::<ColorGradingSettings>(&text).value()
    );
}

/// The ice-caves files of the game's 1.26.60 experimental pack layer: lighting at 1.21.70,
/// atmosphere at 1.21.40 (both through upgrade steps) and colour grading at 1.21.90, its newest
/// struct's own format. Each loads without a finding; the atmosphere stamped 1.26.20 is the
/// same value.
#[test]
fn the_ice_caves_files_load_clean_through_their_upgrade_steps() {
    let lighting = loads::<LightingSettings>(&fixture("ice_caves/lighting.json"));
    assert_eq!(lighting.version().parsed_as, version(1, 21, 70));
    assert!(lighting.version().upgraded);
    assert!(
        lighting.diagnostics().is_empty(),
        "{:?}",
        lighting.diagnostics()
    );

    let text = fixture("ice_caves/atmospherics.json");
    let atmosphere = loads::<AtmosphereSettings>(&text);
    assert_eq!(atmosphere.version().parsed_as, version(1, 21, 40));
    assert!(atmosphere.version().upgraded);
    assert!(
        atmosphere.diagnostics().is_empty(),
        "{:?}",
        atmosphere.diagnostics()
    );
    let stamped = loads::<AtmosphereSettings>(&text.replace("1.21.40", "1.26.20"));
    assert_eq!(stamped.value(), atmosphere.value());

    let grading = loads::<ColorGradingSettings>(&fixture("ice_caves/color_grading.json"));
    assert_eq!(grading.version().parsed_as, version(1, 21, 90));
    assert!(!grading.version().upgraded);
    assert!(
        grading.diagnostics().is_empty(),
        "{:?}",
        grading.diagnostics()
    );
}
