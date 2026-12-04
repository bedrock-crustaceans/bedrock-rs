//! The steps run on structs built by hand, which can hold what no document of their version
//! can write. A component a struct holds is never replaced by a step's insertion
//! ("addMissing" means absent only).

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::document::{ComponentMap, ComponentRef};
use bedrock_addon_core::id::Id;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::vanilla::ActorType;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{Legacy, Upgrade, UpgradeCx};
use bedrock_addon_family_biome_client::component::AmbientSounds;
use bedrock_addon_family_biome_client::component::{
    AtmosphereIdentifier, BiomeClientComponent, ColorGradingIdentifier, DryFoliageColor,
    Precipitation, WaterIdentifier,
};
use bedrock_addon_family_biome_client::history::{
    BiomeClientPayload, v1_21_40, v1_21_70, v1_21_100, v1_21_110,
};
use bedrock_addon_family_biome_client::{Color255Rgb, Description};

/// A map holding `components`, as the author's.
fn map(components: Vec<BiomeClientComponent>) -> ComponentMap<v1_21_40::Component> {
    let mut map = ComponentMap::new();
    for component in components {
        map.insert_typed(v1_21_40::Component::from(component), false);
    }
    map
}

/// Runs `step` for a document of `version`.
fn run<S: Upgrade>(step: S, version: (u16, u16, u16)) -> (S::Next, Diagnostics) {
    let load = LoadContext::detached();
    let mut diagnostics = Diagnostics::default();
    let next = step.upgrade(&mut UpgradeCx {
        load: &load,
        original_version: FormatVersion::new(version.0, version.1, version.2),
        identifier: "",
        actor_type: ActorType::Mob,
        skip_section_a: false,
        reading: load.reading,
        diagnostics: &mut diagnostics,
    });
    (next, diagnostics)
}

/// The typed entries of a map: `(name, inserted by a step)`.
fn entries(map: &ComponentMap<v1_21_40::Component>) -> Vec<(String, bool)> {
    map.iter()
        .filter_map(|entry| match entry {
            ComponentRef::Typed {
                name, synthesized, ..
            } => Some((name.to_owned(), synthesized)),
            _ => None,
        })
        .collect()
}

#[test]
fn the_step_from_1_21_40_keeps_a_dry_foliage_colour() {
    let own = DryFoliageColor::new(Color255Rgb::Hex("#010203".to_owned()));
    let step: v1_21_40::BiomeClient = Legacy(BiomeClientPayload {
        format_version: "1.21.60".to_owned(),
        description: Description::new(Id::parse("minecraft:pale_garden")),
        components: map(vec![own.clone().into()]),
    });
    let (next, diagnostics) = run(step, (1, 21, 60));
    assert_eq!(
        entries(&next.components),
        [("minecraft:dry_foliage_color".to_owned(), false)]
    );
    assert!(diagnostics.is_empty());
    assert_eq!(next.components, map(vec![own.into()]));
}

#[test]
fn the_step_from_1_21_70_keeps_the_render_identifiers() {
    let own = vec![
        AtmosphereIdentifier::new(Id::parse("mine:a")).into(),
        ColorGradingIdentifier::new(Id::parse("mine:c")).into(),
        WaterIdentifier::new(Id::parse("mine:w")).into(),
    ];
    let step: v1_21_70::BiomeClient = Legacy(BiomeClientPayload {
        format_version: "1.21.60".to_owned(),
        description: Description::new(Id::parse("myns:glade")),
        components: map(own.clone()),
    });
    let (next, _) = run(step, (1, 21, 60));
    assert_eq!(
        entries(&next.components),
        [
            ("minecraft:atmosphere_identifier".to_owned(), false),
            ("minecraft:color_grading_identifier".to_owned(), false),
            ("minecraft:water_identifier".to_owned(), false),
            ("minecraft:lighting_identifier".to_owned(), true),
        ]
    );
    // The author's three are unchanged.
    let mut expected = map(own);
    for entry in next.components.iter() {
        if let ComponentRef::Typed {
            value,
            synthesized: true,
            ..
        } = entry
        {
            expected.insert_typed(value.clone(), true);
        }
    }
    assert_eq!(next.components, expected);
}

#[test]
fn the_step_from_1_21_100_keeps_a_precipitation() {
    let own = Precipitation {
        ash: Some(9.0),
        ..Precipitation::default()
    };
    let step: v1_21_100::BiomeClient = Legacy(BiomeClientPayload {
        format_version: "1.21.100".to_owned(),
        description: Description::new(Id::parse("minecraft:basalt_deltas")),
        components: map(vec![own.clone().into()]),
    });
    let (next, diagnostics) = run(step, (1, 21, 100));
    assert_eq!(next.components, map(vec![own.into()]));
    assert!(diagnostics.is_empty());
}

