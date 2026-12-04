//! Where the pack writer puts each root type.

use bedrock_addon_core::document::Placed;
use bedrock_addon_core::id::{
    AtmosphereSettingsId, ColorGradingSettingsId, CubemapSettingsId, LightingSettingsId,
    WaterSettingsId,
};
use bedrock_addon_family_deferred_settings::{
    AtmosphereSettings, ColorGradingSettings, CubemapSettings, LightingSettings,
    LocalLightSettings, PbrFallbackSettings, ShadowSettings, WaterSettings,
};

#[test]
fn each_root_type_has_its_default_path() {
    assert_eq!(
        LightingSettings::new(LightingSettingsId::parse("demo:night"))
            .default_path()
            .as_str(),
        "lighting/demo_night.json"
    );
    assert_eq!(
        WaterSettings::new(WaterSettingsId::parse("demo:sea"))
            .default_path()
            .as_str(),
        "water/demo_sea.json"
    );
    assert_eq!(
        AtmosphereSettings::new(AtmosphereSettingsId::parse("demo:haze"))
            .default_path()
            .as_str(),
        "atmospherics/demo_haze.json"
    );
    assert_eq!(
        ColorGradingSettings::new(ColorGradingSettingsId::parse("demo:warm"))
            .default_path()
            .as_str(),
        "color_grading/demo_warm.json"
    );
    assert_eq!(
        CubemapSettings::new(CubemapSettingsId::parse("demo:stars"))
            .default_path()
            .as_str(),
        "cubemaps/demo_stars.json"
    );
    // A value without an identifier is named after its payload.
    assert_eq!(
        LightingSettings::default().default_path().as_str(),
        "lighting/lighting.json"
    );
    assert_eq!(
        ColorGradingSettings::default().default_path().as_str(),
        "color_grading/color_grading.json"
    );
    assert_eq!(
        ShadowSettings::default().default_path().as_str(),
        "shadows/global.json"
    );
    assert_eq!(
        PbrFallbackSettings::default().default_path().as_str(),
        "pbr/global.json"
    );
    assert_eq!(
        LocalLightSettings::default().default_path().as_str(),
        "local_lighting/local_lighting.json"
    );
}