/// A struct below 1.21.120 built by hand can hold `minecraft:ambient_sounds` in the newest
/// shape: the step from 1.21.110 treats it as the component it is (nothing to convert) and
/// still gives it the underwater sounds.
#[test]
fn the_step_from_1_21_110_handles_ambient_sounds_in_the_newest_shape() {
    let sounds = AmbientSounds {
        loop_sound: Some(Id::parse("l")),
        ..AmbientSounds::default()
    };
    let step = |identifier: &str| -> v1_21_110::BiomeClient {
        Legacy(BiomeClientPayload {
            format_version: "1.21.110".to_owned(),
            description: Description::new(Id::parse(identifier)),
            components: map(vec![sounds.clone().into()]),
        })
    };
    let (vanilla, _) = run(step("minecraft:river"), (1, 21, 110));
    assert_eq!(vanilla.components.len(), 1);
    let got = vanilla
        .components
        .get::<AmbientSounds>()
        .expect("the component");
    assert_eq!(got.loop_sound(), "l");
    assert_eq!(got.underwater_loop(), "ambient.underwater.loop");
    assert_eq!(
        got.underwater_addition().asset.as_str(),
        "ambient.underwater.additions"
    );
    let (custom, diagnostics) = run(step("myns:glade"), (1, 21, 110));
    let got = custom
        .components
        .get::<AmbientSounds>()
        .expect("the component");
    assert_eq!(got.underwater_loop(), "l");
    assert_eq!(got.underwater_addition().asset.as_str(), "");
    assert_eq!(diagnostics.len(), 1);
}

/// The gates whose constant is the next struct's version: at that version (which only a
/// struct built by hand reaches) the step inserts and changes nothing.
#[test]
fn a_step_at_its_before_version_does_nothing() {
    use bedrock_addon_family_biome_client::history::v1_21_90;
    let empty = |identifier: &str| (Description::new(Id::parse(identifier)), map(Vec::new()));
    let (description, components) = empty("minecraft:pale_garden");
    let dry: v1_21_40::BiomeClient = Legacy(BiomeClientPayload {
        format_version: "1.21.70".to_owned(),
        description,
        components,
    });
    assert!(run(dry.clone(), (1, 21, 70)).0.components.is_empty());
    assert_eq!(
        entries(&run(dry, (1, 21, 69)).0.components),
        [("minecraft:dry_foliage_color".to_owned(), true)]
    );
    let (description, components) = empty("minecraft:roofed_forest");
    let shade: v1_21_90::BiomeClient = Legacy(BiomeClientPayload {
        format_version: "1.21.100".to_owned(),
        description,
        components,
    });
    assert!(run(shade.clone(), (1, 21, 100)).0.components.is_empty());
    assert_eq!(run(shade, (1, 21, 99)).0.components.len(), 1);
    for identifier in ["minecraft:basalt_deltas", "minecraft:ocean"] {
        let (description, components) = empty(identifier);
        let step: v1_21_100::BiomeClient = Legacy(BiomeClientPayload {
            format_version: "1.21.110".to_owned(),
            description,
            components,
        });
        assert!(
            run(step.clone(), (1, 21, 110)).0.components.is_empty(),
            "{identifier}"
        );
        assert_eq!(
            run(step, (1, 21, 109)).0.components.len(),
            1,
            "{identifier}"
        );
    }
    let (description, _) = empty("minecraft:river");
    let sounds = AmbientSounds {
        loop_sound: Some(Id::parse("l")),
        ..AmbientSounds::default()
    };
    for components in [map(Vec::new()), map(vec![sounds.clone().into()])] {
        let step: v1_21_110::BiomeClient = Legacy(BiomeClientPayload {
            format_version: "1.21.120".to_owned(),
            description: description.clone(),
            components,
        });
        let (at, diagnostics) = run(step.clone(), (1, 21, 120));
        assert!(
            at.components
                .get::<AmbientSounds>()
                .is_none_or(|sounds| sounds.underwater_loop().is_empty())
        );
        assert!(diagnostics.is_empty());
        let (below, _) = run(step, (1, 21, 119));
        assert_eq!(
            below
                .components
                .get::<AmbientSounds>()
                .unwrap()
                .underwater_loop(),
            "ambient.underwater.loop"
        );
    }
}
